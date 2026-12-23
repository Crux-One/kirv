use std::time::{Duration, Instant};

const STOP_POLL_INTERVAL: Duration = Duration::from_millis(10);

pub(super) fn with_stop_check(
    duration: Duration,
    should_stop: impl FnMut() -> bool,
    sleep: impl FnMut(Duration),
) {
    let start = Instant::now();
    wait_with_clock(duration, should_stop, || start.elapsed(), sleep);
}

fn wait_with_clock(
    duration: Duration,
    mut should_stop: impl FnMut() -> bool,
    elapsed: impl Fn() -> Duration,
    mut sleep: impl FnMut(Duration),
) {
    let mut remaining = duration;
    while !remaining.is_zero() && !should_stop() {
        sleep(remaining.min(STOP_POLL_INTERVAL));
        remaining = duration.saturating_sub(elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn with_stop_check_finishes_when_stop_is_not_requested() {
        let slept = Cell::new(Duration::ZERO);

        wait_with_clock(
            Duration::from_millis(25),
            || false,
            || slept.get(),
            |slice| {
                slept.set(slept.get() + slice);
            },
        );

        assert_eq!(slept.get(), Duration::from_millis(25));
    }

    #[test]
    fn with_stop_check_does_not_sleep_again_after_the_deadline() {
        let elapsed = Cell::new(Duration::ZERO);
        let first_wake = Duration::from_millis(30);

        wait_with_clock(
            Duration::from_millis(25),
            || false,
            || elapsed.get(),
            |slice| {
                // The first sleep wakes late. Subsequent sleeps take exactly as long as requested.
                elapsed.set((elapsed.get() + slice).max(first_wake));
            },
        );

        assert_eq!(elapsed.get(), first_wake);
    }

    #[test]
    fn with_stop_check_stops_early_when_stop_is_requested() {
        let slept = Cell::new(Duration::ZERO);
        let polls = Cell::new(0usize);

        wait_with_clock(
            Duration::from_millis(50),
            || {
                let next = polls.get() + 1;
                polls.set(next);
                next >= 3
            },
            || slept.get(),
            |slice| slept.set(slept.get() + slice),
        );

        assert_eq!(slept.get(), Duration::from_millis(20));
    }
}
