use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Focus,
    Break,
}

impl Phase {
    pub fn duration(self) -> Duration {
        Duration::from_secs(match self {
            Self::Focus => 25 * 60,
            Self::Break => 5 * 60,
        })
    }

    fn next(self) -> Self {
        match self {
            Self::Focus => Self::Break,
            Self::Break => Self::Focus,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Ready,
    Running {
        deadline: Instant,
    },
    Paused {
        remaining: Duration,
    },
}

#[derive(Default)]
pub struct Timer {
    phase: Phase,
    state: State,
}

impl Timer {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        match self.state {
            State::Ready => self.phase.duration(),
            State::Running { deadline } => deadline.saturating_duration_since(now),
            State::Paused { remaining } => remaining,
        }
    }

    pub fn update(&mut self, now: Instant) {
        if let State::Running { deadline } = self.state
            && now >= deadline
        {
            self.phase = self.phase.next();
            self.reset();
        }
    }

    pub fn toggle(&mut self, now: Instant) {
        let remaining = self.remaining(now);

        match self.state {
            State::Running { .. } if remaining.is_zero() => self.update(now),
            State::Running { .. } => self.state = State::Paused { remaining },
            State::Ready | State::Paused { .. } => {
                self.state = State::Running {
                    deadline: now + remaining,
                };
            }
        }
    }

    pub fn reset(&mut self) {
        self.state = State::Ready;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_phase_waits_for_start_even_after_a_delayed_update() {
        let mut timer = Timer::default();
        let start = Instant::now();
        let focus_end = start + Duration::from_secs(25 * 60);

        timer.toggle(start);
        timer.update(focus_end - Duration::from_millis(1));
        assert_eq!(timer.phase(), Phase::Focus);
        assert_eq!(timer.remaining(focus_end), Duration::ZERO);

        timer.update(focus_end);
        let break_start = focus_end + Duration::from_secs(600);
        timer.update(break_start);
        assert_eq!(timer.phase(), Phase::Break);
        assert_eq!(timer.state(), State::Ready);
        assert_eq!(timer.remaining(break_start), Duration::from_secs(5 * 60));

        timer.toggle(break_start);
        timer.update(break_start + Duration::from_secs(6 * 60));
        assert_eq!(timer.phase(), Phase::Focus);
        assert_eq!(timer.state(), State::Ready);
    }

    #[test]
    fn pause_and_resume_preserve_partial_seconds_and_reset_restores_the_duration() {
        let mut timer = Timer::default();
        let start = Instant::now();
        let pause_at = start + Duration::from_millis(1_250);
        let resume_at = start + Duration::from_secs(80);
        let remaining = Duration::from_millis(1_498_750);

        timer.toggle(start);
        timer.toggle(pause_at);
        assert_eq!(timer.state(), State::Paused { remaining });
        assert_eq!(timer.remaining(resume_at), remaining);

        timer.toggle(resume_at);
        assert_eq!(
            timer.remaining(resume_at + Duration::from_secs(1)),
            remaining - Duration::from_secs(1)
        );

        timer.reset();
        assert_eq!(timer.state(), State::Ready);
        assert_eq!(timer.remaining(resume_at), Phase::Focus.duration());
    }
}
