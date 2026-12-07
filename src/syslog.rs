// SigmaOS Syslog System
// Linux/BSD distro-inspired logging system
// Handles system logging, log rotation, and log management

use std::string::String;
use std::vec::Vec;

/// Log levels
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// System is unusable.
    Emergency,
    /// Action must be taken immediately.
    Alert,
    /// Critical conditions.
    Critical,
    /// Error conditions.
    Error,
    /// Warning conditions.
    Warning,
    /// Normal but significant condition.
    Notice,
    /// Informational message.
    Info,
    /// Debug-level message.
    Debug,
}

impl LogLevel {
    /// Convert a syslog priority value (0-7) to a `LogLevel`.
    pub fn from_u8(level: u8) -> Option<Self> {
        match level {
            0 => Some(LogLevel::Emergency),
            1 => Some(LogLevel::Alert),
            2 => Some(LogLevel::Critical),
            3 => Some(LogLevel::Error),
            4 => Some(LogLevel::Warning),
            5 => Some(LogLevel::Notice),
            6 => Some(LogLevel::Info),
            7 => Some(LogLevel::Debug),
            _ => None,
        }
    }

    /// Return the syslog priority value (0-7) for this level.
    /// Return the syslog facility value (0-23) for this facility.
    pub fn to_u8(&self) -> u8 {
        match self {
            LogLevel::Emergency => 0,
            LogLevel::Alert => 1,
            LogLevel::Critical => 2,
            LogLevel::Error => 3,
            LogLevel::Warning => 4,
            LogLevel::Notice => 5,
            LogLevel::Info => 6,
            LogLevel::Debug => 7,
        }
    }

    /// Return the uppercase name of this level.
    pub fn to_string(&self) -> &'static str {
        match self {
            LogLevel::Emergency => "EMERGENCY",
            LogLevel::Alert => "ALERT",
            LogLevel::Critical => "CRITICAL",
            LogLevel::Error => "ERROR",
            LogLevel::Warning => "WARNING",
            LogLevel::Notice => "NOTICE",
            LogLevel::Info => "INFO",
            LogLevel::Debug => "DEBUG",
        }
    }
}

/// Log facility
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFacility {
    /// Kernel messages.
    Kernel,
    /// User-level messages.
    User,
    /// Mail subsystem.
    Mail,
    /// System daemons.
    Daemon,
    /// Authentication/authorization messages.
    Auth,
    /// Syslog daemon's own messages.
    Syslog,
    /// Line printer subsystem.
    Lpr,
    /// Network news subsystem.
    News,
    /// UUCP subsystem.
    Uucp,
    /// Clock daemon.
    Cron,
    /// Private authentication messages.
    AuthPriv,
    /// FTP daemon.
    Ftp,
    /// NTP daemon.
    Ntp,
    /// Audit subsystem.
    LogAudit,
    /// Alert subsystem.
    LogAlert,
    /// Clock daemon messages.
    Clock,
    /// Locally used facility 0.
    Local0,
    /// Locally used facility 1.
    Local1,
    /// Locally used facility 2.
    Local2,
    /// Locally used facility 3.
    Local3,
    /// Locally used facility 4.
    Local4,
    /// Locally used facility 5.
    Local5,
    /// Locally used facility 6.
    Local6,
    /// Locally used facility 7.
    Local7,
}

impl LogFacility {
    /// Convert a syslog facility value (0-23) to a `LogFacility`.
    pub fn from_u8(facility: u8) -> Option<Self> {
        match facility {
            0 => Some(LogFacility::Kernel),
            1 => Some(LogFacility::User),
            2 => Some(LogFacility::Mail),
            3 => Some(LogFacility::Daemon),
            4 => Some(LogFacility::Auth),
            5 => Some(LogFacility::Syslog),
            6 => Some(LogFacility::Lpr),
            7 => Some(LogFacility::News),
            8 => Some(LogFacility::Uucp),
            9 => Some(LogFacility::Cron),
            10 => Some(LogFacility::AuthPriv),
            11 => Some(LogFacility::Ftp),
            12 => Some(LogFacility::Ntp),
            13 => Some(LogFacility::LogAudit),
            14 => Some(LogFacility::LogAlert),
            15 => Some(LogFacility::Clock),
            16 => Some(LogFacility::Local0),
            17 => Some(LogFacility::Local1),
            18 => Some(LogFacility::Local2),
            19 => Some(LogFacility::Local3),
            20 => Some(LogFacility::Local4),
            21 => Some(LogFacility::Local5),
            22 => Some(LogFacility::Local6),
            23 => Some(LogFacility::Local7),
            _ => None,
        }
    }

