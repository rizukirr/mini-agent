//! What the agent is: its instructions, tools and limits.

use crate::approval::needs_approval;
use crate::tools::{edit_file, list_files, read_file, run_command};
use freyja::{Agent, Client, Decision, Retry, Summarizer};

const PROMPT: &str = "You are a coding agent working in the user's project folder. \
    Look at the code before you change it. Make the smallest change that does the job. \
    After a change, run the project's tests or build to check it. \
    When you are done, say in a few sentences what you changed.";

pub fn build_agent(client: Client) -> Agent {
    let rules = std::fs::read_to_string("AGENTS.md").unwrap_or_default();
    let summarizer = Summarizer::new(client.clone());
    let model = Retry::new(client, |wait| tokio::time::sleep(wait));

    Agent::new(model)
        .system(format!("{PROMPT}\n\n{rules}"))
        .tools([list_files, edit_file, read_file, run_command])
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
