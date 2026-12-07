// SPDX-License-Identifier: GPL-3.0-or-later
// SigmaOS - Log Manager
// Log management SigmaOS-native component

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// Severity level of a log entry, ordered from most to least verbose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Fine-grained diagnostic information.
    Debug = 0,
    /// General informational messages.
    Info = 1,
    /// Warning conditions that do not prevent operation.
    Warning = 2,
    /// Error conditions that may affect functionality.
    Error = 3,
    /// Critical conditions requiring immediate attention.
    Critical = 4,
}

/// A single captured log record.
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// Unix timestamp (seconds) when the entry was recorded.
    pub timestamp: u64,
    /// Severity level of the entry.
    pub level: LogLevel,
    /// Subsystem or component that emitted the entry.
    pub source: String,
    /// Human-readable log message.
    pub message: String,
    /// Optional process ID associated with the entry.
    pub process_id: Option<u32>,
}

/// In-memory log manager with bounded retention.
pub struct SigmaLogManager {
    logs: Vec<LogEntry>,
    max_logs: usize,
}

impl SigmaLogManager {
    /// Create a log manager retaining at most `max_logs` entries.
    pub fn new(max_logs: usize) -> Self {
        Self {
            logs: Vec::new(),
            max_logs,
        }
    }

    /// Append a log entry, evicting the oldest entry when over capacity.
    pub fn log(
        &mut self,
        level: LogLevel,
        source: String,
        message: String,
        process_id: Option<u32>,
    ) {
        let entry = LogEntry {
            timestamp: 0,
            level,
            source,
            message,
            process_id,
        };
        self.logs.push(entry);
        if self.logs.len() > self.max_logs {
            self.logs.remove(0);
        }
    }

    /// Return all retained log entries in insertion order.
    pub fn get_logs(&self) -> &[LogEntry] {
        &self.logs
    }

    /// Return entries matching the given severity level.
    pub fn get_logs_by_level(&self, level: LogLevel) -> Vec<&LogEntry> {
        self.logs.iter().filter(|l| l.level == level).collect()
    }

    /// Return entries emitted by the given source.
    pub fn get_logs_by_source(&self, source: &str) -> Vec<&LogEntry> {
        self.logs.iter().filter(|l| l.source == source).collect()
    }

    /// Return entries associated with the given process ID.
    pub fn get_logs_by_process(&self, pid: u32) -> Vec<&LogEntry> {
        self.logs
            .iter()
            .filter(|l| l.process_id == Some(pid))
            .collect()
    }

    /// Return entries at `Error` severity or higher.
    pub fn get_error_logs(&self) -> Vec<&LogEntry> {
        self.logs
            .iter()
            .filter(|l| l.level >= LogLevel::Error)
            .collect()
    }

    /// Drop all retained entries.
    pub fn clear_logs(&mut self) {
        self.logs.clear();
    }

    /// Return the number of retained entries.
    pub fn get_log_count(&self) -> usize {
        self.logs.len()
    }

    /// Return entries whose message contains `query` (case-sensitive).
    pub fn search_logs(&self, query: &str) -> Vec<&LogEntry> {
        self.logs
            .iter()
            .filter(|l| l.message.contains(query))
            .collect()
    }
}

impl Default for SigmaLogManager {
    /// Default manager retaining up to 10,000 entries.
    fn default() -> Self {
        Self::new(10000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn test_log_manager_creation() {
        let manager = SigmaLogManager::new(100);
        assert_eq!(manager.get_logs().len(), 0);
        assert_eq!(manager.get_log_count(), 0);
    }

    #[test]
    fn test_log() {
        let mut manager = SigmaLogManager::new(100);
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Test message".to_string(),
            Some(1),
        );
        assert_eq!(manager.get_logs().len(), 1);
    }

    #[test]
    fn test_logs_by_level() {
        let mut manager = SigmaLogManager::new(100);
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Info message".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Error,
            "test".to_string(),
            "Error message".to_string(),
            Some(1),
        );
        assert_eq!(manager.get_logs_by_level(LogLevel::Error).len(), 1);
    }

    #[test]
    fn test_logs_by_source() {
        let mut manager = SigmaLogManager::new(100);
        manager.log(
            LogLevel::Info,
            "kernel".to_string(),
            "Kernel message".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Info,
            "user".to_string(),
            "User message".to_string(),
            Some(1),
        );
        assert_eq!(manager.get_logs_by_source("kernel").len(), 1);
    }

    #[test]
    fn test_error_logs() {
        let mut manager = SigmaLogManager::new(100);
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Info message".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Error,
            "test".to_string(),
            "Error message".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Critical,
            "test".to_string(),
            "Critical message".to_string(),
            Some(1),
        );
        assert_eq!(manager.get_error_logs().len(), 2);
    }

    #[test]
    fn test_max_logs() {
        let mut manager = SigmaLogManager::new(3);
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Message 1".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Message 2".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Message 3".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Message 4".to_string(),
            Some(1),
        );
        assert_eq!(manager.get_logs().len(), 3);
    }

    #[test]
    fn test_search_logs() {
        let mut manager = SigmaLogManager::new(100);
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Error occurred".to_string(),
            Some(1),
        );
        manager.log(
            LogLevel::Info,
            "test".to_string(),
            "Info message".to_string(),
            Some(1),
        );
        assert_eq!(manager.search_logs("Error").len(), 1);
    }
}