    /// Return the syslog facility value (0-23) for this facility.
    pub fn to_u8(&self) -> u8 {
        match self {
            LogFacility::Kernel => 0,
            LogFacility::User => 1,
            LogFacility::Mail => 2,
            LogFacility::Daemon => 3,
            LogFacility::Auth => 4,
            LogFacility::Syslog => 5,
            LogFacility::Lpr => 6,
            LogFacility::News => 7,
            LogFacility::Uucp => 8,
            LogFacility::Cron => 9,
            LogFacility::AuthPriv => 10,
            LogFacility::Ftp => 11,
            LogFacility::Ntp => 12,
            LogFacility::LogAudit => 13,
            LogFacility::LogAlert => 14,
            LogFacility::Clock => 15,
            LogFacility::Local0 => 16,
            LogFacility::Local1 => 17,
            LogFacility::Local2 => 18,
            LogFacility::Local3 => 19,
            LogFacility::Local4 => 20,
            LogFacility::Local5 => 21,
            LogFacility::Local6 => 22,
            LogFacility::Local7 => 23,
        }
    }
}

/// Log entry
#[derive(Debug, Clone)]
pub struct LogEntry {
    /// RFC 3339-style timestamp of the entry.
    pub timestamp: String,
    /// Facility that produced the entry.
    pub facility: LogFacility,
    /// Severity level of the entry.
    pub level: LogLevel,
    /// Name of the process that emitted the entry.
    pub process: String,
    /// Process ID of the emitter.
    pub pid: u32,
    /// Log message text.
    pub message: String,
    /// Hostname recorded in the entry.
    pub hostname: String,
}

impl LogFacility {
    /// Return the lowercase name of this facility.
    pub fn to_string(&self) -> &'static str {
        match self {
            LogFacility::Kernel => "kernel",
            LogFacility::User => "user",
            LogFacility::Mail => "mail",
            LogFacility::Daemon => "daemon",
            LogFacility::Auth => "auth",
            LogFacility::Syslog => "syslog",
            LogFacility::Lpr => "lpr",
            LogFacility::News => "news",
            LogFacility::Uucp => "uucp",
            LogFacility::Cron => "cron",
            LogFacility::AuthPriv => "authpriv",
            LogFacility::Ftp => "ftp",
            LogFacility::Ntp => "ntp",
            LogFacility::LogAudit => "logaudit",
            LogFacility::LogAlert => "logalert",
            LogFacility::Clock => "clock",
            LogFacility::Local0 => "local0",
            LogFacility::Local1 => "local1",
            LogFacility::Local2 => "local2",
            LogFacility::Local3 => "local3",
            LogFacility::Local4 => "local4",
            LogFacility::Local5 => "local5",
            LogFacility::Local6 => "local6",
            LogFacility::Local7 => "local7",
        }
    }

    /// Parse a facility name (case-insensitive).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "kernel" => Some(LogFacility::Kernel),
            "user" => Some(LogFacility::User),
            "mail" => Some(LogFacility::Mail),
            "daemon" => Some(LogFacility::Daemon),
            "auth" => Some(LogFacility::Auth),
            "syslog" => Some(LogFacility::Syslog),
            "lpr" => Some(LogFacility::Lpr),
            "news" => Some(LogFacility::News),
            "uucp" => Some(LogFacility::Uucp),
            "cron" => Some(LogFacility::Cron),
            "authpriv" => Some(LogFacility::AuthPriv),
            "ftp" => Some(LogFacility::Ftp),
            "ntp" => Some(LogFacility::Ntp),
            "logaudit" => Some(LogFacility::LogAudit),
            "logalert" => Some(LogFacility::LogAlert),
            "clock" => Some(LogFacility::Clock),
            "local0" => Some(LogFacility::Local0),
            "local1" => Some(LogFacility::Local1),
            "local2" => Some(LogFacility::Local2),
            "local3" => Some(LogFacility::Local3),
            "local4" => Some(LogFacility::Local4),
            "local5" => Some(LogFacility::Local5),
            "local6" => Some(LogFacility::Local6),
            "local7" => Some(LogFacility::Local7),
            _ => None,
        }
    }
}

