#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use football_core::{MatchState, PlayerInput};

struct StateCell(UnsafeCell<MatchState>);

// SAFETY: WebAssembly execution is single-threaded.
unsafe impl Sync for StateCell {}

static STATE: StateCell = StateCell(UnsafeCell::new(MatchState::new()));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_state<R>(f: impl FnOnce(&mut MatchState) -> R) -> R {
    // SAFETY: Single-threaded WASM / synchronized unit test access.
    let state = unsafe { &mut *STATE.0.get() };
    f(state)
}

#[unsafe(no_mangle)]
pub extern "C" fn fb_init() {
    with_state(|s| *s = MatchState::new());
}

#[unsafe(no_mangle)]
pub extern "C" fn fb_step(
    p1_ax: f32,
    p1_ay: f32,
    p1_btns: u32,
    p2_ax: f32,
    p2_ay: f32,
    p2_btns: u32,
) {
    with_state(|s| {
        s.step(
            PlayerInput::from_bits(p1_ax, p1_ay, p1_btns),
            PlayerInput::from_bits(p2_ax, p2_ay, p2_btns),
        );
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn fb_ball_x() -> f32 {
    with_state(|s| s.ball.x)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_ball_y() -> f32 {
    with_state(|s| s.ball.y)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p1_x() -> f32 {
    with_state(|s| s.p1.x)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p1_y() -> f32 {
    with_state(|s| s.p1.y)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p1_fx() -> f32 {
    with_state(|s| s.p1.fx)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p1_fy() -> f32 {
    with_state(|s| s.p1.fy)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p1_stamina() -> f32 {
    with_state(|s| s.p1.stamina)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p2_x() -> f32 {
    with_state(|s| s.p2.x)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p2_y() -> f32 {
    with_state(|s| s.p2.y)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p2_fx() -> f32 {
    with_state(|s| s.p2.fx)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p2_fy() -> f32 {
    with_state(|s| s.p2.fy)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_p2_stamina() -> f32 {
    with_state(|s| s.p2.stamina)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_score_p1() -> u32 {
    with_state(|s| u32::from(s.score_p1))
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_score_p2() -> u32 {
    with_state(|s| u32::from(s.score_p2))
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_time_secs() -> u32 {
    with_state(|s| s.ticks_left.div_ceil(60))
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_phase() -> u32 {
    with_state(|s| s.phase as u32)
}
#[unsafe(no_mangle)]
pub extern "C" fn fb_winner() -> i32 {
    with_state(|s| i32::from(s.winner))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn wasm_ffi_boots_and_steps_simultaneous_players() {
        let _g = TEST_LOCK.lock().unwrap();
        fb_init();
        let x1_0 = fb_p1_x();
        let x2_0 = fb_p2_x();
        fb_step(1.0, 0.0, 0, -1.0, 0.0, 0);
        assert!(fb_p1_x() > x1_0);
        assert!(fb_p2_x() < x2_0);
        assert_eq!(fb_phase(), 0);
        assert_eq!(fb_winner(), -1);
    }

    #[test]
    fn wasm_ffi_tracks_scores_and_time() {
        let _g = TEST_LOCK.lock().unwrap();
        fb_init();
        assert_eq!(fb_score_p1(), 0);
        assert_eq!(fb_score_p2(), 0);
        assert_eq!(fb_time_secs(), 90);
        fb_step(0.0, 0.0, 0, 0.0, 0.0, 0);
        assert_eq!(fb_time_secs(), 90);
    }
}
