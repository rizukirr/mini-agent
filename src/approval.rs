//! Which tool calls need the user's permission, and how to ask for it.

use crate::terminal::{Lines, next_line};
use freyja::ToolCall;
use std::collections::HashMap;

pub fn needs_approval(call: &ToolCall) -> bool {
    !matches!(call.name.as_str(), "list_files" | "read_file")
}

/// Asks about each call that needs approval, and returns the refused ones with
/// the reason. `None` means Ctrl+C: nothing runs, and the calls keep waiting.
pub async fn review(calls: Vec<ToolCall>, lines: &mut Lines) -> Option<HashMap<String, String>> {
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
