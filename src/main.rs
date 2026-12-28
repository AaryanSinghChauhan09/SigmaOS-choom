// SPDX-License-Identifier: GPL-3.0-or-later
//! choom — display and adjust OOM-killer score.
//! Port of util-linux `choom(1)`.

#![forbid(unsafe_code)]

use sigmaos_choom::{errno_str, exec_command, parse_s32, read_score_file, write_score_adj};
use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "\
\nUsage:
 choom [options] -p pid
 choom [options] -n number -p pid
 choom [options] -n number [--] command [args...]]

Display and adjust OOM-killer score.

Options:
 -n, --adjust <num>     specify the adjust score value
 -p, --pid <num>        process ID

 -h, --help             display this help
 -V, --version          display version

For more details see choom(1).
";

fn errtryhelp(msg: String) -> ExitCode {
    eprintln!("choom: {msg}");
    eprintln!("Try 'choom --help' for more information.");
    ExitCode::from(1)
}

fn warnx_tryhelp(msg: String) -> ExitCode {
    // warnx + errtryhelp: two stderr lines
    eprintln!("choom: {msg}");
    eprintln!("Try 'choom --help' for more information.");
    ExitCode::from(1)
}

fn errx_errno(msg: String, e: i32) -> ExitCode {
    if e == 0 {
        eprintln!("choom: {msg}");
    } else {
        eprintln!("choom: {msg}: {}", errno_str(e));
    }
    ExitCode::from(1)
}

struct Opts {
    pid: i32,
    adj: i32,
    has_adj: bool,
    operands: Vec<String>,
}

fn resolve_long(name: &str) -> Option<char> {
    const LONGS: &[(&str, char)] = &[
        ("adjust", 'n'),
        ("pid", 'p'),
        ("help", 'h'),
        ("version", 'V'),
    ];
    if let Some((_, c)) = LONGS.iter().find(|(n, _)| *n == name) {
        return Some(*c);
    }
    let m: Vec<char> = LONGS
        .iter()
        .filter(|(n, _)| n.starts_with(name))
        .map(|(_, c)| *c)
        .collect();
    if m.len() == 1 {
        Some(m[0])
    } else {
        None
    }
}

fn ambiguous_long(name: &str) -> Vec<&'static str> {
    const LONGS: &[(&str, char)] = &[
        ("adjust", 'n'),
        ("pid", 'p'),
        ("help", 'h'),
        ("version", 'V'),
    ];
    LONGS
        .iter()
        .filter(|(n, _)| n.starts_with(name))
        .map(|(n, _)| *n)
        .collect()
}

fn parse(args: &[String]) -> Result<Opts, ExitCode> {
    let mut o = Opts {
        pid: 0,
        adj: 0,
        has_adj: false,
        operands: Vec::new(),
    };
    let mut i = 0;
    let mut no_more = false;
    while i < args.len() {
        let a = &args[i];
        if no_more || !a.starts_with('-') || a == "-" {
            o.operands.push(a.clone());
            i += 1;
            continue;
        }
        if a == "--" {
            no_more = true;
            i += 1;
            continue;
        }
        if let Some(long) = a.strip_prefix("--") {
            let (name, attached) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (long, None),
            };
            let c = match resolve_long(name) {
                Some(c) => c,
                None => {
                    let amb = ambiguous_long(name);
                    if amb.len() > 1 {
                        let poss: Vec<String> = amb.iter().map(|n| format!("'--{n}'")).collect();
                        return Err(errtryhelp(format!(
                            "option '--{name}' is ambiguous; possibilities: {}",
                            poss.join(" ")
                        )));
                    }
                    return Err(errtryhelp(format!("unrecognized option '--{name}'")));
                }
            };
            let needs_arg = matches!(c, 'n' | 'p');
            let arg = if needs_arg {
                match attached {
                    Some(v) => Some(v),
                    None => {
                        i += 1;
                        if i >= args.len() {
                            return Err(errtryhelp(format!(
                                "option '--{}' requires an argument",
                                match c {
                                    'n' => "adjust",
                                    'p' => "pid",
                                    _ => unreachable!(),
                                }
                            )));
                        }
                        Some(args[i].clone())
                    }
                }
            } else {
                if attached.is_some() {
                    return Err(errtryhelp(format!(
                        "option '--{}' doesn't allow an argument",
                        match c {
                            'h' => "help",
                            'V' => "version",
                            _ => unreachable!(),
                        }
                    )));
                }
                None
            };
            apply(&mut o, c, arg)?;
        } else {
            let chars: Vec<char> = a[1..].chars().collect();
            let mut j = 0;
            while j < chars.len() {
                let ch = chars[j];
                match ch {
                    'h' | 'V' => apply(&mut o, ch, None)?,
                    'n' | 'p' => {
                        let rest: String = chars[j + 1..].iter().collect();
                        let v = if !rest.is_empty() {
                            rest
                        } else {
                            i += 1;
                            if i >= args.len() {
                                return Err(errtryhelp(format!(
                                    "option requires an argument -- '{ch}'"
                                )));
                            }
                            args[i].clone()
                        };
                        apply(&mut o, ch, Some(v))?;
                        j = chars.len();
                    }
                    _ => {
                        return Err(errtryhelp(format!("invalid option -- '{ch}'")));
                    }
                }
                j += 1;
            }
        }
        i += 1;
    }
    Ok(o)
}

