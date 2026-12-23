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

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/wasm-football`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/wasm-football`](https://github.com/Mr-Kumar-Abhishek/wasm-football) (Public, `19 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.12 MB** (`120.9 KB`) |
| **Raw Brain On-Disk Footprint** | 0.34 MB (`346.8 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **7,492** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.10 KB/SLOC` (`6.3 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `6.36x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$8,081** (`6,86,898 INR`, `0.72 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.14% share)** | **$0** (`42 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 97.7 KB | 0.10 MB | 80.8% |
| Steps, Tasks & Messages | 21.3 KB | 0.02 MB | 17.6% |
| Scratch Scripts (`scratch/`) | 1.0 KB | 0.00 MB | 0.8% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.9 KB | 0.00 MB | 0.7% |

<!-- END_BRAIN_DATA_ADDENDUM -->
