//! Small display helpers.

/// A file size such as `512 B`, `12.4 KB` or `3.1 MB`.
pub fn bytes(value: i64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = value.max(0) as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{size:.0} {}", UNITS[unit])
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

/// The date part of an RFC 3339 timestamp, e.g. `2026-12-18`.
pub fn date(timestamp: &str) -> String {
    timestamp.get(..10).unwrap_or(timestamp).to_owned()
}

/// A timestamp as `2026-12-18 14:05` (UTC).
pub fn date_time(timestamp: &str) -> String {
    match (timestamp.get(..10), timestamp.get(11..16)) {
        (Some(day), Some(time)) => format!("{day} {time}"),
        _ => timestamp.to_owned(),
    }
}

/// A path as people know it. Windows gives full paths as `\\?\C:\…` or `\\?\UNC\server\…`.
pub fn path(path: &str) -> String {
    match path.strip_prefix(r"\\?\") {
        Some(rest) => match rest.strip_prefix(r"UNC\") {
            Some(share) => format!(r"\\{share}"),
            None => rest.to_owned(),
        },
        None => path.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes() {
        assert_eq!(bytes(512), "512 B");
        assert_eq!(bytes(2048), "2.0 KB");
        assert_eq!(bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(bytes(-1), "0 B");
    }

    #[test]
    fn formats_paths() {
        assert_eq!(path(r"\\?\C:\Tài liệu\a.md"), r"C:\Tài liệu\a.md");
        assert_eq!(path(r"\\?\UNC\nas\docs\a.md"), r"\\nas\docs\a.md");
        assert_eq!(path("/home/an/a.md"), "/home/an/a.md");
    }

    #[test]
    fn formats_timestamps() {
        assert_eq!(date("2026-12-18T06:32:52.705Z"), "2026-12-18");
        assert_eq!(date_time("2026-12-18T06:32:52.705Z"), "2026-12-18 06:32");
        assert_eq!(date("bad"), "bad");
    }
}
