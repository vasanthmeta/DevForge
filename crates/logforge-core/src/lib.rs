//! Shared types and utilities for LogForge.

/// Supported log levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

/// Detect a common log-level token in a line.
pub fn detect_level(line: &str) -> Option<LogLevel> {
    let upper = line.to_ascii_uppercase();
    [
        ("ERROR", LogLevel::Error),
        ("FATAL", LogLevel::Error),
        ("WARN", LogLevel::Warn),
        ("WARNING", LogLevel::Warn),
        ("INFO", LogLevel::Info),
        ("DEBUG", LogLevel::Debug),
        ("TRACE", LogLevel::Trace),
    ]
    .into_iter()
    .find_map(|(token, level)| {
        upper
            .match_indices(token)
            .any(|(index, _)| {
                let before = upper[..index].chars().next_back();
                let after = upper[index + token.len()..].chars().next();
                let boundary = |ch: Option<char>| {
                    ch.map(|c| !c.is_ascii_alphanumeric() && c != '_')
                        .unwrap_or(true)
                };
                boundary(before) && boundary(after)
            })
            .then_some(level)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_levels() {
        assert_eq!(detect_level("2026-01-01 ERROR failed"), Some(LogLevel::Error));
        assert_eq!(detect_level("WARN: slow"), Some(LogLevel::Warn));
        assert_eq!(detect_level("INFO started"), Some(LogLevel::Info));
        assert_eq!(detect_level("DEBUG detail"), Some(LogLevel::Debug));
        assert_eq!(detect_level("TRACE detail"), Some(LogLevel::Trace));
    }

    #[test]
    fn ignores_level_substrings() {
        assert_eq!(detect_level("the word terror is here"), None);
    }
}
