//! Zero-dependency `#![no_std]` 60 Hz 2-player simultaneous football physics engine.

#![cfg_attr(not(test), no_std)]

pub const PITCH_W: f32 = 900.0;
pub const PITCH_H: f32 = 540.0;
pub const GOAL_TOP: f32 = 195.0;
pub const GOAL_BOTTOM: f32 = 345.0;
pub const PLAYER_RADIUS: f32 = 18.0;
pub const BALL_RADIUS: f32 = 11.0;
pub const MATCH_TICKS: u32 = 5400; // 90 seconds at 60 Hz
pub const CELEBRATION_TICKS: u16 = 90; // 1.5 seconds goal celebration

const BASE_SPEED: f32 = 4.2;
const SPRINT_MULT: f32 = 1.55;
const TACKLE_IMPULSE: f32 = 10.5;
const KICK_SPEED: f32 = 13.5;
const KICK_REACH: f32 = PLAYER_RADIUS + BALL_RADIUS + 18.0;
const BALL_FRICTION: f32 = 0.985;

/// Simultaneous controller input for one player in a single 60 Hz tick.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PlayerInput {
    pub ax: f32,
    pub ay: f32,
    pub kick: bool,
    pub sprint: bool,
    pub tackle: bool,
}

impl PlayerInput {
    /// Decodes controller axes (`-1.0..=1.0`) and button bitmask (`bit 0 = kick, bit 1 = sprint, bit 2 = tackle`).
    #[must_use]
    pub const fn from_bits(ax: f32, ay: f32, btns: u32) -> Self {
        Self {
            ax,
            ay,
            kick: (btns & 1) != 0,
            sprint: (btns & 2) != 0,
            tackle: (btns & 4) != 0,
        }
    }
}

/// On-pitch state for a single player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub fx: f32,
    pub fy: f32,
    pub stamina: f32,
    pub tackle_cd: u16,
    pub kick_cd: u16,
}

impl PlayerState {
    #[must_use]
    pub const fn new(x: f32, y: f32, fx: f32, fy: f32) -> Self {
        Self {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            fx,
            fy,
            stamina: 100.0,
            tackle_cd: 0,
            kick_cd: 0,
        }
    }
}

/// Ball position and velocity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallState {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

impl BallState {
    #[must_use]
    pub const fn center() -> Self {
        Self {
            x: PITCH_W * 0.5,
            y: PITCH_H * 0.5,
            vx: 0.0,
            vy: 0.0,
        }
    }
}

/// Current phase of the football match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MatchPhase {
    Playing = 0,
    GoalP1 = 1,
    GoalP2 = 2,
    GoldenGoal = 3,
    FullTime = 4,
}

/// Complete 2-player simultaneous football match state.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchState {
    pub p1: PlayerState,
    pub p2: PlayerState,
    pub ball: BallState,
    pub score_p1: u16,
    pub score_p2: u16,
    pub ticks_left: u32,
    pub celebration_ticks: u16,
    pub phase: MatchPhase,
    pub winner: i8, // -1 = ongoing, 0 = draw, 1 = P1, 2 = P2
}

impl Default for MatchState {
    fn default() -> Self {
        Self::new()
    }
}