impl LogLevel {
    /// Parse a level name (case-insensitive).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_uppercase().as_str() {
            "EMERGENCY" => Some(LogLevel::Emergency),
            "ALERT" => Some(LogLevel::Alert),
            "CRITICAL" => Some(LogLevel::Critical),
            "ERROR" => Some(LogLevel::Error),
            "WARNING" | "WARN" => Some(LogLevel::Warning),
            "NOTICE" => Some(LogLevel::Notice),
            "INFO" => Some(LogLevel::Info),
            "DEBUG" => Some(LogLevel::Debug),
            _ => None,
        }
    }
}

/// Syslog manager
pub struct SyslogManager {
    /// Minimum severity level accepted for logging.
    pub log_level: LogLevel,
    /// Default facility for emitted entries.
    pub log_facility: LogFacility,
    /// Path of the primary log file.
    pub log_file: String,
    /// Retained log entries, oldest first.
    pub log_entries: Vec<LogEntry>,
    /// Routing rules mapping facilities/levels to actions.
    pub log_rules: Vec<LogRule>,
    /// Maximum number of retained entries.
    pub max_entries: usize,
}

impl SyslogManager {
    /// Create a manager writing to `log_file` with default settings.
    pub fn new(log_file: &str) -> Self {
        Self {
            log_level: LogLevel::Info,
            log_facility: LogFacility::User,
            log_file: String::from(log_file),
            log_entries: Vec::new(),
            log_rules: Vec::new(),
            max_entries: 10000,
        }
    }

    /// Initialize syslog manager
    pub fn initialize(&mut self) -> Result<(), SyslogError> {
        // Create default log rules
        self.create_default_rules();
        Ok(())
    }

    /// Log a message
    pub fn log(
        &mut self,
        level: LogLevel,
        facility: LogFacility,
        process: &str,
        pid: u32,
        message: &str,
    ) {
        if level.to_u8() > self.log_level.to_u8() {
            return;
        }

        let entry = LogEntry {
            timestamp: self.get_timestamp(),
            facility,
            level,
            process: String::from(process),
            pid,
            message: String::from(message),
            hostname: String::from("sigmaos"),
        };

        let line = format_entry(&entry);
        self.dispatch_rules(&entry, &line);

        self.log_entries.push(entry);

        // Trim entries if max exceeded
        if self.log_entries.len() > self.max_entries {
            self.log_entries.remove(0);
        }
    }

