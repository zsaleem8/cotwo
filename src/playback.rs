use std::time::Duration;

const NORMAL: u32 = 4;

/// Accumulate time at the rate in effect during each interval. Changing
/// speed never rescales earlier motion, and resuming never catches up.
pub struct Playback {
    last: Duration,
    earth_ticks: Duration,
    sky_ticks: Duration,
    rate: u32,
    pub paused: bool,
    pub show_info: bool,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            last: Duration::ZERO,
            earth_ticks: Duration::ZERO,
            sky_ticks: Duration::ZERO,
            rate: NORMAL,
            paused: false,
            show_info: true,
        }
    }
}

impl Playback {
    pub fn advance_to(&mut self, elapsed: Duration) {
        // Divide only when sampling so quarter-speed steps retain fractional ticks.
        let ticks = (elapsed - self.last) * self.rate;
        self.last = elapsed;
        self.sky_ticks += ticks;
        if !self.paused {
            self.earth_ticks += ticks;
        }
    }

    pub fn earth_time(&self) -> Duration {
        self.earth_ticks / NORMAL
    }

    pub fn sky_time(&self) -> Duration {
        self.sky_ticks / NORMAL
    }

    pub fn speed(&self) -> f64 {
        f64::from(self.rate) / f64::from(NORMAL)
    }

    pub fn faster(&mut self) {
        self.rate = (self.rate + 1).min(4 * NORMAL);
    }

    pub fn slower(&mut self) {
        self.rate = (self.rate - 1).max(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_changes_only_affect_future_motion() {
        let mut p = Playback::default();
        p.advance_to(Duration::from_secs(30));
        p.faster();
        assert_eq!(p.earth_time().as_secs_f64(), 30.0);
        p.advance_to(Duration::from_secs(34));
        assert_eq!(p.earth_time().as_secs_f64(), 35.0);
        p.slower();
        p.slower();
        p.advance_to(Duration::from_secs(38));
        assert_eq!(p.earth_time().as_secs_f64(), 38.0);
        assert_eq!(p.sky_time(), p.earth_time());
    }

    #[test]
    fn paused_sky_responds_to_speed_and_earth_resumes_in_place() {
        let mut p = Playback::default();
        p.advance_to(Duration::from_secs(10));
        p.paused = true;
        p.advance_to(Duration::from_secs(15));
        p.faster();
        p.advance_to(Duration::from_secs(19));
        assert_eq!(p.earth_time(), Duration::from_secs(10));
        assert_eq!(p.sky_time(), Duration::from_secs(20));
        p.paused = false;
        p.advance_to(Duration::from_secs(23));
        assert_eq!(p.earth_time(), Duration::from_secs(15));
        assert_eq!(p.sky_time(), Duration::from_secs(25));
    }

    #[test]
    fn speed_is_bounded_and_never_replaces_pause() {
        let mut p = Playback::default();
        for _ in 0..100 {
            p.slower();
        }
        assert_eq!(p.speed(), 0.25);
        for _ in 0..100 {
            p.faster();
        }
        assert_eq!(p.speed(), 4.0);
        assert!(!p.paused);
    }
}
