//! Rounds as JSON lines under ~/.local/share/dialtone, the same layout RedLine uses on every OS.
//! Rotates at 2 MB to one `.1` file, so the log can never grow without bound.

use dialtone_core::Round;
use std::io::Write;
use std::path::PathBuf;

const ROTATE_BYTES: u64 = 2 * 1024 * 1024;

pub fn path() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default();
    PathBuf::from(home).join(".local/share/dialtone/rounds.jsonl")
}

/// Logging must never stop measuring, so a failure is reported on stderr and the round goes on.
pub fn append(round: &Round) {
    if let Err(e) = try_append(round) {
        eprintln!("dialtonectl: could not write {}: {e}", path().display());
    }
}

fn try_append(round: &Round) -> std::io::Result<()> {
    let p = path();
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if std::fs::metadata(&p).is_ok_and(|m| m.len() > ROTATE_BYTES) {
        std::fs::rename(&p, p.with_extension("jsonl.1"))?;
    }
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&p)?;
    writeln!(f, "{}", line(round))
}

pub fn line(r: &Round) -> String {
    let num = |v: &Option<f64>| v.map_or_else(|| "null".into(), |x| format!("{x:.1}"));
    let dns: Vec<String> = r.dns_ms.iter().map(num).collect();
    format!("{{\"at_ms\":{},\"dns_ms\":[{}],\"connect_ms\":{}}}", r.at_ms, dns.join(","), num(&r.connect_ms))
}

pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_line() {
        let r = Round { at_ms: 5, dns_ms: vec![Some(12.34), None], connect_ms: None };
        assert_eq!(line(&r), r#"{"at_ms":5,"dns_ms":[12.3,null],"connect_ms":null}"#);
    }

    #[test]
    fn quoting() {
        assert_eq!(quote("a\"b\\c\n"), r#""a\"b\\c\u000a""#);
    }
}
