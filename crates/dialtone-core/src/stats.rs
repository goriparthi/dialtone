use crate::round::Round;

/// Rounds the verdict looks back over; five queries a round makes loss readable in 5% steps.
pub const WINDOW_ROUNDS: usize = 4;
/// Rounds older than this never count, so a reading taken before sleep cannot colour the present.
pub const WINDOW_MAX_AGE_MS: u64 = 15 * 60 * 1000;

#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub rounds: usize,
    pub sent: usize,
    pub lost: usize,
    pub loss_pct: f64,
    pub rtt_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
    pub connect_ms: Option<f64>,
    pub connect_failed: bool,
    pub dark: bool,
}

/// The newest rounds that are recent enough to describe now, oldest first.
pub fn window(rounds: &[Round], now_ms: u64) -> &[Round] {
    let recent =
        rounds.iter().rposition(|r| now_ms.saturating_sub(r.at_ms) > WINDOW_MAX_AGE_MS).map_or(0, |i| i + 1);
    let start = recent.max(rounds.len().saturating_sub(WINDOW_ROUNDS));
    &rounds[start..]
}

/// Loss across the window; median latency and connect; jitter as the mean step between replies.
pub fn summarize(window: &[Round]) -> Stats {
    let sent: usize = window.iter().map(|r| r.dns_ms.len()).sum();
    let replies: Vec<f64> = window.iter().flat_map(|r| r.dns_ms.iter().flatten().copied()).collect();
    let lost = sent - replies.len();
    let steps: Vec<f64> = window
        .iter()
        .flat_map(|r| {
            let got: Vec<f64> = r.dns_ms.iter().flatten().copied().collect();
            got.windows(2).map(|w| (w[1] - w[0]).abs()).collect::<Vec<_>>()
        })
        .collect();
    let connects: Vec<f64> = window.iter().filter_map(|r| r.connect_ms).collect();
    let latest = window.last();
    Stats {
        rounds: window.len(),
        sent,
        lost,
        loss_pct: if sent == 0 { 0.0 } else { lost as f64 * 100.0 / sent as f64 },
        rtt_ms: median(&replies),
        jitter_ms: mean(&steps),
        connect_ms: median(&connects),
        connect_failed: latest.is_some_and(|r| r.connect_ms.is_none()),
        dark: latest.is_some_and(Round::is_dark),
    }
}

fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut v = values.to_vec();
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    Some(if v.len().is_multiple_of(2) { (v[mid - 1] + v[mid]) / 2.0 } else { v[mid] })
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(at_ms: u64, dns: &[Option<f64>], connect: Option<f64>) -> Round {
        Round { at_ms, dns_ms: dns.to_vec(), connect_ms: connect }
    }

    #[test]
    fn loss_median_and_jitter_across_rounds() {
        let w = [
            round(0, &[Some(100.0), Some(120.0), None, Some(110.0), Some(100.0)], Some(300.0)),
            round(60_000, &[Some(200.0), None, Some(200.0), Some(200.0), Some(200.0)], Some(500.0)),
        ];
        let s = summarize(&w);
        assert_eq!((s.sent, s.lost), (10, 2));
        assert_eq!(s.loss_pct, 20.0);
        assert_eq!(s.rtt_ms, Some(160.0));
        // Steps: 20, 10, 10 in the first round; 0, 0, 0 in the second.
        assert_eq!(s.jitter_ms, Some(40.0 / 6.0));
        assert_eq!(s.connect_ms, Some(400.0));
        assert!(!s.connect_failed && !s.dark);
    }

    #[test]
    fn empty_window_has_no_figures() {
        let s = summarize(&[]);
        assert_eq!((s.sent, s.loss_pct, s.rtt_ms, s.connect_failed), (0, 0.0, None, false));
    }

    #[test]
    fn window_keeps_the_newest_rounds_only() {
        let rounds: Vec<Round> = (0..6).map(|i| round(i * 60_000, &[Some(1.0)], Some(1.0))).collect();
        let w = window(&rounds, 5 * 60_000);
        assert_eq!(w.len(), WINDOW_ROUNDS);
        assert_eq!(w[0].at_ms, 2 * 60_000);
    }

    #[test]
    fn window_drops_rounds_from_before_a_long_gap() {
        let rounds = [round(0, &[None], None), round(20 * 60_000, &[Some(1.0)], Some(1.0))];
        let w = window(&rounds, 20 * 60_000);
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].at_ms, 20 * 60_000);
    }

    #[test]
    fn dark_and_failed_connect_come_from_the_latest_round() {
        let w = [round(0, &[None], Some(10.0)), round(1, &[None, None], None)];
        let s = summarize(&w);
        assert!(s.dark && s.connect_failed);
    }
}
