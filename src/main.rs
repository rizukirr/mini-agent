mod agent;
mod approval;
mod chat;
mod provider;
mod terminal;
mod tools;

use freyja::JsonlStorage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let client = provider::llama_client();
    std::fs::create_dir_all(".mini-agent")?;
    let storage = JsonlStorage::open(".mini-agent/session.jsonl")?;
    chat::run(agent::build_agent(client).conversation(storage)).await?;
    Ok(())
}
