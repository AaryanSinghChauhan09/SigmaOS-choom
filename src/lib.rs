// SPDX-License-Identifier: GPL-3.0-or-later
//! choom — display and adjust OOM-killer score.
//!
//! Faithful port of util-linux `choom(1)` semantics over
//! `/proc/<pid>/oom_score{,_adj}`:
//!
//! - `-p/--pid` targets a process (pid 0 is falsy like the C `pid_t`)
//! - `-n/--adjust` sets `oom_score_adj` (requires privilege to lower)
//! - no `-n` → print current `oom_score` and `oom_score_adj`
//! - `-n` + command → set own score then `execvp`
//! - `strtos32` base-10 parsing for pid and adjust values

use std::io;

/// `strtos32` port: base-10 `strtol` semantics — leading whitespace
/// and sign allowed, trailing junk rejected, ERANGE reported.
/// Returns `(value, errno)` where errno is 0 or ERANGE(34).
pub fn parse_s32(s: &str) -> Result<i32, i32> {
    let t = s.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == '\u{b}');
    let (neg, digits) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let nd = digits.bytes().take_while(|b| b.is_ascii_digit()).count();
    if nd == 0 || nd != digits.len() {
        return Err(0);
    }
    // accumulate as i64 to detect range
    let mut v: i64 = 0;
    for &d in &digits.as_bytes()[..nd] {
        v = v.saturating_mul(10).saturating_add((d - b'0') as i64);
        if v > i64::from(i32::MAX) + 1 {
            return Err(34);
        }
    }
    let signed = if neg { -v } else { v };
    if signed < i64::from(i32::MIN) || signed > i64::from(i32::MAX) {
        return Err(34);
    }
    Ok(signed as i32)
}

/// Read a procfs integer file (`oom_score` / `oom_score_adj`).
pub fn read_score_file(pid: i32, name: &str) -> io::Result<i64> {
    let path = format!("/proc/{pid}/{name}");
    let data = std::fs::read_to_string(&path)?;
    let t = data.trim();
    t.parse::<i64>()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "parse error"))
}

/// Write `oom_score_adj` (decimal, no newline — like `ul_path_write_s64`).
pub fn write_score_adj(pid: i32, adj: i64) -> io::Result<()> {
    let path = format!("/proc/{pid}/oom_score_adj");
    std::fs::write(&path, adj.to_string())
}

/// Bare strerror text.
pub fn errno_str(e: i32) -> String {
    if e == 0 {
        return String::new();
    }
    unsafe {
        let p = libc::strerror(e);
        if p.is_null() {
            return format!("Unknown error {e}");
        }
        std::ffi::CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}

/// `execvp` wrapper — never returns on success; Err(errno) on failure.
pub fn exec_command(args: &[String]) -> Result<Infallible, i32> {
    use std::ffi::CString;
    let c_args: Vec<CString> = args
        .iter()
        .map(|s| CString::new(s.as_bytes()).unwrap_or_default())
        .collect();
    let mut argv: Vec<*const libc::c_char> = c_args.iter().map(|c| c.as_ptr()).collect();
    argv.push(std::ptr::null());
    let file = CString::new(args[0].as_bytes()).unwrap_or_default();
    unsafe {
        libc::execvp(file.as_ptr(), argv.as_ptr());
    }
    Err(io::Error::last_os_error().raw_os_error().unwrap_or(0))
}

/// Marker type for the never-returning exec path.
pub enum Infallible {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_s32_basics() {
        assert_eq!(parse_s32("50"), Ok(50));
        assert_eq!(parse_s32("-5"), Ok(-5));
        assert_eq!(parse_s32("+50"), Ok(50));
        assert_eq!(parse_s32(" 50"), Ok(50));
        assert_eq!(parse_s32("010"), Ok(10)); // base 10, not octal
        assert_eq!(parse_s32("0x10"), Err(0));
        assert_eq!(parse_s32("50x"), Err(0));
        assert_eq!(parse_s32("1.5"), Err(0));
        assert_eq!(parse_s32(""), Err(0));
        assert_eq!(parse_s32("-"), Err(0));
    }

    #[test]
    fn parse_s32_range() {
        assert_eq!(parse_s32("2147483647"), Ok(i32::MAX));
        assert_eq!(parse_s32("-2147483648"), Ok(i32::MIN));
        assert_eq!(parse_s32("2147483648"), Err(34));
        assert_eq!(parse_s32("99999999999999999999"), Err(34));
        assert_eq!(parse_s32("-99999999999999999999"), Err(34));
    }

    #[test]
    fn self_score_roundtrip() {
        let pid = std::process::id() as i32;
        let adj = read_score_file(pid, "oom_score_adj").unwrap();
        write_score_adj(pid, adj + 1).unwrap();
        assert_eq!(read_score_file(pid, "oom_score_adj").unwrap(), adj + 1);
        write_score_adj(pid, adj).unwrap();
        assert!(read_score_file(pid, "oom_score").is_ok());
    }
}
