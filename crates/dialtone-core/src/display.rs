use crate::verdict::Level;

/// Consecutive readings needed before Poor is shown or cleared, so one bad round never flaps it.
pub const CONFIRM: u8 = 2;

/// What the menu bar shows, smoothed from raw verdicts. Only entering and leaving Poor is held.
#[derive(Debug, Clone)]
pub struct Display {
    shown: Level,
    streak: u8,
}

impl Default for Display {
    fn default() -> Self {
        Display { shown: Level::Unknown, streak: 0 }
    }
}

impl Display {
    pub fn shown(&self) -> Level {
        self.shown
    }

    /// Feed one raw level. Returns the new shown level when it changes.
    pub fn update(&mut self, raw: Level) -> Option<Level> {
        let crosses_red = (raw == Level::Red) != (self.shown == Level::Red);
        let held = crosses_red && raw != Level::Offline;
        if !held {
            self.streak = 0;
            return self.show(raw);
        }
        self.streak += 1;
        if self.streak < CONFIRM {
            return None;
        }
        self.streak = 0;
        self.show(raw)
    }

    fn show(&mut self, level: Level) -> Option<Level> {
        (level != self.shown).then(|| {
            self.shown = level;
            level
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Level::*;

    fn feed(d: &mut Display, levels: &[Level]) -> Vec<Option<Level>> {
        levels.iter().map(|&l| d.update(l)).collect()
    }

    #[test]
    fn single_red_round_is_ignored() {
        let mut d = Display::default();
        assert_eq!(feed(&mut d, &[Green, Red, Green]), [Some(Green), None, None]);
        assert_eq!(d.shown(), Green);
    }

    #[test]
    fn two_red_rounds_show_poor_and_two_clean_rounds_clear_it() {
        let mut d = Display::default();
        let got = feed(&mut d, &[Green, Red, Red, Amber, Red, Green, Amber]);
        assert_eq!(got, [Some(Green), None, Some(Red), None, None, None, Some(Amber)]);
    }

    #[test]
    fn amber_and_green_move_immediately() {
        let mut d = Display::default();
        assert_eq!(feed(&mut d, &[Green, Amber, Green]), [Some(Green), Some(Amber), Some(Green)]);
    }

    #[test]
    fn going_offline_is_never_held() {
        let mut d = Display::default();
        feed(&mut d, &[Red, Red]);
        assert_eq!(d.update(Offline), Some(Offline));
    }
}
