use std::path::{Component, Path, PathBuf};

/// Turns a path from the model into one inside the project folder.
pub fn inside(path: &str) -> Result<PathBuf, String> {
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
