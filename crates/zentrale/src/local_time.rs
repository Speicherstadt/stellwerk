//! Die Zeitzone des Servers, wie das Hub-Syncthing sie sieht: Es läuft als Kind der Zentrale
//! mit derselben Umgebung, und Go liest die Zone wie jiff aus `TZ`, sonst `/etc/localtime`.
//! Gebraucht für die Zeit in den Namen von Konfliktkopien und Versionen (#92).

use std::sync::OnceLock;

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// Der Versatz der Ortszeit des Servers zu UTC in Sekunden zum Zeitpunkt `seconds`
/// (`stellwerk_engine::files::Offset`).
pub fn offset(seconds: i64) -> i64 {
    static ZONE: OnceLock<TimeZone> = OnceLock::new();
    offset_in(ZONE.get_or_init(TimeZone::system), seconds)
}

/// Der Versatz der Zone `zone` zu UTC in Sekunden; außerhalb des Bereichs von jiff 0.
pub fn offset_in(zone: &TimeZone, seconds: i64) -> i64 {
    Timestamp::from_second(seconds).map_or(0, |at| i64::from(zone.to_offset(at).seconds()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unter Windows gibt es ohne gebündelte Zonendaten kein Europe/Berlin.
    #[cfg(unix)]
    #[test]
    fn the_offset_follows_daylight_saving_time() {
        let berlin = TimeZone::get("Europe/Berlin").unwrap();
        // 2026-12-21 09:30 UTC (MEZ) und 2026-07-01 08:30 UTC (MESZ).
        assert_eq!(offset_in(&berlin, 1_797_845_400), 3_600);
        assert_eq!(offset_in(&berlin, 1_782_894_600), 7_200);
        assert_eq!(offset_in(&TimeZone::UTC, 1_797_845_400), 0);
        assert_eq!(offset_in(&berlin, i64::MAX), 0);
    }
}
