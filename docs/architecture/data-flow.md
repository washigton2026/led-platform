# Fluxo de dados — render→saída e áudio→luz

Saiu do `CLAUDE.md` (secção «Crate map», linhas 55–74 da main `6142c02`) no D2, 2026-11-28, verbatim.
O mapa de crates e o DAG continuam no [`CLAUDE.md`](../../CLAUDE.md).

Data flow: `led-layout` compiles the mapping → `led-sequencer` composes effects over time
(a `Timeline` *is* an `Effect`) → `led-pixel-engine` renders `LogicalFrame`s → (lock-free
triple buffer) → `Hal` applies the mapping **once** → `DeviceDriver` fan-out →
`SimulatorDevice` / `SacnDevice`. `Heartbeat` runs on its own thread.

Audio→light (Phase-1, wired): `led-audio` analyzes samples → `led-core::AudioFeatures` →
`led-pixel-engine`'s `AudioShare` (written by the audio thread) → reactive effects
(`BandPulse`, `BeatFlash`) read it on the render thread. `led-pixel-engine` consumes
`AudioFeatures` from `led-core`, so it does **not** depend on `led-audio` (only the
app/test wires them together).

Audio intelligence (`audio-core`, now wired via `led-bridge`): a separate, richer realtime
pipeline — own `AudioFeatures` (adds `peak`, `onset`, `bpm`, `spectral_centroid`,
`spectral_rolloff`, `spectral_flux`, `musical_section`; `spectrum` is `[f32; 512]` not
`Vec<f32>` for a `Copy`, alloc-free struct). **Contract divergence resolved at the
`led-bridge` boundary** (Cycle 3): `led_bridge::adapt_into` maps v1→v0 fields
(`bass_energy→bass`, `mid_energy→mid`, etc.), zero-alloc after warmup. `BridgeHandle`
spawns a thread that polls `watch::Receiver<V1>` and calls `AudioShare::publish` at the
analysis rate (~5ms/hop). `SimLoop` provides a hardware-free end-to-end test of the full
pipeline: SineGen → Analyzer → adapt → AudioShare → BandPulse/BeatFlash → pixels.
