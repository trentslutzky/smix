# smix

A simple per-application volume mixer for PipeWire/PulseAudio, replacing kmix with a cleaner UI. Primarily designed to be launched from a button in a custom Arch system bar (single keypress opens, Escape closes), but works standalone too.

## Stack

- **Rust + Iced 0.13** — native GUI, single binary, Elm-style architecture
- **pulsectl-rs 0.3** — high-level wrapper over libpulse-binding for listing streams and muting
- **libpulse-binding 2** — used directly for `set_sink_input_volume` (absolute volume set), since pulsectl-rs only has relative ±% helpers
- **PipeWire** via `pipewire-pulse` compat layer (system is Arch Linux with PipeWire 1.6.x)

## Project layout

| File | Purpose |
|---|---|
| `src/main.rs` | Iced `Application`: `Mixer` struct, `Message` enum, `update/view/subscription` |
| `src/audio.rs` | `AudioController` wrapping `SinkController`, exposes `list_streams / set_volume / set_mute` |
| `src/theme.rs` | Custom dark theme: palette constants, style functions for container/slider/button/text |

## Key design decisions

- **Polling, not subscribe**: streams are refreshed every 500ms via `iced::time::every`. Simple, robust, sufficient for a mixer.
- **Optimistic UI for slider**: `VolumeChanged` updates local state immediately and writes to PA on every tick (real-time). `dragging: Option<u32>` prevents the poll from snapping the slider back mid-drag.
- **SinkController on main thread**: `pulsectl::SinkController` contains `Rc<RefCell<Mainloop>>` (!Send). It lives in `Mixer` state, which is fine since Iced 0.13's `update/view` runs on a single thread (State only needs `'static`, not `Send`).
- **Absolute volume via introspect**: `audio.rs::set_volume` calls `sink.handler.introspect.set_sink_input_volume()` directly — the `handler` field on `SinkController` is public.
- **Volume range**: 0.0–1.5 (150%) matching kmix/pavucontrol convention.
- **Client name fallback**: streams without `application.name` (e.g. Spotify via native PipeWire) fall back to `get_client_info()` lookup. Electron/Chromium apps prefer `application.process.binary` over the generic `application.name = "Chromium"`.

## Theme

- Background: `#0e0e10`, cards: `#18181b`, slider rail: `#27272a`
- Accent: `#56e89b` (green) — slider fill, mute button when active
- Text: `#e4e4e7`, dim: `#71717a`
- Font: **JetBrains Mono Nerd Font Mono** (loaded by family name, must be system-installed)
- Mute button uses nerd font glyph `\u{f026}` when muted, plain "M" when not

## Build and run

```sh
cargo build --release
./target/release/smix
# or
cargo run
```

No extra system deps beyond `libpulse` (already present if `pactl` works).

## Testing

- Start audio in 2+ apps, run smix — all should appear as cards
- Drag slider → volume changes in real time; confirm with `pactl list sink-inputs | grep Volume`
- Click percentage label → resets to 100%
- Click M → audio mutes; click again → unmutes
- With smix running, start audio in a new app → card appears within ~500ms
- Press Escape → app closes

## What's deferred (v1.1+)

- Event-driven updates (libpulse subscribe instead of polling)
- Output device picker / master sink volume
- Input/mic control
- Per-stream VU meters (requires PA peak monitoring streams)
- App icons via freedesktop icon lookup
- System tray / hotkey support
