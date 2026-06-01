# idv-jump

A desktop tool for measuring jump distance and simulating mouse press duration in *Identity V* (追逐织梦兔). Built with **Tauri 2**, **SvelteKit 5**, and **Rust**.

## Features

- **Visual overlay** — Press `Q` to project two guide lines from the current mouse position onto a transparent fullscreen canvas.
- **Distance measurement** — Move the mouse along the guide line, then press `E` to lock the distance and compute the press duration (`distance × multiplier`).
- **Auto press** — Press `Space` to automatically hold and release the left mouse button for the computed duration.
- **Persistent config** — Multiplier and angle are saved to disk and restored on next launch.

## Prerequisites

| Tool | Version |
|------|---------|
| [Node.js](https://nodejs.org/) | LTS (≥ 18) |
| [Rust](https://rustup.rs/) | stable |
| [Tauri CLI](https://v2.tauri.app/start/prerequisites/) | 2.x |

### Platform-specific

- **macOS** — Xcode Command Line Tools (`xcode-select --install`). Grant **Accessibility** permission to the app for mouse simulation.
- **Windows** — [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (pre-installed on Windows 10+). Visual Studio C++ Build Tools.
- **Linux** — See [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux).

## Getting Started

```bash
# Clone the repository
git clone https://github.com/jennyholzer/idv-jump.git
cd idv-jump

# Install frontend dependencies
npm install

# Run in development mode (hot-reload)
npm run tauri dev

# Build a release bundle
npm run tauri build
```

The built application will be in `src-tauri/target/release/bundle/`.

## Usage

1. Open the game window.
2. Move the mouse to the jump origin point.
3. Press **Q** — two angled guide lines appear on a fullscreen overlay.
4. Move the mouse left or right until the highlighted point aligns with the target.
5. Press **E** — the measurement is confirmed and the overlay closes.
6. Press **Space** — the app automatically holds and releases the left mouse button for the computed duration.
7. Press **Esc** — cancel the current measurement.

### Settings

| Setting | Description |
|---------|-------------|
| **Distance Multiplier** | `press_time (ms) = distance (px) × multiplier` |
| **Guide Line Angle** | Angle between the guide line and horizontal axis, range (0°, 90°) |

Settings are persisted automatically and restored on next launch.

## Project Structure

```
idv-jump/
├── src/                        # Frontend (SvelteKit 5)
│   ├── routes/
│   │   ├── +page.svelte        # Main settings panel
│   │   └── overlay/+page.svelte# Transparent overlay canvas
│   └── lib/
│       ├── config.ts           # Shared types
│       ├── geometry.ts         # Focus-point calculation
│       └── events.ts           # Tauri event name constants
├── src-tauri/                  # Backend (Rust)
│   ├── src/
│   │   ├── lib.rs              # App entry, global shortcuts
│   │   ├── commands.rs         # Tauri invoke commands
│   │   ├── state.rs            # App state, persistence
│   │   └── input.rs            # Mouse simulation (enigo)
│   └── tauri.conf.json         # Tauri configuration
├── package.json
└── README.md
```

## License

MIT
