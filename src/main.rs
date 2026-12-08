// SigmaOS-logging CLI — journalctl-style interface over the real
// syslog parser/manager (RFC 3164-style entries, facilities, levels).
//
// Usage:
//   sigmaos-log write <message> [--level L] [--facility F] [--proc NAME] [--pid N]
//   sigmaos-log tail [-n COUNT] [--level L] [--facility F]
//   sigmaos-log search <query>
//   sigmaos-log clear
//
// Log store: $SIGMAOS_LOG_FILE, else
// $XDG_STATE_HOME/sigmaos/syslog.log, else ~/.local/state/sigmaos/syslog.log.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use logging::syslog::{LogEntry, LogFacility, LogLevel, SyslogManager};

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-log <write|tail|search|clear> [args]\n\
         \n\
         commands:\n\
         \x20 write <message> [--level L] [--facility F] [--proc NAME] [--pid N]\n\
         \x20 tail [-n COUNT] [--level L] [--facility F]\n\
         \x20 search <query>\n\
         \x20 clear"
    );
    std::process::exit(2);
}

fn log_path() -> PathBuf {
    if let Ok(p) = env::var("SIGMAOS_LOG_FILE") {
        return PathBuf::from(p);
    }
    if let Ok(xdg) = env::var("XDG_STATE_HOME") {
        return PathBuf::from(xdg).join("sigmaos/syslog.log");
    }
    if let Ok(home) = env::var("HOME") {
        return PathBuf::from(home).join(".local/state/sigmaos/syslog.log");
    }
    PathBuf::from("/tmp/sigmaos-syslog.log")
}

fn open_manager() -> Result<SyslogManager, String> {
    let path = log_path().to_string_lossy().into_owned();
    let mut mgr = SyslogManager::new(&path);
    mgr.initialize().map_err(|e| format!("init: {e:?}"))?;
    mgr.load_logs().map_err(|e| format!("load: {e:?}"))?;
    Ok(mgr)
}

fn parse_level(s: &str) -> Result<LogLevel, String> {
    LogLevel::from_name(s).ok_or_else(|| format!("unknown level: {s}"))
}

fn parse_facility(s: &str) -> Result<LogFacility, String> {
    LogFacility::from_name(s).ok_or_else(|| format!("unknown facility: {s}"))
}

fn opt_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn print_entry(e: &LogEntry) {
    println!(
        "{} {} {}[{}]: [{}] [{}] {}",
        e.timestamp,
        e.hostname,
        e.process,
        e.pid,
        e.level.to_string(),
        e.facility.to_string(),
        e.message
    );
}

fn cmd_write(rest: &[String]) -> Result<(), String> {
    let mut msg_parts = Vec::new();
    let mut i = 0;
    let mut level = LogLevel::Info;
    let mut facility = LogFacility::User;
    let mut proc = "sigmaos-log".to_string();
    let mut pid: u32 = std::process::id();
    while i < rest.len() {
        match rest[i].as_str() {
            "--level" => {
                i += 1;
                level = parse_level(rest.get(i).map_or("", String::as_str))?;
            }
            "--facility" => {
                i += 1;
                facility = parse_facility(rest.get(i).map_or("", String::as_str))?;
            }
            "--proc" => {
                i += 1;
                if let Some(v) = rest.get(i) {
                    proc = v.clone();
                }
            }
            "--pid" => {
                i += 1;
                if let Some(v) = rest.get(i).and_then(|s| s.parse().ok()) {
                    pid = v;
                }
            }
            s if s.starts_with("--") => return Err(format!("unknown flag: {s}")),
            s => msg_parts.push(s.to_string()),
        }
        i += 1;
    }
    if msg_parts.is_empty() {
        return Err("write requires a message".into());
    }
    let mut mgr = open_manager()?;
    let msg = msg_parts.join(" ");
    mgr.log(level, facility, &proc, pid, &msg);
    mgr.save_logs().map_err(|e| format!("save: {e:?}"))?;
    println!("logged [{}] {}: {}", level.to_string(), proc, msg);
    Ok(())
}

fn cmd_tail(rest: &[String]) -> Result<(), String> {
    let count: usize = opt_value(rest, "-n")
        .or_else(|| opt_value(rest, "--lines"))
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    let level_filter = match opt_value(rest, "--level") {
        Some(l) => Some(parse_level(&l)?),
        None => None,
    };
    let facility_filter = match opt_value(rest, "--facility") {
        Some(f) => Some(parse_facility(&f)?),
        None => None,
    };
    let mgr = open_manager()?;
    let entries: Vec<&LogEntry> = mgr
        .get_recent_entries(count)
        .into_iter()
        .filter(|e| {
            level_filter.is_none_or(|lv| e.level == lv)
                && facility_filter.is_none_or(|fv| e.facility == fv)
        })
        .collect();
    for e in entries {
        print_entry(e);
    }
    Ok(())
}

fn cmd_search(rest: &[String]) -> Result<(), String> {
    let query = rest
        .iter()
        .find(|s| !s.starts_with("--"))
        .ok_or("search requires a query")?;
    let mgr = open_manager()?;
    for e in &mgr.log_entries {
        if e.message.contains(query.as_str())
            || e.process.contains(query.as_str())
            || e.hostname.contains(query.as_str())
        {
            print_entry(e);
        }
    }
    Ok(())
}

fn cmd_clear() -> Result<(), String> {
    let mut mgr = open_manager()?;
    mgr.clear_entries();
    mgr.save_logs().map_err(|e| format!("save: {e:?}"))?;
    println!("cleared {}", log_path().display());
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result = match args[0].as_str() {
        "write" => cmd_write(&args[1..]),
        "tail" => cmd_tail(&args[1..]),
        "search" => cmd_search(&args[1..]),
        "clear" => cmd_clear(),
        other => Err(format!("unknown command: {other}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sigmaos-log: {e}");
            ExitCode::FAILURE
        }
    }
}
