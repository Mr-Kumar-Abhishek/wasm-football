# Software Development Life Cycle (SDLC) — WASM Football

## 1. Process Model
Iterative & Incremental Agile SDLC backed by Rust TDD (`>= 18` automated tests), Clippy (`-D warnings`), `wasm32-unknown-unknown --release` builds, and automated deployment to `gh-pages`.

## 2. System Architecture

```mermaid
flowchart LR
  GP["Gamepad[0] & Gamepad[1] / Keyboard / Touch"] -->|"60 FPS Poll"| JS["Canvas 2D Renderer (web/app.js)"]
  JS -->|"fb_step(p1, p2)"| WASM["football-wasm (no_std cdylib)"]
  WASM --> CORE["football-core (60Hz Physics & Rules)"]
```
