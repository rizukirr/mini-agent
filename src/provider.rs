//! The model the agent talks to. Change this file to use another provider.

use freyja::{Client, Dialect};

pub fn llama_client() -> Client {
    Client::new(Dialect::OpenAIChat, "http://localhost:8080/v1")
        .api_key("none")
        .label("llama.cpp")
        .default_model("local")
}
