use freyja::tool;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

/// Turns a path from the model into one inside the project folder.
fn inside(path: &str) -> Result<PathBuf, String> {
    let root = std::env::current_dir()
        .and_then(|dir| dir.canonicalize())
        .map_err(|error| error.to_string())?;
    let climbs = Path::new(path)
        .components()
        .any(|part| part == Component::ParentDir);
    let full = root.join(path);
    // The file may not exist yet, so check the closest parent that does.
    let real = full
        .ancestors()
        .find(|part| part.symlink_metadata().is_ok())
        .and_then(|part| part.canonicalize().ok());
    match real {
        Some(real) if !climbs && real.starts_with(&root) => Ok(full),
        _ => Err(format!("{path} is outside the project folder")),
    }
}

#[tool(
    description = "Lists a folder of the project. Use \".\" for the top folder. Folders end with /"
)]
pub fn list_files(path: String) -> Result<String, String> {
    let entries = std::fs::read_dir(inside(&path)?).map_err(|error| error.to_string())?;
    let mut names: Vec<String> = entries
        .flatten()
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_dir() {
                name + "/"
            } else {
                name
            }
        })
        .collect();
    names.sort();
    Ok(names.join("\n"))
}

#[tool(description = "Reads a text file of the project")]
pub fn read_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(inside(&path)?).map_err(|error| error.to_string())
}

#[tool(
    description = "Replaces `old_text` with `new_text` in a file. `old_text` must appear exactly once, so include enough lines around it. To create a file, pass an empty `old_text`"
)]
pub fn edit_file(path: String, old_text: String, new_text: String) -> Result<String, String> {
    let file = inside(&path)?;
    let text = if old_text.is_empty() {
        if file.exists() {
            return Err(format!("{path} already exists, pass the text to replace"));
        }
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
        }
        new_text
    } else {
        let text = std::fs::read_to_string(&file).map_err(|error| error.to_string())?;
        match text.matches(&old_text).count() {
            1 => text.replacen(&old_text, &new_text, 1),
            found => {
                return Err(format!(
                    "`old_text` appears {found} times in {path}, it must appear once"
                ));
            }
        }
    };
    std::fs::write(&file, text).map_err(|error| error.to_string())?;
    Ok(format!("saved {path}"))
}

#[tool(
    description = "Runs a shell command in the project folder and returns its output. Stops after two minutes. Use the other tools to list, read and edit files"
)]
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

#[cfg(test)]
mod tests {
    use super::inside;

    #[test]
    fn a_path_stays_inside_the_project() {
        assert!(inside("src/main.rs").is_ok());
        assert!(inside("new/folder/file.rs").is_ok());
        assert!(inside("../secret").is_err());
        assert!(inside("src/../../secret").is_err());
        assert!(inside("/etc/passwd").is_err());

        // A link that points outside is no way out either.
        let link = "target/link-for-test";
        let _ = std::fs::remove_file(link);
        std::os::unix::fs::symlink("/etc", link).unwrap();
        assert!(inside(&format!("{link}/passwd")).is_err());
        std::fs::remove_file(link).unwrap();
    }
}
