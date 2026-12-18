# COCOMO II.2000 Post-Architecture Cost & Effort Report — WASM Football

## 1. Executive Summary
- **Project:** WASM Football (`Mr-Kumar-Abhishek/wasm-football`) — 2-Player Simultaneous Controller Soccer in `#![no_std]` Rust + WebAssembly
- **Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)
- **Measured Codebase Size:** **1,105 SLOC** (**1.105 KSLOC**; `1,303` raw lines)
- **Nominal Effort ($PM_{\text{nominal}}$):** **3.28 Person-Months**
- **Adjusted Effort ($PM_{\text{adjusted}}$):** **1.46 Person-Months**
- **Development Schedule ($TDEV$):** **4.14 Months**
- **Average Staffing:** **0.35 FTE**
- **Estimated Cost (at $10,000 / PM):** **$14,621**

---

## 2. Measured Source Lines of Code (SLOC)

| File | Raw Lines | Logical SLOC | Role |
|---|---:|---:|---|
| `crates/football-core/src/lib.rs` | 568 | 472 | 60Hz 2-player football physics engine & 16 TDD tests |
| `crates/football-wasm/src/lib.rs` | 149 | 108 | no_std WASM C-ABI bindings & 2 TDD tests |
| `web/index.html` | 94 | 89 | Mobile-friendly HTML5 shell & controller HUD |
| `web/style.css` | 140 | 120 | Responsive pitch, scoreboard & touch D-pad styles |
| `web/app.js` | 214 | 184 | 60 FPS Canvas renderer, Gamepad API Slots 0/1, keyboard/touch |
| `web/docs.html` | 54 | 54 | In-app engineering documentation viewer |
| `.github/workflows/ci.yml` | 30 | 28 | Rust test, TDD count gate, Clippy, WASM CI |
| `.github/workflows/pages.yml` | 54 | 50 | GitHub Pages WASM & docs deployment |
| **Total** | **1,303** | **1,105** | **1.105 KSLOC** |