impl MatchState {
    /// Creates a new match at kickoff.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            p1: PlayerState::new(PITCH_W * 0.25, PITCH_H * 0.5, 1.0, 0.0),
            p2: PlayerState::new(PITCH_W * 0.75, PITCH_H * 0.5, -1.0, 0.0),
            ball: BallState::center(),
            score_p1: 0,
            score_p2: 0,
            ticks_left: MATCH_TICKS,
            celebration_ticks: 0,
            phase: MatchPhase::Playing,
            winner: -1,
        }
    }

    fn reset_kickoff(&mut self) {
        self.p1.x = PITCH_W * 0.25;
        self.p1.y = PITCH_H * 0.5;
        self.p1.vx = 0.0;
        self.p1.vy = 0.0;
        self.p1.fx = 1.0;
        self.p1.fy = 0.0;

        self.p2.x = PITCH_W * 0.75;
        self.p2.y = PITCH_H * 0.5;
        self.p2.vx = 0.0;
        self.p2.vy = 0.0;
        self.p2.fx = -1.0;
        self.p2.fy = 0.0;

        self.ball = BallState::center();
    }

    /// Advances the simulation by one 60 Hz frame with simultaneous inputs from both players.
    pub fn step(&mut self, p1_in: PlayerInput, p2_in: PlayerInput) {
        if self.phase == MatchPhase::FullTime {
            return;
        }

        if matches!(self.phase, MatchPhase::GoalP1 | MatchPhase::GoalP2) {
            if self.celebration_ticks > 0 {
                self.celebration_ticks -= 1;
            }
            if self.celebration_ticks == 0 {
                if self.ticks_left == 0 && self.score_p1 != self.score_p2 {
                    self.finish_match();
                } else {
                    self.reset_kickoff();
                    self.phase = if self.ticks_left == 0 {
                        MatchPhase::GoldenGoal
                    } else {
                        MatchPhase::Playing
                    };
                }
            }
            return;
        }

        if self.ticks_left > 0 {
            self.ticks_left -= 1;
            if self.ticks_left == 0 {
                if self.score_p1 != self.score_p2 {
                    self.finish_match();
                    return;
                }
                self.phase = MatchPhase::GoldenGoal;
            }
        }

        Self::update_player(&mut self.p1, p1_in);
        Self::update_player(&mut self.p2, p2_in);
        self.resolve_player_collision();
        Self::collide_player_ball(&self.p1, &mut self.ball);
        Self::collide_player_ball(&self.p2, &mut self.ball);
        Self::try_kick(&mut self.p1, &mut self.ball, p1_in);
        Self::try_kick(&mut self.p2, &mut self.ball, p2_in);

        self.ball.x += self.ball.vx;
        self.ball.y += self.ball.vy;
        self.ball.vx *= BALL_FRICTION;
        self.ball.vy *= BALL_FRICTION;

        // Top / bottom touchlines
        if self.ball.y - BALL_RADIUS < 0.0 {
            self.ball.y = BALL_RADIUS;
            self.ball.vy = self.ball.vy.abs() * 0.85;
        } else if self.ball.y + BALL_RADIUS > PITCH_H {
            self.ball.y = PITCH_H - BALL_RADIUS;
            self.ball.vy = -self.ball.vy.abs() * 0.85;
        }

        // Goal lines or endline bounces
        let in_goal_mouth = self.ball.y >= GOAL_TOP && self.ball.y <= GOAL_BOTTOM;
        if self.ball.x < 0.0 && in_goal_mouth {
            self.score_p2 += 1;
            if self.phase == MatchPhase::GoldenGoal {
                self.finish_match();
            } else {
                self.phase = MatchPhase::GoalP2;
                self.celebration_ticks = CELEBRATION_TICKS;
            }
            return;
        }
        if self.ball.x > PITCH_W && in_goal_mouth {
            self.score_p1 += 1;
            if self.phase == MatchPhase::GoldenGoal {
                self.finish_match();
            } else {
                self.phase = MatchPhase::GoalP1;
                self.celebration_ticks = CELEBRATION_TICKS;
            }
            return;
        }

        if self.ball.x - BALL_RADIUS < 0.0 && !in_goal_mouth {
            self.ball.x = BALL_RADIUS;
            self.ball.vx = self.ball.vx.abs() * 0.85;
        } else if self.ball.x + BALL_RADIUS > PITCH_W && !in_goal_mouth {
            self.ball.x = PITCH_W - BALL_RADIUS;
            self.ball.vx = -self.ball.vx.abs() * 0.85;
        }
    }

    fn finish_match(&mut self) {
        self.phase = MatchPhase::FullTime;
        self.winner = if self.score_p1 > self.score_p2 {
            1
        } else if self.score_p2 > self.score_p1 {
            2
        } else {
            0
        };
    }

    fn update_player(p: &mut PlayerState, input: PlayerInput) {
        if p.tackle_cd > 0 {
            p.tackle_cd -= 1;
        }
        if p.kick_cd > 0 {
            p.kick_cd -= 1;
        }

        let mut ax = if input.ax.abs() < 0.15 { 0.0 } else { input.ax };
        let mut ay = if input.ay.abs() < 0.15 { 0.0 } else { input.ay };
        let mag = sqrt_f32(ax * ax + ay * ay);
        if mag > 1.0 {
            ax /= mag;
            ay /= mag;
        }
        if mag > 0.15 {
            p.fx = ax / mag.max(1.0);
            p.fy = ay / mag.max(1.0);
            let fmag = sqrt_f32(p.fx * p.fx + p.fy * p.fy);
            if fmag > 0.01 {
                p.fx /= fmag;
                p.fy /= fmag;
            }
        }

        let sprinting = input.sprint && p.stamina > 1.0 && mag > 0.15;
        if sprinting {
            p.stamina = (p.stamina - 0.8).max(0.0);
        } else {
            p.stamina = (p.stamina + 0.45).min(100.0);
        }

        let speed = if sprinting {
            BASE_SPEED * SPRINT_MULT
        } else {
            BASE_SPEED
        };
        p.vx = p.vx * 0.65 + ax * speed * 0.35;
        p.vy = p.vy * 0.65 + ay * speed * 0.35;

        if input.tackle && p.tackle_cd == 0 && p.stamina >= 15.0 {
            p.vx += p.fx * TACKLE_IMPULSE;
            p.vy += p.fy * TACKLE_IMPULSE;
            p.stamina -= 15.0;
            p.tackle_cd = 45;
        }

        p.x = (p.x + p.vx).clamp(PLAYER_RADIUS, PITCH_W - PLAYER_RADIUS);
        p.y = (p.y + p.vy).clamp(PLAYER_RADIUS, PITCH_H - PLAYER_RADIUS);
    }

    fn resolve_player_collision(&mut self) {
        let dx = self.p2.x - self.p1.x;
        let dy = self.p2.y - self.p1.y;
        let dist = sqrt_f32(dx * dx + dy * dy);
        let min_dist = PLAYER_RADIUS * 2.0;
        if dist > 0.001 && dist < min_dist {
            let overlap = (min_dist - dist) * 0.5;
            let nx = dx / dist;
            let ny = dy / dist;
            self.p1.x = (self.p1.x - nx * overlap).clamp(PLAYER_RADIUS, PITCH_W - PLAYER_RADIUS);
            self.p1.y = (self.p1.y - ny * overlap).clamp(PLAYER_RADIUS, PITCH_H - PLAYER_RADIUS);
            self.p2.x = (self.p2.x + nx * overlap).clamp(PLAYER_RADIUS, PITCH_W - PLAYER_RADIUS);
            self.p2.y = (self.p2.y + ny * overlap).clamp(PLAYER_RADIUS, PITCH_H - PLAYER_RADIUS);
        }
    }

    fn try_kick(p: &mut PlayerState, ball: &mut BallState, input: PlayerInput) {
        if !input.kick || p.kick_cd > 0 {
            return;
        }
        let dx = ball.x - p.x;
        let dy = ball.y - p.y;
        let dist = sqrt_f32(dx * dx + dy * dy);
        if dist <= KICK_REACH {
            let (kx, ky) = if dist > 0.01 {
                (dx / dist, dy / dist)
            } else {
                (p.fx, p.fy)
            };
            ball.vx = kx * KICK_SPEED + p.vx * 0.4;
            ball.vy = ky * KICK_SPEED + p.vy * 0.4;
            p.kick_cd = 15;
        }
    }

    fn collide_player_ball(p: &PlayerState, ball: &mut BallState) {
        let dx = ball.x - p.x;
        let dy = ball.y - p.y;
        let dist = sqrt_f32(dx * dx + dy * dy);
        let min_dist = PLAYER_RADIUS + BALL_RADIUS;
        if dist > 0.001 && dist < min_dist {
            let nx = dx / dist;
            let ny = dy / dist;
            let overlap = min_dist - dist;
            ball.x += nx * overlap;
            ball.y += ny * overlap;
            ball.vx = p.vx * 1.15 + nx * 2.2;
            ball.vy = p.vy * 1.15 + ny * 2.2;
        }
    }
}

