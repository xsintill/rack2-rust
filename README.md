# rack2-rust

Rust port of Rack 2 core functionality: engine, DSP, audio I/O, patch loader, and a minimal UI.

This project is developed under GPL-3.0-or-later to remain compatible with Rack v2 licensing.

Goals:
- Deterministic audio engine and graph scheduler
- Shared DSP utilities and core module set
- Cross-platform audio via `cpal`
- Patch import/export and headless CLI
- Minimal portable UI

