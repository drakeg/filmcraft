# MM-AUDIO-1 audio review

## Scope

Review the existing audio path for dialogue levels, noise treatment, music ducking, and channel
balance without changing source media or enabling destructive processing by default.

## Findings

- Dialogue level matching is provided by `essentialSound.autoMatch`, which measures integrated
  BS.1770/EBU R128 loudness through `filmcraft_audio_dsp::LoudnessMeter` and applies match gain to
  the selected clip.
- Noise and dialogue cleanup are available through the Essential Sound restoration effects. They
  are clip effects reconciled by the engine, so the source remains unchanged and the operation is
  undoable.
- Music and ambience ducking is provided by `essentialSound.generateDucking`. It detects trigger
  activity with a 10 ms envelope, bridges short pauses, drops short blips, and writes volume
  keyframes with fades. Existing volume automation is replaced only when the command is explicitly
  invoked; playback and export use the resulting ordinary clip automation.
- Channel balance uses the upstream BS.775 matrix and 5.1 panner. The default stereo mixdown is
  `FrontRear`; LFE inclusion is an explicit preference, and 5.1-to-stereo conversion excludes LFE
  by default.
- No destructive default was found: source media is not rewritten, and the audio commands operate
  through undoable project edits.

## Verification

Source inspection covered `crates/audio-dsp`, `crates/engine/src/essential_sound.rs`,
`crates/render/src/audio.rs`, and the existing audio DSP and render tests.

The intended checks are:

```text
cargo fmt --check
cargo test -p filmcraft-audio-dsp
cargo test -p filmcraft-engine
cargo test -p filmcraft-render
cargo clippy -p filmcraft-audio-dsp --all-targets -- -D warnings
```

They were not runnable in this environment because `cargo` is not installed (`cargo: command not
found`). No test result is claimed.

## Disposition

The requested behavior is already implemented in the stable base and this branch adds the review
record only. Independent ChatGPT QA is required before merge; this is not a merge approval.
