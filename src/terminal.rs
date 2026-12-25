//! Reading the keyboard and printing what the agent does.

use freyja::{AgentEvent, StreamEvent};
use std::io::Write;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

pub type Lines = UnboundedReceiver<String>;

/// Reads the keyboard on its own thread, so typing works while the agent does.
pub fn read_lines() -> Lines {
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

/// The next typed line, or `None` on Ctrl+C or when the input ends.
pub async fn next_line(lines: &mut Lines, prompt: &str) -> Option<String> {
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    tokio::select! {
        line = lines.recv() => line,
        _ = tokio::signal::ctrl_c() => None,
    }
}

/// Prints what the agent is doing.
pub fn show(event: AgentEvent) {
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
