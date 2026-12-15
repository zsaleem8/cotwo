use crate::playback::Playback;
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};
use time::OffsetDateTime;

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::style::ResetColor;
use crossterm::terminal::{
    self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
    LeaveAlternateScreen,
};

type Output = io::BufWriter<io::StdoutLock<'static>>;

struct Screen {
    out: Output,
    active: bool,
}

impl Screen {
    fn open() -> io::Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(io::Error::other("cotwo requires an interactive terminal"));
        }
        terminal::enable_raw_mode()?;
        // Arm cleanup before the first write, which can fail partway through.
        let mut screen = Self {
            out: io::BufWriter::with_capacity(8192, io::stdout().lock()),
            active: true,
        };
        execute!(
            screen.out,
            EnterAlternateScreen,
            Hide,
            DisableLineWrap,
            Clear(ClearType::All)
        )?;
        Ok(screen)
    }

    fn restore(&mut self) -> io::Result<()> {
        let display = execute!(
            self.out,
            ResetColor,
            EnableLineWrap,
            Show,
            LeaveAlternateScreen
        );
        // Restore keyboard input even if the output stream is broken.
        let input = terminal::disable_raw_mode();
        self.active = display.is_err() || input.is_err();
        display.and(input)
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        if self.active {
            let _ = self.restore();
        }
    }
}

struct View {
    size: (u16, u16),
    playback: Playback,
}

impl View {
    fn should_quit(&mut self, event: Event) -> bool {
        match event {
            Event::Resize(w, h) => self.size = (w, h),
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Char('q' | 'Q') => return true,
                KeyCode::Char('c' | 'C') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    return true;
                }
                KeyCode::Char('i' | 'I') => self.playback.show_info = !self.playback.show_info,
                KeyCode::Char(' ') => self.playback.paused = !self.playback.paused,
                KeyCode::Right => self.playback.faster(),
                KeyCode::Left => self.playback.slower(),
                _ => {}
            },
            _ => {}
        }
        false
    }
}

// Anchor each deadline to the start of the animation. Slow frames skip missed
// deadlines instead of playing a burst of catch-up frames or drifting over time.
fn next_frame(elapsed: Duration) -> Duration {
    const FPS: u64 = 24;
    const SECOND: u64 = 1_000_000_000;
    let tick = u64::from(elapsed.subsec_nanos()) * FPS / SECOND + 1;
    Duration::from_secs(elapsed.as_secs()) + Duration::from_nanos((tick * SECOND).div_ceil(FPS))
}

pub fn run(
    mut render: impl FnMut(usize, usize, &Playback, OffsetDateTime, &mut Output) -> io::Result<()>,
) -> io::Result<()> {
    let mut screen = Screen::open()?;
    let mut view = View {
        size: terminal::size()?,
        playback: Playback::default(),
    };
    let start = Instant::now();
    loop {
        let elapsed = start.elapsed();
        let now = OffsetDateTime::now_utc();
        let paused = view.playback.paused;
        let deadline = if paused {
            // The clock is the only part of a paused scene that can change.
            elapsed + Duration::from_nanos(1_000_000_000 - u64::from(now.nanosecond()))
        } else {
            next_frame(elapsed)
        };
        view.playback.advance_to(elapsed);
        let (w, h) = view.size;
        if w > 0 && h > 0 {
            render(w.into(), h.into(), &view.playback, now, &mut screen.out)?;
            screen.out.flush()?;
        }

        // Poll at least once even on an overrun, so input stays responsive.
        loop {
            let timeout = deadline.saturating_sub(start.elapsed());
            // With no clock, block in read until a key or resize arrives.
            if (paused && !view.playback.show_info) || event::poll(timeout)? {
                let event = event::read()?;
                view.playback.advance_to(start.elapsed());
                if view.should_quit(event) {
                    return screen.restore();
                }
                if paused || view.playback.paused {
                    break;
                }
            }
            if start.elapsed() >= deadline {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyEvent;

    #[test]
    fn deadlines_stay_on_the_24_hz_grid() {
        let mut elapsed = Duration::ZERO;
        for _ in 0..24 {
            elapsed = next_frame(elapsed);
        }
        assert_eq!(elapsed, Duration::from_secs(1));
        assert_eq!(
            next_frame(Duration::from_millis(1490)),
            Duration::from_millis(1500)
        );
    }

    #[test]
    fn controls_are_independent_of_resizing_and_key_releases() {
        let mut view = View {
            size: (80, 24),
            playback: Playback::default(),
        };
        let mut space = KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE);
        assert!(!view.should_quit(Event::Key(space)));
        assert!(view.playback.paused && view.playback.show_info);
        space.kind = KeyEventKind::Release;
        assert!(!view.should_quit(Event::Key(space)));
        assert!(!view.should_quit(Event::Resize(120, 40)));
        assert_eq!(view.size, (120, 40));
        assert!(view.playback.paused && view.playback.show_info);
        let press = |key| Event::Key(KeyEvent::new(key, KeyModifiers::NONE));
        assert!(!view.should_quit(press(KeyCode::Char('i'))));
        assert!(!view.playback.show_info && view.playback.paused);
        assert!(!view.should_quit(press(KeyCode::Right)));
        assert_eq!(view.playback.speed(), 1.25);
        assert!(!view.should_quit(press(KeyCode::Left)));
        assert_eq!(view.playback.speed(), 1.0);
        assert!(view.playback.paused);
    }

    #[test]
    fn raw_mode_handles_ctrl_c_and_q() {
        let mut view = View {
            size: (80, 24),
            playback: Playback::default(),
        };
        let key = |c, mods| Event::Key(KeyEvent::new(KeyCode::Char(c), mods));
        assert!(!view.should_quit(key('c', KeyModifiers::NONE)));
        assert!(view.should_quit(key('c', KeyModifiers::CONTROL)));
        assert!(view.should_quit(key('q', KeyModifiers::NONE)));
    }
}
