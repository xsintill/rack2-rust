## Module Overview
- Create a new `DR909` module that synthesizes classic 909-style drum voices (Kick, Snare, Closed Hat, Open Hat, Clap, Cymbal, Tom) using procedural DSP (no samples) to keep licensing clean.
- Provide individual outputs per voice and a summed `Mix` output.
- Trigger-driven design: voices fire on gate inputs; optional `Accent` input scales voice level.

## DSP Design (Procedural)
- Kick: Decaying sine with fast pitch sweep + click (short noise burst).
- Snare: Noise burst through bandpass + short tone oscillator; dual envelopes for noise/tone.
- Hats/Cymbal: Bandpass-filtered noise with metallic partials (ring of short phase-locked square/sine partials) and fast-decay envelopes.
- Clap: Multiple short noise bursts (series of transients) with slight randomness; short reverb-ish tail via simple comb.
- Tom: Sine/triangle oscillators with per-voice tuning; short decay envelope.
- Envelopes: Use existing `ADSR`-style or custom simple AR envelopes per hit; lightweight per-sample processing.
- Filters: Use existing `VCF` building blocks or inline biquad bandpass/hipass tailored for voices.

## IO Layout
- Inputs (Audio/Control):
  - `Clock` (optional, not required for v1)
  - `Accent` (0–10V), scales hit amplitude
  - Per-voice gate inputs: `Trig Kick`, `Trig Snare`, `Trig CH`, `Trig OH`, `Trig Clap`, `Trig Cym`, `Trig Tom1`, `Trig Tom2`, `Trig Tom3`
- Outputs:
  - Per-voice audio outputs: one per instrument (9–10 outputs)
  - `Mix` output (sum of all voices with per-voice levels)
- Channels: all mono (1 ch) per output port.

## Parameters (Representative Ranges)
- Global: `Mix Level` (0..=1), `Accent Sensitivity` (0..=1)
- Kick: `Level` (0..=1), `Tone` (pitch, 30..=120 Hz), `Decay` (0.02..=1.5 s), `Click` (0..=1)
- Snare: `Level` (0..=1), `Tone` (120..=400 Hz), `Noise` (0..=1), `Decay` (0.05..=1.2 s)
- Hats (CH/OH): `Level` (0..=1), `Tone` (band center 5k..=10k), `Decay` CH (0.01..=0.3), OH (0.05..=1.0)
- Clap: `Level` (0..=1), `Spread` (burst spacing), `Decay` (0.1..=1.2)
- Cymbal: `Level` (0..=1), `Tone` (metal partial brightness), `Decay` (0.2..=2.5)
- Toms (1–3): `Level` (0..=1), `Tune` (80..=180 Hz), `Decay` (0.1..=1.5)
- `hp()` width: start with 40 HP (wide panel); can adjust later.

## Implementation Steps
1. Add `crates/rack2-dsp/src/dr909.rs` implementing `Module`:
   - Buffers: per-voice output vectors and per-voice trigger/accents states.
   - `process_block`: update envelopes/oscillators per sample; write to voice outputs and `Mix`.
   - `num_inputs/num_outputs`, `get_input_buffer/get_output_buffer`, parameters.
2. Register in `rack2-dsp/src/lib.rs` (pub mod dr909).
3. Update loader (`crates/rack2-loader/src/lib.rs`): map `"DR909"` to `Dr909::new()`; param name mapping by strings as with other modules.
4. GUI (`crates/rack2-gui/src/main.rs`): add parameter ranges for `DR909` names; keep UI minimal (labels + sliders).
5. Test patch (`test_patch_dr909.json`):
   - Use existing `Sequencer` or simple `LFO` to generate gates for a few voices.
   - Route selected voices and `Mix` to `AudioOutput`.
   - Reasonable default levels.
6. Patch selector: add `DR909` test entry.
7. Build & run; verify audio hits on triggers; adjust envelopes/filters for recognizable character.

## Validation
- Run GUI, select `DR909` patch, confirm per-voice outputs and audible hits.
- Stress test triggers at varying rates; ensure no panics and consistent buffer resizing.
- Confirm CPU remains reasonable by keeping algorithms simple and avoiding allocations in `process_block`.

## Future Enhancements
- Internal step sequencer with per-voice patterns and accent track.
- Per-voice pan; stereo mix output.
- Sample-based switch for closer authenticity (optional, with licensing considerations).
- UI improvements: per-voice meters, mute/solo.

## Notes
- We’ll keep the initial version procedural and compact to get sounds quickly and keep the code simple.
- Parameter names will match the GUI slider text for loader mapping consistency.
- If you prefer a smaller HP width initially, we can start at 28 HP and expand later.
