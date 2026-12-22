# mini-agent

A small coding agent for the terminal, written in Rust with [Freyja](https://github.com/rizukirr/Freyja). It reads and edits files in your project and runs commands, and it asks you before every edit and every command. It is about 320 lines, meant to be read and changed.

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

Change the line in `src/main.rs` that makes the client, and import `Dialect`:

```rust
let client = Client::new(Dialect::OpenAIChat, "https://api.deepseek.com/v1")
    .api_key(std::env::var("DEEPSEEK_API_KEY")?)
    .label("DeepSeek")
    .default_model("deepseek-chat");
```

## Know the limits

- This is not a sandbox. A command you allow runs as you and can reach anything you can.
- Reading doesn't ask. What the model reads goes to your provider, including a `.env` file in the project folder.
- The session is saved in `.mini-agent/session.jsonl` and holds everything the agent read. Add `.mini-agent/` to your project's `.gitignore`.

## License

MIT
