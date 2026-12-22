mod tools;

use freyja::{
    Agent, AgentEvent, Cancel, Client, Context, Conversation, Decision, Dialect, Error, Inbox,
    JsonlStorage, Retry, Run, StopReason, StreamEvent, Summarizer, ToolCall,
};
use std::collections::HashMap;
use std::io::Write;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

type Lines = UnboundedReceiver<String>;

const PROMPT: &str = "You are a coding agent working in the user's project folder. \
    Look at the code before you change it. Make the smallest change that does the job. \
    After a change, run the project's tests or build to check it. \
    When you are done, say in a few sentences what you changed.";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let client = Client::new(Dialect::OpenAIChat, "http://localhost:8080/v1")
        .api_key("none")
        .label("llama.cpp")
        .default_model("local");
    std::fs::create_dir_all(".mini-agent")?;
    let storage = JsonlStorage::open(".mini-agent/session.jsonl")?;
    let mut chat = build_agent(client).conversation(storage);
    let mut lines = read_lines();

    loop {
        let unfinished = chat.unfinished().await?;
        if unfinished {
            println!("\nThere is unfinished work. Press Enter to continue it.");
        }
        let Some(line) = next_line(&mut lines, "\nyou> ").await else {
            break;
        };
        let message = match line.trim() {
            "/new" => {
                chat.clear().await?;
                continue;
            }
            "" if unfinished => None,
            "" => continue,
            text => Some(text.to_string()),
        };
        if let Err(error) = work(&mut chat, message, &mut lines).await {
            println!("\n{error}");
        }
        println!();
    }
    Ok(())
}

/// The next typed line, or `None` on Ctrl+C or when the input ends.
async fn next_line(lines: &mut Lines, prompt: &str) -> Option<String> {
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    tokio::select! {
        line = lines.recv() => line,
        _ = tokio::signal::ctrl_c() => None,
    }
}

/// Prints what the agent is doing.
fn show(event: AgentEvent) {
    match event {
        AgentEvent::Model(StreamEvent::TextDelta(text)) => print!("{text}"),
        AgentEvent::ToolStart {
            name, arguments, ..
        } => {
            let short: String = arguments.chars().take(60).collect();
            println!("\n  * {name} {short}");
        }
        AgentEvent::ToolResult { name, output, .. } => {
            println!("  = {name}: {}", output.lines().next().unwrap_or("done"));
        }
        _ => {}
    }
    let _ = std::io::stdout().flush();
}

fn build_agent(client: Client) -> Agent {
    let rules = std::fs::read_to_string("AGENTS.md").unwrap_or_default();
    let summarizer = Summarizer::new(client.clone());
    let model = Retry::new(client, |wait| tokio::time::sleep(wait));

    Agent::new(model)
        .system(format!("{PROMPT}\n\n{rules}"))
        .tool(tools::list_files)
        .tool(tools::read_file)
        .tool(tools::edit_file)
        .tool(tools::run_command)
        .guard(|call, _cx| {
            if needs_approval(call) {
                Decision::Ask
            } else {
                Decision::Allow
            }
        })
        .max_turns(100)
        .token_budget(1_000_000)
        .tool_output_limit(40_000)
        .old_tool_output_limit(5, 2_000)
        .summarize_at(100_000, summarizer)
}

fn needs_approval(call: &ToolCall) -> bool {
    !matches!(call.name.as_str(), "list_files" | "read_file")
}

/// Sends `message`, or continues unfinished work without one, until the agent
/// stops for something other than an approval.
async fn work(
    chat: &mut Conversation<JsonlStorage>,
    mut message: Option<String>,
    lines: &mut Lines,
) -> Result<(), Error> {
    let inbox = chat.inbox();
    let mut tokens = 0;
    loop {
        let cancel = Cancel::new();
        let mut cx = Context::new();
        cx.insert(cancel.clone());

        let run = match message.take() {
            Some(text) => {
                let run = chat.send(text).context(&cx).stream(show);
                drive(run, &inbox, &cancel, lines).await?
            }
            None => {
                let Some(refused) = review(chat.pending().await?, lines).await else {
                    return Ok(());
                };
                let decide = |call: &ToolCall| match refused.get(&call.id) {
                    Some(reason) => Decision::Deny(reason.clone()),
                    None => Decision::Allow,
                };
                let run = chat.resume(decide).context(&cx).stream(show);
                drive(run, &inbox, &cancel, lines).await?
            }
        };
        tokens += run.usage.total_tokens;
        match run.stop {
            StopReason::Paused => continue,
            StopReason::Answered => print!("\n\n[{tokens} tokens]"),
            other => print!("\n\n[stopped: {other:?}]"),
        }
        return Ok(());
    }
}

/// Asks about each call that needs approval, and returns the refused ones with
/// the reason. `None` means Ctrl+C: nothing runs, and the calls keep waiting.
async fn review(calls: Vec<ToolCall>, lines: &mut Lines) -> Option<HashMap<String, String>> {
    let mut refused = HashMap::new();
    for call in calls.iter().filter(|call| needs_approval(call)) {
        println!("\n\n{}", describe(call));
        let answer = next_line(lines, "y to allow, or say why not> ").await?;
        if answer.trim() != "y" {
            refused.insert(
                call.id.clone(),
                format!("not like this. The user says: {answer}"),
            );
        }
    }
    Some(refused)
}

/// What a person needs to see to decide.
fn describe(call: &ToolCall) -> String {
    let arguments: serde_json::Value = serde_json::from_str(&call.arguments).unwrap_or_default();
    let text = |name: &str| arguments[name].as_str().unwrap_or_default();
    let mark = |sign: &str, text: &str| -> String {
        text.lines()
            .map(|line| format!("{sign} {line}\n"))
            .collect()
    };
    let shown = match call.name.as_str() {
        "run_command" => format!("run: {}", text("command")),
        "edit_file" => format!(
            "edit: {}\n{}{}",
            text("path"),
            mark("-", text("old_text")),
            mark("+", text("new_text"))
        ),
        _ => format!("{} {}", call.name, call.arguments),
    };
    // A control character could hide part of a command in the terminal.
    shown.replace(|c: char| c.is_control() && c != '\n' && c != '\t', "?")
}

/// Reads the keyboard on its own thread, so typing works while the agent does.
fn read_lines() -> Lines {
    let (sender, receiver) = unbounded_channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    receiver
}

/// Waits for the run. Meanwhile, a typed line goes to the agent and Ctrl+C
/// stops it.
async fn drive(
    run: impl Future<Output = Result<Run, Error>>,
    inbox: &Inbox,
    cancel: &Cancel,
    lines: &mut Lines,
) -> Result<Run, Error> {
    tokio::pin!(run);
    loop {
        tokio::select! {
            result = &mut run => return result,
            _ = tokio::signal::ctrl_c() => cancel.cancel("you pressed Ctrl+C"),
            Some(line) = lines.recv() => inbox.send(line),
        }
    }
}
