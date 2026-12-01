use crate::verdict::Level;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    Ac,
    Battery,
    /// Low Power Mode on macOS, Energy Saver on Windows, power-saver profile on Linux.
    Saver,
    Unknown,
}

pub const NORMAL_S: u64 = 60;
pub const BATTERY_S: u64 = 300;
pub const POOR_S: u64 = 15;
pub const POOR_ON_BATTERY_S: u64 = 30;
/// How long the fast cadence lasts after Poor is first shown; then normal pacing resumes.
pub const POOR_BURST_S: u64 = 300;
pub const OFFLINE_S: u64 = 30;

/// Seconds until the next round. Fast only while Poor is fresh, so recovery shows quickly
/// without a long outage turning into a steady drain.
pub fn next_interval_s(power: Power, shown: Level, poor_for_s: u64) -> u64 {
    let saving = matches!(power, Power::Battery | Power::Saver);
    match shown {
        Level::Red if poor_for_s < POOR_BURST_S => {
            if saving {
                POOR_ON_BATTERY_S
            } else {
                POOR_S
            }
        }
        Level::Offline => OFFLINE_S,
        _ if saving => BATTERY_S,
        _ => NORMAL_S,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pacing_by_power() {
        assert_eq!(next_interval_s(Power::Ac, Level::Green, 0), NORMAL_S);
        assert_eq!(next_interval_s(Power::Unknown, Level::Amber, 0), NORMAL_S);
        assert_eq!(next_interval_s(Power::Battery, Level::Green, 0), BATTERY_S);
        assert_eq!(next_interval_s(Power::Saver, Level::Green, 0), BATTERY_S);
    }

    #[test]
    fn poor_speeds_up_only_for_the_burst() {
        assert_eq!(next_interval_s(Power::Ac, Level::Red, 0), POOR_S);
        assert_eq!(next_interval_s(Power::Battery, Level::Red, 60), POOR_ON_BATTERY_S);
        assert_eq!(next_interval_s(Power::Ac, Level::Red, POOR_BURST_S), NORMAL_S);
        assert_eq!(next_interval_s(Power::Battery, Level::Red, POOR_BURST_S), BATTERY_S);
    }

    #[test]
    fn offline_retries_on_a_short_fixed_beat() {
        assert_eq!(next_interval_s(Power::Battery, Level::Offline, 0), OFFLINE_S);
    }
}
