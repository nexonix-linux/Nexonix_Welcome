use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn marker(config_dir: &Path) -> PathBuf {
    config_dir.join("nexonix").join("welcome-disabled")
}

pub fn is_disabled_in(config_dir: &Path) -> bool {
    marker(config_dir).exists()
}

pub fn set_disabled_in(config_dir: &Path, disabled: bool) -> io::Result<()> {
    let path = marker(config_dir);
    if disabled {
        fs::create_dir_all(path.parent().unwrap_or(config_dir))?;
        fs::write(&path, "")
    } else {
        match fs::remove_file(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

pub fn is_disabled() -> bool {
    is_disabled_in(&gtk::glib::user_config_dir())
}

pub fn set_disabled(disabled: bool) -> io::Result<()> {
    set_disabled_in(&gtk::glib::user_config_dir(), disabled)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("nexonix-welcome-{}-{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn disabled_round_trip() {
        let dir = temp_dir("round-trip");
        assert!(!is_disabled_in(&dir));
        set_disabled_in(&dir, true).unwrap();
        assert!(is_disabled_in(&dir));
        set_disabled_in(&dir, false).unwrap();
        assert!(!is_disabled_in(&dir));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn enabling_when_nothing_is_stored_is_fine() {
        let dir = temp_dir("fresh");
        assert!(set_disabled_in(&dir, false).is_ok());
    }
}
