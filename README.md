# smix

A simple per-application volume mixer for PipeWire/PulseAudio on Linux.

Built as a quick-launch panel applet for a custom Arch system bar — single keypress or button opens it, Escape closes it. Works standalone too.

## Features

- Lists all active audio playback streams with per-app volume sliders
- Real-time volume control while dragging
- Click the percentage label to reset a stream to 100%
- Mute toggle per stream
- Polls for new/removed streams every 500ms
- Minimal dark UI — JetBrains Mono Nerd Font, green accent (#56e89b)
- Press Escape to close

## Requirements

- Linux with PipeWire + pipewire-pulse (Arch/other distros)
- `libpulse` installed (present if `pactl` works)
- JetBrains Mono Nerd Font installed system-wide

## Build

```sh
cargo build --release
cp target/release/smix ~/.local/bin/
```

## Usage

Launch from a bar button, keybind, or terminal:

```sh
smix
```

Press **Escape** to close.
