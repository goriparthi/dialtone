//! Power source per OS. Parsers are pure and tested on every OS; readers run only on their own.
//! Windows reads arrive with the tray app (GetSystemPowerStatus); until then it reports Unknown.

use dialtone_core::Power;

pub fn power() -> Power {
    #[cfg(target_os = "macos")]
    {
        let run = |args: &[&str]| {
            std::process::Command::new("/usr/bin/pmset")
                .args(args)
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        };
        let (Some(batt), Some(settings)) = (run(&["-g", "batt"]), run(&["-g"])) else {
            return Power::Unknown;
        };
        mac_power(&batt, &settings)
    }
    #[cfg(target_os = "linux")]
    {
        linux_power(std::path::Path::new("/sys/class/power_supply"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        Power::Unknown
    }
}

/// `pmset -g batt` names the source; `pmset -g` lists `lowpowermode 1` when Low Power Mode is on.
pub fn mac_power(batt: &str, settings: &str) -> Power {
    let saver = settings.lines().any(|l| {
        let mut w = l.split_whitespace();
        w.next() == Some("lowpowermode") && w.next() == Some("1")
    });
    if saver {
        Power::Saver
    } else if batt.contains("'AC Power'") {
        Power::Ac
    } else if batt.contains("'Battery Power'") {
        Power::Battery
    } else {
        Power::Unknown
    }
}

/// Any mains supply reporting online means AC; batteries present without one means battery.
pub fn linux_power(root: &std::path::Path) -> Power {
    let Ok(entries) = std::fs::read_dir(root) else { return Power::Unknown };
    let read = |p: std::path::PathBuf| std::fs::read_to_string(p).unwrap_or_default().trim().to_string();
    let (mut mains_online, mut battery) = (false, false);
    for e in entries.flatten() {
        match read(e.path().join("type")).as_str() {
            "Mains" | "USB" => mains_online |= read(e.path().join("online")) == "1",
            "Battery" => battery = true,
            _ => {}
        }
    }
    match (mains_online, battery) {
        (true, _) => Power::Ac,
        (false, true) => Power::Battery,
        // Desktops with no supply entries at all are mains powered.
        (false, false) => Power::Ac,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BATT_AC: &str = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1)\t100%; charged; 0:00 remaining present: true\n";
    const BATT_DC: &str = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t100%; discharging; 6:12 remaining present: true\n";
    const SETTINGS_LPM: &str =
        "System-wide power settings:\nCurrently in use:\n lowpowermode         1\n sleep                1\n";
    const SETTINGS: &str = "Currently in use:\n lowpowermode         0\n";

    #[test]
    fn mac_sources() {
        assert_eq!(mac_power(BATT_AC, SETTINGS), Power::Ac);
        assert_eq!(mac_power(BATT_DC, SETTINGS), Power::Battery);
        assert_eq!(mac_power(BATT_AC, SETTINGS_LPM), Power::Saver);
        assert_eq!(mac_power("", ""), Power::Unknown);
    }

    #[test]
    fn linux_supplies() {
        let dir = std::env::temp_dir().join(format!("dialtone-ps-{}", std::process::id()));
        let supply = |name: &str, kind: &str, online: &str| {
            let d = dir.join(name);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("type"), kind).unwrap();
            std::fs::write(d.join("online"), online).unwrap();
        };
        supply("BAT0", "Battery\n", "");
        supply("AC", "Mains\n", "0\n");
        assert_eq!(linux_power(&dir), Power::Battery);
        supply("AC", "Mains\n", "1\n");
        assert_eq!(linux_power(&dir), Power::Ac);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(linux_power(&dir), Power::Unknown);
    }
}
