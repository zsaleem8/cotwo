use skymath::{Equatorial, gmst, moon_illumination, moon_position, sun_position};
use time::{OffsetDateTime, UtcOffset};

/// Direction from Earth's center, in radians east of Greenwich and north of the equator.
#[derive(Debug, Clone, Copy)]
pub struct Direction {
    pub longitude: f64,
    pub latitude: f64,
}

/// Earth-fixed directions and the illuminated fraction of the Moon at one instant.
#[derive(Debug)]
pub struct Sky {
    pub sun: Direction,
    pub moon: Direction,
    pub illumination: f64,
}

impl Sky {
    pub fn at(now: OffsetDateTime) -> Self {
        // Greenwich's meridian rotates through the celestial coordinate system.
        // Subtract its right ascension to keep the light tied to the geography.
        let greenwich = gmst(now);
        let direction = |position: Equatorial| Direction {
            longitude: (position.ra() - greenwich).normalized_pm_180().radians(),
            latitude: position.dec().radians(),
        };
        Self {
            sun: direction(sun_position(now)),
            moon: direction(moon_position(now)),
            illumination: moon_illumination(now),
        }
    }
}

pub fn local_clock(now: OffsetDateTime) -> String {
    clock_text(now, UtcOffset::local_offset_at(now).ok())
}

fn clock_text(now: OffsetDateTime, offset: Option<UtcOffset>) -> String {
    let (local, label) = match offset.and_then(|zone| now.checked_to_offset(zone)) {
        Some(local) => (local, ""),
        None => (now.to_offset(UtcOffset::UTC), " UTC"),
    };
    let (hour, minute, second) = local.to_hms();
    format!("{hour:02}:{minute:02}:{second:02}{label}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::{Date, Month::*};

    fn utc(month: time::Month, day: u8, hour: u8, minute: u8) -> OffsetDateTime {
        Date::from_calendar_date(2024, month, day)
            .unwrap()
            .with_hms(hour, minute, 0)
            .unwrap()
            .assume_utc()
    }

    #[test]
    fn solar_declination_tracks_the_seasons() {
        // US Naval Observatory 2024 UT table, https://aa.usno.navy.mil/data/Earth_Seasons
        for (instant, latitude) in [
            (utc(March, 20, 3, 6), 0.0),
            (utc(June, 20, 20, 51), 23.44),
            (utc(September, 22, 12, 44), 0.0),
            (utc(December, 21, 9, 20), -23.44),
        ] {
            let sun = Sky::at(instant).sun;
            assert!((sun.latitude.to_degrees() - latitude).abs() < 0.1);
        }
    }

    #[test]
    fn daylight_moves_west_across_greenwich() {
        // Near the March equinox, solar noon is within ten minutes of mean noon.
        for (hour, longitude) in [(6, 90.0), (12, 0.0), (18, -90.0)] {
            let sun = Sky::at(utc(March, 20, hour, 0)).sun;
            assert!((sun.longitude.to_degrees() - longitude).abs() < 2.5);
        }
    }

    #[test]
    fn lunar_phases_and_solar_eclipse() {
        // NASA's 2024 UT table, https://eclipse.gsfc.nasa.gov/phase/phase2001gmt.html
        let eclipse = Sky::at(utc(April, 8, 18, 21));
        assert!(eclipse.illumination < 0.001);
        assert!(
            (eclipse.moon.longitude - eclipse.sun.longitude)
                .to_degrees()
                .abs()
                < 1.0
        );
        assert!(
            (eclipse.moon.latitude - eclipse.sun.latitude)
                .to_degrees()
                .abs()
                < 1.0
        );
        let quarter = Sky::at(utc(April, 15, 19, 13));
        assert!((quarter.illumination - 0.5).abs() < 0.01);
        assert!(Sky::at(utc(April, 23, 23, 49)).illumination > 0.995);
    }

    #[test]
    fn clock_wraps_midnight_and_labels_unknown_offsets() {
        let instant = utc(January, 1, 23, 55);
        let offset = UtcOffset::from_hms(5, 30, 0).unwrap();
        assert_eq!(clock_text(instant, Some(offset)), "05:25:00");
        assert_eq!(clock_text(instant.to_offset(offset), None), "23:55:00 UTC");
    }
}