fn apply(o: &mut Opts, c: char, arg: Option<String>) -> Result<(), ExitCode> {
    match c {
        'p' => {
            let v = arg.unwrap_or_default();
            match parse_s32(&v) {
                Ok(p) => o.pid = p,
                Err(e) => {
                    return Err(errx_errno(format!("invalid PID argument: '{v}'"), e));
                }
            }
        }
        'n' => {
            let v = arg.unwrap_or_default();
            match parse_s32(&v) {
                Ok(a) => {
                    o.adj = a;
                    o.has_adj = true;
                }
                Err(e) => {
                    return Err(errx_errno(format!("invalid adjust argument: '{v}'"), e));
                }
            }
        }
        'h' => {
            print!("{USAGE}");
            let _ = std::io::stdout().flush();
            std::process::exit(0);
        }
        'V' => {
            println!("choom from util-linux 2.41.3");
            std::process::exit(0);
        }
        _ => unreachable!(),
    }
    Ok(())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let o = match parse(&argv) {
        Ok(o) => o,
        Err(code) => return code,
    };
    let pid = o.pid;
    let has_adj = o.has_adj;

    if !o.operands.is_empty() && pid != 0 {
        return warnx_tryhelp(format!("invalid argument: {}", o.operands[0]));
    }
    if pid == 0 && o.operands.is_empty() {
        return warnx_tryhelp("no PID or COMMAND specified".to_string());
    }
    if !o.operands.is_empty() && !has_adj {
        return warnx_tryhelp("no OOM score adjust value specified".to_string());
    }

    // pc = /proc/{pid or self}
    let target_pid = if pid != 0 {
        pid
    } else {
        std::process::id() as i32
    };

    if !has_adj {
        // Show
        match read_score_file(target_pid, "oom_score") {
            Ok(score) => println!("pid {pid}'s current OOM score: {score}"),
            Err(e) => {
                return errx_errno(
                    "failed to read OOM score value".to_string(),
                    e.raw_os_error().unwrap_or(0),
                );
            }
        }
        match read_score_file(target_pid, "oom_score_adj") {
            Ok(adj) => println!("pid {pid}'s current OOM score adjust value: {adj}"),
            Err(e) => {
                return errx_errno(
                    "failed to read OOM score adjust value".to_string(),
                    e.raw_os_error().unwrap_or(0),
                );
            }
        }
        return ExitCode::from(0);
    }

    if pid != 0 {
        // Change another process
        let old = match read_score_file(target_pid, "oom_score_adj") {
            Ok(v) => v,
            Err(e) => {
                return errx_errno(
                    "failed to read OOM score adjust value".to_string(),
                    e.raw_os_error().unwrap_or(0),
                );
            }
        };
        if let Err(e) = write_score_adj(target_pid, o.adj as i64) {
            return errx_errno(
                "failed to set score adjust value".to_string(),
                e.raw_os_error().unwrap_or(0),
            );
        }
        println!(
            "pid {pid}'s OOM score adjust value changed from {old} to {}",
            o.adj
        );
        return ExitCode::from(0);
    }

    // Exec mode: set own score then execvp
    if let Err(e) = write_score_adj(target_pid, o.adj as i64) {
        return errx_errno(
            "failed to set score adjust value".to_string(),
            e.raw_os_error().unwrap_or(0),
        );
    }
    match exec_command(&o.operands) {
        Ok(_) => unreachable!(),
        Err(errno) => {
            eprintln!(
                "choom: failed to execute {}: {}",
                o.operands[0],
                errno_str(errno)
            );
            // errexec: ENOENT → 127, EACCES → 126, else 126
            let rc = if errno == libc::ENOENT { 127 } else { 126 };
            ExitCode::from(rc)
        }
    }
}
