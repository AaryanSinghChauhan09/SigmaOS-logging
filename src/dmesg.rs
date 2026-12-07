// SigmaOS Kernel Dmesg Ring Buffer & Syslog Logging Subsystem
// Reference: Linux kernel/printk/printk.c, /dev/kmsg, dmesg(1)

extern crate alloc;
use alloc::collections::VecDeque;
use alloc::string::String;
use alloc::vec::Vec;

/// Kernel log severity levels, matching the syslog priority values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum KernelLogLevel {
    /// System is unusable.
    Emerg = 0,
    /// Action must be taken immediately.
    Alert = 1,
    /// Critical conditions.
    Crit = 2,
    /// Error conditions.
    Err = 3,
    /// Warning conditions.
    Warning = 4,
    /// Normal but significant condition.
    Notice = 5,
    /// Informational message.
    Info = 6,
    /// Debug-level message.
    Debug = 7,
}

impl KernelLogLevel {
    /// Return the `<N>` priority prefix used in kernel log lines.
    pub fn prefix(&self) -> &'static str {
        match self {
            Self::Emerg => "<0>",
            Self::Alert => "<1>",
            Self::Crit => "<2>",
            Self::Err => "<3>",
            Self::Warning => "<4>",
            Self::Notice => "<5>",
            Self::Info => "<6>",
            Self::Debug => "<7>",
        }
    }
}

/// Structured Kernel Log Record
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelLogRecord {
    /// Monotonically increasing sequence number.
    pub seqnum: u64,
    /// Timestamp in nanoseconds since boot.
    pub timestamp_ns: u64,
    /// Severity level of the record.
    pub level: KernelLogLevel,
    /// Syslog facility code that produced the record.
    pub facility: u8,
    /// Log message text.
    pub message: String,
}

/// Dmesg Circular Ring Buffer
pub struct DmesgRingBuffer {
    capacity: usize,
    buffer: VecDeque<KernelLogRecord>,
    next_seqnum: u64,
    min_console_level: KernelLogLevel,
}

impl DmesgRingBuffer {
    /// Create a ring buffer holding at most `capacity` records.
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            buffer: VecDeque::with_capacity(capacity),
            next_seqnum: 1,
            min_console_level: KernelLogLevel::Warning,
        }
    }

    /// Appends a new message to the kernel log ring buffer
    pub fn log(&mut self, level: KernelLogLevel, timestamp_ns: u64, message: &str) {
        let seq = self.next_seqnum;
        self.next_seqnum += 1;

        if self.buffer.len() >= self.capacity {
            self.buffer.pop_front();
        }

        self.buffer.push_back(KernelLogRecord {
            seqnum: seq,
            timestamp_ns,
            level,
            facility: 0, // KERN facility
            message: String::from(message),
        });
    }

    /// Read all logs from the buffer
    pub fn read_all(&self) -> Vec<KernelLogRecord> {
        self.buffer.iter().cloned().collect()
    }

    /// Filter logs by maximum log level
    pub fn read_filtered(&self, max_level: KernelLogLevel) -> Vec<KernelLogRecord> {
        self.buffer
            .iter()
            .filter(|r| r.level <= max_level)
            .cloned()
            .collect()
    }

    /// Format record into standard dmesg output line: "[ 1.234567] <level> message"
    pub fn format_record(record: &KernelLogRecord) -> String {
        let sec = record.timestamp_ns / 1_000_000_000;
        let usec = (record.timestamp_ns % 1_000_000_000) / 1000;
        alloc::format!(
            "[{:5}.{:06}] {:?}: {}",
            sec,
            usec,
            record.level,
            record.message
        )
    }

    /// Minimum severity level echoed to the kernel console.
    pub fn console_level(&self) -> KernelLogLevel {
        self.min_console_level
    }

    /// Set the minimum severity level echoed to the kernel console.
    pub fn set_console_level(&mut self, level: KernelLogLevel) {
        self.min_console_level = level;
    }

    /// Whether a message at `level` would be visible on the console.
    pub fn is_console_visible(&self, level: KernelLogLevel) -> bool {
        level >= self.min_console_level
    }

    /// Drop all retained records.
    pub fn clear(&mut self) {
        self.buffer.clear();
    }

    /// Return the number of retained records.
    pub fn count(&self) -> usize {
        self.buffer.len()
    }
}