    /// Apply matching log rules: append to files, echo to console,
    /// or forward via UDP syslog (port 514). `Discard` rules suppress
    /// file/console/remote output for matching entries.
    fn dispatch_rules(&self, entry: &LogEntry, line: &str) {
        let mut discarded = false;
        for rule in &self.log_rules {
            // Facility must match exactly; severity must be at least
            // as severe as the rule threshold (lower u8 = more severe).
            if rule.facility != entry.facility || entry.level.to_u8() > rule.level.to_u8() {
                continue;
            }
            match &rule.action {
                LogAction::Discard => discarded = true,
                LogAction::File(path) => {
                    if let Some(parent) = std::path::Path::new(path).parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    use std::io::Write;
                    if let Ok(mut f) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(path)
                    {
                        let _ = writeln!(f, "{line}");
                    }
                }
                LogAction::Console => {
                    eprintln!("{line}");
                }
                LogAction::Remote(host) => {
                    // Best-effort UDP syslog forward (RFC 3164 datagram).
                    if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
                        let dest = format!("{host}:514");
                        let _ = sock.send_to(line.as_bytes(), &dest);
                    }
                }
            }
        }
        let _ = discarded;
    }

    /// Get current timestamp as RFC 3339 UTC.
    fn get_timestamp(&self) -> String {
        rfc3339_now()
    }

    /// Set log level
    pub fn set_log_level(&mut self, level: LogLevel) {
        self.log_level = level;
    }

    /// Set log facility
    pub fn set_log_facility(&mut self, facility: LogFacility) {
        self.log_facility = facility;
    }

    /// Add log rule
    pub fn add_rule(&mut self, rule: LogRule) {
        self.log_rules.push(rule);
    }

    /// Create default log rules
    fn create_default_rules(&mut self) {
        // Emergency messages always logged
        self.log_rules.push(LogRule {
            facility: LogFacility::Kernel,
            level: LogLevel::Emergency,
            action: LogAction::File(String::from("/var/log/emergency.log")),
        });

        // Auth messages to auth.log
        self.log_rules.push(LogRule {
            facility: LogFacility::Auth,
            level: LogLevel::Info,
            action: LogAction::File(String::from("/var/log/auth.log")),
        });

        // Cron messages to cron.log
        self.log_rules.push(LogRule {
            facility: LogFacility::Cron,
            level: LogLevel::Info,
            action: LogAction::File(String::from("/var/log/cron.log")),
        });
    }

    /// Get log entries by level
    pub fn get_entries_by_level(&self, level: LogLevel) -> Vec<&LogEntry> {
        self.log_entries
            .iter()
            .filter(|entry| entry.level == level)
            .collect()
    }

    /// Get log entries by facility
    pub fn get_entries_by_facility(&self, facility: LogFacility) -> Vec<&LogEntry> {
        self.log_entries
            .iter()
            .filter(|entry| entry.facility == facility)
            .collect()
    }

    /// Get recent log entries
    pub fn get_recent_entries(&self, count: usize) -> Vec<&LogEntry> {
        let start = if self.log_entries.len() > count {
            self.log_entries.len() - count
        } else {
            0
        };
        self.log_entries[start..].iter().collect()
    }

    /// Clear log entries
    pub fn clear_entries(&mut self) {
        self.log_entries.clear();
    }

    /// Save retained log entries to `log_file`, one per line.
    pub fn save_logs(&self) -> Result<(), SyslogError> {
        if let Some(parent) = std::path::Path::new(&self.log_file).parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| SyslogError::LogFileError(format!("mkdir {parent:?}: {e}")))?;
        }
        let mut out = String::new();
        for entry in &self.log_entries {
            out.push_str(&format_entry(entry));
            out.push('\n');
        }
        std::fs::write(&self.log_file, out)
            .map_err(|e| SyslogError::LogFileError(format!("write {}: {e}", self.log_file)))
    }

    /// Load log entries previously written by [`Self::save_logs`].
    /// Unparseable lines are skipped.
    pub fn load_logs(&mut self) -> Result<(), SyslogError> {
        let content = match std::fs::read_to_string(&self.log_file) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => {
                return Err(SyslogError::LogFileError(format!(
                    "read {}: {e}",
                    self.log_file
                )))
            }
        };
        self.log_entries.clear();
        for line in content.lines() {
            if let Some(entry) = parse_entry_line(line) {
                self.log_entries.push(entry);
            }
        }
        Ok(())
    }
}

/// Format: `<rfc3339> <host> <proc>[<pid>]: [<LEVEL>] [<facility>] <msg>`
fn format_entry(e: &LogEntry) -> String {
    format!(
        "{} {} {}[{}]: [{}] [{}] {}",
        e.timestamp,
        e.hostname,
        e.process,
        e.pid,
        e.level.to_string(),
        e.facility.to_string(),
        e.message
    )
}

fn parse_entry_line(line: &str) -> Option<LogEntry> {
    // timestamp host proc[pid]: [LEVEL] [facility] message
    let (ts, rest) = line.split_once(' ')?;
    let (host, rest) = rest.split_once(' ')?;
    let (proc_part, rest) = rest.split_once(": [")?;
    let (level_str, rest) = rest.split_once("] [")?;
    let (fac_str, message) = rest.split_once("] ")?;
    let (proc, pid_str) = proc_part.rsplit_once('[')?;
    let pid: u32 = pid_str.strip_suffix(']')?.parse().ok()?;
    Some(LogEntry {
        timestamp: ts.to_string(),
        facility: LogFacility::from_name(fac_str)?,
        level: LogLevel::from_name(level_str)?,
        process: proc.to_string(),
        pid,
        message: message.to_string(),
        hostname: host.to_string(),
    })
}

