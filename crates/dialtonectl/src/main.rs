//! `dialtonectl status [--json]`, `dialtonectl watch`, `dialtonectl log`.
//! Every round is appended to the JSONL log so a bad hour can be replayed afterwards.

mod log;

use dialtone_core::verdict::ms;
use dialtone_core::{
    Display, Level, Round, Stats, Thresholds, Verdict, evaluate, next_interval_s, summarize, window,
};
use dialtone_probe::{ProbeConfig, now_ms, run_round};
use std::process::ExitCode;
use std::time::Duration;

const HISTORY_CAP: usize = 32;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = args.iter().any(|a| a == "--json");
    match args.first().map(String::as_str) {
        Some("status") | None => status(json),
        Some("watch") => watch(),
        Some("log") => {
            println!("{}", log::path().display());
            ExitCode::SUCCESS
        }
        Some("help" | "-h" | "--help") => {
            println!("{HELP}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("dialtonectl: unknown command `{other}`\n\n{HELP}");
            ExitCode::from(2)
        }
    }
}

const HELP: &str = "dialtonectl: network quality at a glance

  status [--json]   One round now (about 1 KB of traffic) and the verdict
  watch             Keep measuring, paced by power source; prints each round
  log               Path of the round log

Exit code for status: 0 clear, 1 strained, 2 poor, 3 offline.";

fn status(json: bool) -> ExitCode {
    let round = run_round(&ProbeConfig::default());
    log::append(&round);
    let rounds = [round];
    let stats = summarize(&rounds);
    let verdict = evaluate(&stats, &Thresholds::default());
    if json {
        println!("{}", status_json(&stats, &verdict));
    } else {
        print_status(&stats, &verdict);
    }
    ExitCode::from(match verdict.level {
        Level::Green | Level::Unknown => 0,
        Level::Amber => 1,
        Level::Red => 2,
        Level::Offline => 3,
    })
}

fn print_status(s: &Stats, v: &Verdict) {
    println!("{}", v.level.label());
    println!("  loss      {:.0}% ({} of {} probes)", s.loss_pct, s.lost, s.sent);
    println!("  latency   {}", opt(s.rtt_ms));
    println!("  jitter    {}", opt(s.jitter_ms));
    println!("  connect   {}", if s.connect_failed { "failed".into() } else { opt(s.connect_ms) });
    for r in &v.reasons {
        println!("  why       {}", r.text);
    }
    if s.rounds == 1 {
        println!("  (one round; loss reads in 20% steps until `watch` builds a window)");
    }
}

fn watch() -> ExitCode {
    let cfg = ProbeConfig::default();
    let thresholds = Thresholds::default();
    let mut rounds: Vec<Round> = Vec::new();
    let mut display = Display::default();
    let mut poor_since: Option<u64> = None;
    println!("Watching. Ctrl+C to stop. Log: {}", log::path().display());
    loop {
        let round = run_round(&cfg);
        log::append(&round);
        rounds.push(round);
        if rounds.len() > HISTORY_CAP {
            rounds.remove(0);
        }
        let now = now_ms();
        let stats = summarize(window(&rounds, now));
        let verdict = evaluate(&stats, &thresholds);
        let changed = display.update(verdict.level);
        let shown = display.shown();
        poor_since = match (shown, poor_since) {
            (Level::Red, None) => Some(now),
            (Level::Red, kept) => kept,
            _ => None,
        };
        let power = dialtone_platform::power();
        let poor_for_s = poor_since.map_or(0, |t| now.saturating_sub(t) / 1000);
        let next = next_interval_s(power, shown, poor_for_s);
        println!(
            "{}  {:<9} loss {:>3.0}%  rtt {:>7}  jitter {:>7}  connect {:>7}  next {next}s ({power:?})",
            clock_utc(now),
            shown.label(),
            stats.loss_pct,
            opt(stats.rtt_ms),
            opt(stats.jitter_ms),
            if stats.connect_failed { "failed".into() } else { opt(stats.connect_ms) },
        );
        if let Some(level) = changed {
            let why: Vec<&str> = verdict.reasons.iter().map(|r| r.text.as_str()).collect();
            println!(
                "          now {}{}",
                level.label(),
                if why.is_empty() { String::new() } else { format!(": {}", why.join("; ")) }
            );
        }
        std::thread::sleep(Duration::from_secs(next));
    }
}

fn opt(v: Option<f64>) -> String {
    v.map_or_else(|| "n/a".into(), ms)
}

/// Wall clock as HH:MM:SSZ. UTC is stated rather than guessed, since std has no local time zone.
fn clock_utc(now_ms: u64) -> String {
    let s = now_ms / 1000 % 86_400;
    format!("{:02}:{:02}:{:02}Z", s / 3600, s / 60 % 60, s % 60)
}

fn status_json(s: &Stats, v: &Verdict) -> String {
    let num = |v: Option<f64>| v.map_or_else(|| "null".into(), |x| format!("{x:.1}"));
    let reasons: Vec<String> = v.reasons.iter().map(|r| log::quote(&r.text)).collect();
    format!(
        "{{\"level\":{},\"loss_pct\":{:.1},\"sent\":{},\"lost\":{},\"rtt_ms\":{},\"jitter_ms\":{},\"connect_ms\":{},\"connect_failed\":{},\"reasons\":[{}]}}",
        log::quote(v.level.label()),
        s.loss_pct,
        s.sent,
        s.lost,
        num(s.rtt_ms),
        num(s.jitter_ms),
        num(s.connect_ms),
        s.connect_failed,
        reasons.join(","),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_clock() {
        assert_eq!(clock_utc(0), "00:00:00Z");
        assert_eq!(clock_utc(((7 * 3600 + 5 * 60 + 9) * 1000) + 86_400_000), "07:05:09Z");
    }
}