/// Pure `#![no_std]` square root via 5 Newton-Raphson iterations.
#[must_use]
pub fn sqrt_f32(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    let mut g = if x > 1.0 { x * 0.5 } else { 1.0 };
    for _ in 0..8 {
        g = 0.5 * (g + x / g);
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kickoff_places_players_and_ball_at_symmetric_positions() {
        let m = MatchState::new();
        assert_eq!(m.ball.x, PITCH_W * 0.5);
        assert_eq!(m.ball.y, PITCH_H * 0.5);
        assert!(m.p1.x < m.p2.x);
        assert_eq!(m.phase, MatchPhase::Playing);
        assert_eq!(m.winner, -1);
    }

    #[test]
    fn simultaneous_dual_controller_movement() {
        let mut m = MatchState::new();
        let p1 = PlayerInput::from_bits(1.0, 0.0, 0);
        let p2 = PlayerInput::from_bits(-1.0, 0.0, 0);
        for _ in 0..10 {
            m.step(p1, p2);
        }
        assert!(m.p1.x > PITCH_W * 0.25);
        assert!(m.p2.x < PITCH_W * 0.75);
    }

    #[test]
    fn deadzone_ignores_tiny_stick_drift() {
        let mut m = MatchState::new();
        let drift = PlayerInput::from_bits(0.1, -0.1, 0);
        m.step(drift, drift);
        assert_eq!(m.p1.x, PITCH_W * 0.25);
        assert_eq!(m.p2.x, PITCH_W * 0.75);
    }

    #[test]
    fn diagonal_analog_input_is_normalized() {
        let mut m = MatchState::new();
        let diag = PlayerInput::from_bits(1.0, 1.0, 0);
        for _ in 0..20 {
            m.step(diag, PlayerInput::default());
        }
        let speed = sqrt_f32(m.p1.vx * m.p1.vx + m.p1.vy * m.p1.vy);
        assert!(speed <= BASE_SPEED + 0.05);
    }

    #[test]
    fn sprint_drains_and_idle_regenerates_stamina() {
        let mut m = MatchState::new();
        let sprint = PlayerInput::from_bits(1.0, 0.0, 2);
        for _ in 0..30 {
            m.step(sprint, PlayerInput::default());
        }
        assert!(m.p1.stamina < 85.0);
        let drained = m.p1.stamina;
        for _ in 0..20 {
            m.step(PlayerInput::default(), PlayerInput::default());
        }
        assert!(m.p1.stamina > drained);
    }

    #[test]
    fn tackle_grants_dash_burst_and_sets_cooldown() {
        let mut m = MatchState::new();
        let tackle = PlayerInput::from_bits(1.0, 0.0, 4);
        m.step(tackle, PlayerInput::default());
        assert!(m.p1.vx > BASE_SPEED);
        assert_eq!(m.p1.tackle_cd, 45);
        assert!(m.p1.stamina < 100.0);
    }

    #[test]
    fn player_collision_separates_overlapping_players() {
        let mut m = MatchState::new();
        m.p1.x = 400.0;
        m.p2.x = 410.0;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert!((m.p2.x - m.p1.x) >= PLAYER_RADIUS * 2.0 - 0.1);
    }

    #[test]
    fn kick_launches_ball_when_within_reach() {
        let mut m = MatchState::new();
        m.p1.x = m.ball.x - 25.0;
        m.p1.y = m.ball.y;
        m.step(PlayerInput::from_bits(0.0, 0.0, 1), PlayerInput::default());
        assert!(m.ball.vx > 8.0);
    }

    #[test]
    fn ball_bounces_off_top_bottom_and_endlines_outside_goal() {
        let mut m = MatchState::new();
        m.ball.y = 5.0;
        m.ball.vy = -6.0;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert!(m.ball.vy > 0.0);

        m.ball.x = 5.0;
        m.ball.y = 50.0; // outside goal mouth
        m.ball.vx = -8.0;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert!(m.ball.vx > 0.0);
        assert_eq!(m.score_p2, 0);
    }

    #[test]
    fn p1_goal_increments_score_and_resets_after_celebration() {
        let mut m = MatchState::new();
        m.ball.x = PITCH_W - 2.0;
        m.ball.y = PITCH_H * 0.5;
        m.ball.vx = 6.0;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert_eq!(m.score_p1, 1);
        assert_eq!(m.phase, MatchPhase::GoalP1);
        for _ in 0..CELEBRATION_TICKS {
            m.step(PlayerInput::default(), PlayerInput::default());
        }
        assert_eq!(m.phase, MatchPhase::Playing);
        assert_eq!(m.ball.x, PITCH_W * 0.5);
    }

    #[test]
    fn p2_goal_increments_p2_score() {
        let mut m = MatchState::new();
        m.ball.x = 2.0;
        m.ball.y = PITCH_H * 0.5;
        m.ball.vx = -6.0;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert_eq!(m.score_p2, 1);
        assert_eq!(m.phase, MatchPhase::GoalP2);
    }

    #[test]
    fn timer_expiry_with_lead_ends_match_and_sets_winner() {
        let mut m = MatchState::new();
        m.score_p1 = 2;
        m.score_p2 = 1;
        m.ticks_left = 1;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert_eq!(m.phase, MatchPhase::FullTime);
        assert_eq!(m.winner, 1);
    }

    #[test]
    fn tied_timer_expiry_enters_golden_goal_sudden_death() {
        let mut m = MatchState::new();
        m.ticks_left = 1;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert_eq!(m.phase, MatchPhase::GoldenGoal);
        assert_eq!(m.winner, -1);

        // Next goal wins immediately
        m.ball.x = 2.0;
        m.ball.y = PITCH_H * 0.5;
        m.ball.vx = -6.0;
        m.step(PlayerInput::default(), PlayerInput::default());
        assert_eq!(m.phase, MatchPhase::FullTime);
        assert_eq!(m.winner, 2);
    }

    #[test]
    fn sqrt_f32_computes_accurate_values() {
        let s = sqrt_f32(25.0);
        assert!((s - 5.0).abs() < 0.001);
        assert_eq!(sqrt_f32(0.0), 0.0);
    }

    #[test]
    fn player_clamps_within_pitch_bounds() {
        let mut m = MatchState::new();
        let left = PlayerInput::from_bits(-1.0, -1.0, 2);
        for _ in 0..120 {
            m.step(left, PlayerInput::default());
        }
        assert!(m.p1.x >= PLAYER_RADIUS);
        assert!(m.p1.y >= PLAYER_RADIUS);
    }

    #[test]
    fn fulltime_freezes_match_state() {
        let mut m = MatchState::new();
        m.phase = MatchPhase::FullTime;
        m.winner = 1;
        let bx = m.ball.x;
        m.ball.vx = 10.0;
        m.step(PlayerInput::from_bits(1.0, 0.0, 1), PlayerInput::default());
        assert_eq!(m.ball.x, bx);
    }
}
