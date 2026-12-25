//! The conversation loop: takes the user's messages and runs the agent on them.

use crate::approval::review;
use crate::terminal::{Lines, next_line, read_lines, show};
use freyja::{
    Cancel, Context, Conversation, Decision, Error, Inbox, JsonlStorage, Run, StopReason, ToolCall,
};

/// Reads messages and works on them until the user quits.
pub async fn run(mut chat: Conversation<JsonlStorage>) -> Result<(), Error> {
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
            "/exit" => break,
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
