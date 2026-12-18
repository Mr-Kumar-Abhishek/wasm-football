# Game Design Document (GDD) — WASM Football

## 1. High Concept
**WASM Football** is a real-time 60 Hz **2-player simultaneous football (soccer)** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, supporting **dual simultaneous USB/Bluetooth Gamepad controllers** via the browser Gamepad API (+ simultaneous keyboard & mobile touch controls).

## 2. Core Mechanics
- **Pitch (`900 × 540`):** Left goal (P1 defends, P2 attacks) and Right goal (P2 defends, P1 attacks), `GOAL_TOP = 195`, `GOAL_BOTTOM = 345`.
- **Simultaneous Dual-Controller Loop:** Every 60 Hz frame reads `Gamepad[0]` (P1) and `Gamepad[1]` (P2) simultaneously, applying analog stick deadzone/normalization, momentum, sprint stamina drain/regen, tackle dash bursts (45-tick cooldown), and directional kicks.
- **Match Clock & Golden Goal:** 90-second match (`5,400` ticks). If tied at `00:00`, enters **Golden Goal** sudden death where the next goal wins immediately.
- **Haptic Feedback:** Triggers dual-rumble on goals when supported by connected controllers.
