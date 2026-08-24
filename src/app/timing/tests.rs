use std::time::{Duration, Instant};

use super::TimingController;

#[test]
fn simulation_and_render_deadlines_become_due_independently() {
    let now = Instant::now();
    let mut timing = TimingController::new(now);

    assert_eq!(timing.take_simulation_steps(now, 4), 1);
    assert!(timing.take_render_due(now, 60));

    let render_interval = Duration::from_secs_f64(1.0 / 60.0);
    assert!(!timing.take_render_due(now + render_interval - Duration::from_nanos(1), 60));
    assert!(timing.take_render_due(now + render_interval, 60));

    let first_simulation_deadline = now + Duration::from_millis(40);
    assert_eq!(
        timing.take_simulation_steps(first_simulation_deadline, 4),
        1
    );
}

#[test]
fn simulation_catch_up_is_bounded_and_resynchronized() {
    let now = Instant::now();
    let overdue = now + Duration::from_secs(10);
    let mut timing = TimingController::new(now);

    assert_eq!(timing.take_simulation_steps(overdue, 1), 100);
    assert_eq!(timing.take_simulation_steps(overdue, 1), 0);
}

#[test]
fn overdue_render_frames_are_dropped() {
    let now = Instant::now();
    let overdue = now + Duration::from_secs(1);
    let mut timing = TimingController::new(now);

    assert!(timing.take_render_due(overdue, 60));
    assert!(!timing.take_render_due(overdue, 60));
}
