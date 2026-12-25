# mini-agent

A small coding agent for the terminal, written in Rust with [Freyja](https://github.com/rizukirr/Freyja). It reads and edits files in your project and runs commands, and it asks you before every edit and every command. It is about 380 lines, meant to be read and changed.

## Install

You need Rust 1.88 or later, on Linux or macOS.

It talks to a [llama.cpp](https://github.com/ggml-org/llama.cpp) server on your machine. Start one on port 8080 with the model you want, and leave it running:

```bash
llama-server -m your-model.gguf --port 8080
cargo install --path .
```

The model needs to support tool calls. llama-server answers with the model it loaded, whatever name the request carries.

## Use

Run it inside the project you want to work on:

```bash
cd some-project
mini-agent
```

Type a task and press Enter.

| You do | What happens |
|---|---|
| Type `y` at an approval | The edit or command runs |
| Type anything else at an approval | It doesn't run, and the model reads your reason |
| Type a line while it works | The model reads it before its next step |
| Press Ctrl+C while it works | It stops, and you can continue later |
| Press Enter after a stop or a crash | It continues from the last finished step |
| Type `/new` | It forgets the session and starts over |
| Press Ctrl+C at `you>` | It quits |

If the project has an `AGENTS.md`, its rules are added to the instructions.

## Use another provider

Change the client in `src/provider.rs`:

```rust
Client::new(Dialect::OpenAIChat, "https://api.deepseek.com/v1")
    .api_key(std::env::var("DEEPSEEK_API_KEY").expect("DEEPSEEK_API_KEY is not set"))
    .label("DeepSeek")
    .default_model("deepseek-chat")
```

## Find your way around

| File | What it holds |
|---|---|
| `src/main.rs` | Startup: connects the pieces below |
| `src/provider.rs` | The model the agent talks to |
| `src/agent.rs` | The agent's instructions, tools and limits |
| `src/chat.rs` | The conversation loop |
| `src/approval.rs` | Which calls need your permission, and how it asks |
| `src/terminal.rs` | Keyboard input and printed output |
| `src/tools/` | The tools: file access, commands, and the project folder check |

To add a tool, write it in `src/tools/`, export it from `src/tools/mod.rs`, and register it in `src/agent.rs`. It asks for approval unless you list it in `needs_approval` in `src/approval.rs`.

## Know the limits

- This is not a sandbox. A command you allow runs as you and can reach anything you can.
- Reading doesn't ask. What the model reads goes to your provider, including a `.env` file in the project folder.
- The session is saved in `.mini-agent/session.jsonl` and holds everything the agent read. Add `.mini-agent/` to your project's `.gitignore`.

## License

MIT