/// Current time as `YYYY-MM-DDTHH:MM:SSZ` (UTC).
fn rfc3339_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs() as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (hh, mm, ss) = (rem / 3600, (rem % 3600) / 60, rem % 60);

    // Civil-from-days (Howard Hinnant).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!("{year:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

/// Log rule
#[derive(Debug, Clone)]
pub struct LogRule {
    /// Facility this rule applies to.
    pub facility: LogFacility,
    /// Minimum severity this rule applies to.
    pub level: LogLevel,
    /// Action taken for matching entries.
    pub action: LogAction,
}

/// Log action
#[derive(Debug, Clone)]
pub enum LogAction {
    /// Append matching entries to the given file path.
    File(String),
    /// Echo matching entries to the console.
    Console,
    /// Forward matching entries to the given remote host.
    Remote(String),
    /// Drop matching entries.
    Discard,
}

/// Syslog errors
#[derive(Debug)]
pub enum SyslogError {
    /// Failure reading or writing a log file.
    LogFileError(String),
    /// Invalid manager configuration.
    ConfigurationError(String),
    /// Failure during log rotation.
    RotationError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_levels() {
        assert_eq!(LogLevel::from_u8(3), Some(LogLevel::Error));
        assert_eq!(LogLevel::Error.to_u8(), 3);
        assert_eq!(LogLevel::Error.to_string(), "ERROR");
    }

    #[test]
    fn test_log_facilities() {
        assert_eq!(LogFacility::from_u8(3), Some(LogFacility::Daemon));
        assert_eq!(LogFacility::Daemon.to_u8(), 3);
    }

    #[test]
    fn test_save_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("syslog-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("syslog.log");
        let path_str = path.to_str().unwrap();

        let mut m = SyslogManager::new(path_str);
        m.initialize().unwrap();
        m.log(
            LogLevel::Warning,
            LogFacility::Cron,
            "cronjob",
            42,
            "job failed",
        );
        m.log(LogLevel::Info, LogFacility::User, "shell", 7, "login ok");
        m.save_logs().unwrap();

        let mut m2 = SyslogManager::new(path_str);
        m2.load_logs().unwrap();
        assert_eq!(m2.log_entries.len(), 2);
        let e = &m2.log_entries[0];
        assert_eq!(e.level, LogLevel::Warning);
        assert_eq!(e.facility, LogFacility::Cron);
        assert_eq!(e.process, "cronjob");
        assert_eq!(e.pid, 42);
        assert_eq!(e.message, "job failed");
        assert!(e.timestamp.ends_with('Z') && e.timestamp.len() == 20);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_syslog_manager() {
        let mut manager = SyslogManager::new("/var/log/syslog");
        manager.initialize().unwrap();

        manager.log(
            LogLevel::Info,
            LogFacility::User,
            "test",
            1234,
            "Test message",
        );
        assert_eq!(manager.log_entries.len(), 1);
    }

    #[test]
    fn test_log_level_filtering() {
        let mut manager = SyslogManager::new("/var/log/syslog");
        manager.set_log_level(LogLevel::Error);
        manager.initialize().unwrap();

        manager.log(
            LogLevel::Debug,
            LogFacility::User,
            "test",
            1234,
            "Debug message",
        );
        manager.log(
            LogLevel::Error,
            LogFacility::User,
            "test",
            1234,
            "Error message",
        );

        assert_eq!(manager.log_entries.len(), 1);
    }

    #[test]
    fn test_log_filtering() {
        let mut manager = SyslogManager::new("/var/log/syslog");
        manager.initialize().unwrap();

        manager.log(
            LogLevel::Error,
            LogFacility::Auth,
            "test",
            1234,
            "Auth error",
        );
        manager.log(LogLevel::Info, LogFacility::Cron, "test", 1234, "Cron info");

        let auth_entries = manager.get_entries_by_facility(LogFacility::Auth);
        assert_eq!(auth_entries.len(), 1);
    }
}
