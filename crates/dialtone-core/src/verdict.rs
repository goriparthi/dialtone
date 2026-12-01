use crate::stats::Stats;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// No reading yet.
    Unknown,
    /// Nothing answered: no network, or a captive portal holding everything.
    Offline,
    Green,
    Amber,
    Red,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Level::Unknown => "Measuring",
            Level::Offline => "Offline",
            Level::Green => "Clear",
            Level::Amber => "Strained",
            Level::Red => "Poor",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Level::Unknown | Level::Offline | Level::Green => 0,
            Level::Amber => 1,
            Level::Red => 2,
        }
    }
}

/// Limits in percent and milliseconds. Connect is one TCP handshake, so roughly one round trip.
#[derive(Debug, Clone, PartialEq)]
pub struct Thresholds {
    pub red_loss_pct: f64,
    pub red_rtt_ms: f64,
    pub red_connect_ms: f64,
    pub amber_loss_pct: f64,
    pub amber_rtt_ms: f64,
    pub amber_connect_ms: f64,
    pub amber_jitter_ms: f64,
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds {
            red_loss_pct: 5.0,
            red_rtt_ms: 1000.0,
            red_connect_ms: 1500.0,
            amber_loss_pct: 2.0,
            amber_rtt_ms: 400.0,
            amber_connect_ms: 600.0,
            amber_jitter_ms: 100.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reason {
    pub level: Level,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    pub level: Level,
    /// Worst first. Empty when the level is Green.
    pub reasons: Vec<Reason>,
}

/// The worst limit crossed sets the level; every crossed limit is listed so the user sees why.
pub fn evaluate(s: &Stats, t: &Thresholds) -> Verdict {
    if s.rounds == 0 {
        return Verdict { level: Level::Unknown, reasons: vec![] };
    }
    if s.dark {
        let text = "Nothing is answering; check the connection or sign in to the network".into();
        return Verdict { level: Level::Offline, reasons: vec![Reason { level: Level::Offline, text }] };
    }
    let mut reasons = Vec::new();
    let mut flag = |level, text: String| reasons.push(Reason { level, text });

    if s.loss_pct > t.red_loss_pct {
        flag(Level::Red, format!("{:.0}% of probes lost", s.loss_pct));
    } else if s.loss_pct > t.amber_loss_pct {
        flag(Level::Amber, format!("{:.0}% of probes lost", s.loss_pct));
    }
    if s.connect_failed {
        flag(Level::Red, "Could not open a connection".into());
    } else if let Some(c) = s.connect_ms {
        if c > t.red_connect_ms {
            flag(Level::Red, format!("Connections take {}", ms(c)));
        } else if c > t.amber_connect_ms {
            flag(Level::Amber, format!("Connections take {}", ms(c)));
        }
    }
    if let Some(r) = s.rtt_ms {
        if r > t.red_rtt_ms {
            flag(Level::Red, format!("Round trips take {}", ms(r)));
        } else if r > t.amber_rtt_ms {
            flag(Level::Amber, format!("Round trips take {}", ms(r)));
        }
    }
    if let Some(j) = s.jitter_ms
        && j > t.amber_jitter_ms
    {
        flag(Level::Amber, format!("Latency swings by {}", ms(j)));
    }

    reasons.sort_by_key(|r| std::cmp::Reverse(r.level.rank()));
    let level = reasons.first().map_or(Level::Green, |r| r.level);
    Verdict { level, reasons }
}

/// Milliseconds under a second, seconds with one decimal above.
pub fn ms(v: f64) -> String {
    if v < 1000.0 { format!("{v:.0} ms") } else { format!("{:.1} s", v / 1000.0) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(loss_pct: f64, rtt: f64, jitter: f64, connect: Option<f64>) -> Stats {
        Stats {
            rounds: 1,
            sent: 20,
            lost: 0,
            loss_pct,
            rtt_ms: Some(rtt),
            jitter_ms: Some(jitter),
            connect_ms: connect,
            connect_failed: connect.is_none(),
            dark: false,
        }
    }

    #[test]
    fn healthy_link_is_green_with_no_reasons() {
        let v = evaluate(&stats(0.0, 30.0, 5.0, Some(40.0)), &Thresholds::default());
        assert_eq!(v, Verdict { level: Level::Green, reasons: vec![] });
    }

    #[test]
    fn inflight_starlink_reading_from_2026_12_01_is_red() {
        // Measured over the DEN tunnel: 10% loss, 281 ms average, 131 ms spread.
        let v = evaluate(&stats(10.0, 281.0, 131.0, Some(320.0)), &Thresholds::default());
        assert_eq!(v.level, Level::Red);
        assert_eq!(v.reasons[0].text, "10% of probes lost");
        assert_eq!(v.reasons[1].text, "Latency swings by 131 ms");
    }

    #[test]
    fn slow_connect_alone_is_amber_then_red() {
        let t = Thresholds::default();
        assert_eq!(evaluate(&stats(0.0, 50.0, 5.0, Some(800.0)), &t).level, Level::Amber);
        let v = evaluate(&stats(0.0, 50.0, 5.0, Some(2400.0)), &t);
        assert_eq!(v.level, Level::Red);
        assert_eq!(v.reasons[0].text, "Connections take 2.4 s");
    }

    #[test]
    fn failed_connect_is_red() {
        let v = evaluate(&stats(0.0, 50.0, 5.0, None), &Thresholds::default());
        assert_eq!(v.level, Level::Red);
        assert_eq!(v.reasons[0].text, "Could not open a connection");
    }

    #[test]
    fn limits_are_exclusive() {
        let v = evaluate(&stats(2.0, 400.0, 100.0, Some(600.0)), &Thresholds::default());
        assert_eq!(v.level, Level::Green);
    }

    #[test]
    fn dark_round_is_offline_and_no_rounds_is_unknown() {
        let mut s = stats(100.0, 0.0, 0.0, None);
        s.dark = true;
        assert_eq!(evaluate(&s, &Thresholds::default()).level, Level::Offline);
        s.rounds = 0;
        assert_eq!(evaluate(&s, &Thresholds::default()).level, Level::Unknown);
    }
}
