# WASM Football — 2-Player Simultaneous Controller Soccer (Rust + WASM)

A real-time 60 Hz **2-player simultaneous football** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, featuring **dual Gamepad API controller support** (`Gamepad 0` vs `Gamepad 1`), simultaneous keyboard & mobile touch controls, and automated **GitHub Pages** deployment.

- **Play Live (GitHub Pages):** [https://mr-kumar-abhishek.github.io/wasm-football/](https://mr-kumar-abhishek.github.io/wasm-football/)
- **Documentation:**
  - [Game Design Document (GDD)](docs/GDD.md)
  - [Software Development Life Cycle (SDLC)](docs/SDLC.md)
  - [Agile Sprints & Backlog](docs/AGILE-SPRINTS.md)
  - [COCOMO II.2000 Cost & Effort Report](docs/COCOMO-2000-REPORT.md)

## Controls
- **Gamepads (Simultaneous):** Left Stick / D-Pad = Move · `A/Cross` = Kick · `RT/X` = Sprint · `B/RB` = Tackle Dash
- **Keyboard Fallback:** P1 `WASD` + `Space` (Kick) / `LShift` (Sprint) / `F` (Tackle) · P2 `Arrows` + `Enter` (Kick) / `RShift` (Sprint) / `.` (Tackle)

## Build & Test

```bash
cargo test --workspace
cargo build -p football-wasm --target wasm32-unknown-unknown --release
```

## License
MIT — see [LICENSE](LICENSE).
