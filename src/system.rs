use std::fs;

const UNKNOWN: &str = "Unknown";

pub struct OsInfo {
    pub name: String,
    pub version: String,
}

pub fn parse_os_release(text: &str) -> OsInfo {
    let mut name = None;
    let mut version = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"').to_string();
        match key {
            "PRETTY_NAME" => name = Some(value),
            "VERSION_ID" => version = Some(value),
            _ => {}
        }
    }
    OsInfo {
        name: name.unwrap_or_else(|| UNKNOWN.into()),
        version: version.unwrap_or_else(|| UNKNOWN.into()),
    }
}

pub fn os_release() -> OsInfo {
    let text = fs::read_to_string("/etc/os-release").unwrap_or_default();
    parse_os_release(&text)
}

pub fn kernel() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| UNKNOWN.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_and_plain_values() {
        let info = parse_os_release("PRETTY_NAME=\"Nexonix Linux\"\nVERSION_ID=0.1\nID=nexonix\n");
        assert_eq!(info.name, "Nexonix Linux");
        assert_eq!(info.version, "0.1");
    }

    #[test]
    fn falls_back_to_unknown() {
        let info = parse_os_release("ID=nexonix\nnot a pair\n");
        assert_eq!(info.name, "Unknown");
        assert_eq!(info.version, "Unknown");
    }
}
