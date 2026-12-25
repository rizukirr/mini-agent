use freyja::tool;
use std::process::Stdio;
use std::time::Duration;

/// Runs a shell command in the project folder and returns its output. Stops after two minutes. Use the other tools to list, read and edit files
#[tool]
pub async fn run_command(command: String) -> Result<String, String> {
    let child = tokio::process::Command::new("sh")
        .args(["-c", &command])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(Duration::from_secs(120), child)
        .await
        .map_err(|_| "stopped after two minutes".to_string())?
        .map_err(|error| error.to_string())?;
    Ok(format!(
        "{}\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}
