use super::path::inside;
use freyja::tool;

/// Lists a folder of the project. Use "." for the top folder. Folders end with /
#[tool]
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

/// Reads a text file of the project
#[tool]
pub fn read_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(inside(&path)?).map_err(|error| error.to_string())
}

/// Replaces `old_text` with `new_text` in a file. `old_text` must appear exactly once, so include enough lines around it. To create a file, pass an empty `old_text`
#[tool]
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
