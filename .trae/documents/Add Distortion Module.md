## Goals

* Initialize a new Git-backed Rust workspace for "rack2-rust".

* Define an architecture and step-by-step strategy to port Rack 2 core functionality to Rust while respecting licensing.

## Licensing & Scope

* Adopt `GPL-3.0` for the repo to remain compliant with Rack v2’s license and derivative-work requirements. Rack v2 is licensed under GPLv3 with a non-commercial plugin exception [VCVRack/Rack v2 LICENSE](https://github.com/VCVRack/Rack/blob/v2/LICENSE.md).

* Avoid copying non-API source or graphics; reimplement behavior in Rust. Postpone any reuse of branding or UI assets due to CC BY-NC(-ND) restrictions.

* Initial scope: core engine (graph, audio processing, parameters), a subset of core modules, audio I/O, patch loader, and a minimal UI. Plugin compatibility is a later milestone.

## Repository Setup

* Create a Git repo: `git init`, configure `.gitignore` for Rust (`target/`, `**/*.rs.bk`, editor/OS artifacts).

* Add `README.md`, `LICENSE` (GPL-3.0), `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`.

* Initialize Cargo workspace with member crates (below). Use MSRV aligned with stable Rust.

* Set up GitHub Actions for CI: `ubuntu-latest`, `windows-latest`, `macos-latest` with `cargo build`, `cargo test`, `cargo clippy`, `cargo fmt --check`.

## Workspace Architecture (Crates)

* `rack2-core`: data model and scheduling

  * Patch, Module, Port, Cable, Param, Polyphony, SampleClock, EventQueue

  * Graph builder and topological scheduler, cycle detection with unit delay handling

* `rack2-dsp`: shared DSP utilities

  * Signals/Frames, filters, oscillators, envelopes, interpolation, parameter smoothing

* `rack2-audio`: host audio I/O abstraction

  * `AudioBackend` trait with implementations via `cpal` (WASAPI/ASIO/CoreAudio/JACK)

  * Latency management, buffer size negotiation, sample-rate change handling

* `rack2-engine`: real-time processing

  * Block processing loop, parameter/event application, voice allocation, performance counters

* `rack2-plugin-api`: Rust plugin SDK

  * Traits for modules/params/ports; optional `extern "C"` boundary for future C/C++ bridge

* `rack2-loader`: patch import/export

  * `.vcv` JSON reader/writer, mapping to Rust modules, basic validation

* `rack2-ui`: minimal UI host (later milestone)

  * `winit` + `egui` for portability; visual patch graph and module panels

* `rack2-cli`: headless runner

  * Load a patch, render offline/real-time, export WAV for golden tests

## Porting Strategy

* Start with engine skeleton and deterministic scheduling:

  * Implement data structures, graph build, and sample/block processing.

  * Parameter smoothing and per-sample modulation support where needed.

* Implement a minimal core module set:

  * VCO, LFO, VCA, Mixer, ADSR, Noise, Simple Filter.

  * Define consistent CPU cost and latency characteristics.

* Audio I/O:

  * Use `cpal` for output and input; configurable buffer size and sample rate.

  * Provide offline render path for tests/benchmarks.

* Patch loader:

  * Read `.vcv` format; map known module IDs to Rust implementations.

  * Fallback handling for unsupported modules.

* UI (later):

  * Simple graph view, module properties, connection editing with `egui`.

## Compatibility & Interop

* Aim for behavioral compatibility rather than binary/plugin ABI parity initially.

* Defer C/C++ plugin interop via FFI until engine stabilizes; prototype a C ABI layer in `rack2-plugin-api` to host simple external modules.

* Keep serialization compatible with Rack 2 patches where feasible; otherwise support import-only with clear warnings.

## Testing & Quality

* Unit tests for graph topology, scheduling, and DSP building blocks.

* Golden audio tests: offline renders compared against stored references.

* Property-based tests with `proptest` for stability and invariants.

* Benchmarks with `criterion` to track performance regressions.

* Static checks: `clippy` with `deny(warnings)`, `rustfmt`.

## CI/CD

* GitHub Actions: cache Cargo, run tests and benches (benches optional).

* Nightly job (optional) for experimental features gated behind crate feature flags.

* Release pipeline for `rack2-cli` binaries.

## Milestones

1. Repo & workspace skeleton with CI and license
2. Core data model and scheduler
3. DSP utilities and initial module set (VCO/LFO/VCA/Mixer/ADSR)
4. Audio I/O (cpal) + offline renderer
5. Patch loader for a subset of `.vcv` modules
6. Minimal UI host (winit + egui)
7. Plugin SDK (Rust) + sample third-party module
8. Optional C ABI bridge and interop prototype
9. Feature parity expansion and performance optimization

## Risks & Mitigations

* License compliance: adhere to GPLv3; avoid copying non-API code or restricted assets.

* Real-time performance: prioritize lock-free data structures, avoid allocations in audio thread, use `no_std` patterns where practical.

* Cross-platform audio/UI variability: abstract via traits, test on Windows/macOS/Linux.

## Next Actions (after approval)

* Initialize Git repo and Cargo workspace with the crate layout above.

* Add CI, linting, and formatting.

* Scaffold `rack2-core` types and `rack2-engine` processing loop.

* Implement `rack2-audio` with `cpal` and `rack2-cli` for offline render.

* Begin porting the first module set and basic patch loading.

