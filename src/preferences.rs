use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn parse(value: &str) -> i32 {
    match value.trim() {
        "light" => 1,
        "dark" => 2,
        _ => 0,
    }
}

pub fn path() -> Option<PathBuf> {
    #[cfg(windows)]
    return std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("Stillane/theme"));
    #[cfg(not(windows))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .map(|p| p.join("stillane/theme"))
    }
}

pub fn load() -> i32 {
    path()
        .and_then(|p| fs::read_to_string(p).ok())
        .map_or(0, |s| parse(&s))
}

pub fn save(path: &Path, choice: i32) -> io::Result<()> {
    let value = match choice {
        0 => "system",
        1 => "light",
        2 => "dark",
        _ => return Err(io::ErrorKind::InvalidInput.into()),
    };
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temporary, value)?;
    let result = fs::rename(&temporary, path);
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_choices_and_defaults_invalid_values() {
        assert_eq!(parse("dark\n"), 2);
        assert_eq!(parse("light"), 1);
        for value in ["system", "", "unknown", "3"] {
            assert_eq!(parse(value), 0);
        }
    }
    #[test]
    fn saves_replaces_and_preserves_valid_file_on_invalid_choice() -> io::Result<()> {
        let root =
            std::env::temp_dir().join(format!("stillane-preferences-{}", std::process::id()));
        fs::create_dir_all(&root)?;
        let file = root.join("theme");
        save(&file, 1)?;
        save(&file, 2)?;
        assert_eq!(parse(&fs::read_to_string(&file)?), 2);
        assert!(save(&file, 99).is_err());
        assert_eq!(fs::read_to_string(&file)?, "dark");
        let blocked_temporary = file.with_extension(format!("{}.tmp", std::process::id()));
        fs::create_dir(&blocked_temporary)?;
        assert!(save(&file, 1).is_err());
        assert_eq!(fs::read_to_string(&file)?, "dark");
        assert!(save(&file.join("unwritable"), 0).is_err());
        fs::remove_dir_all(root)
    }
}
