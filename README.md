# Couchfetch

Watch the fire grow as your CPU gets busy. Fill the night sky with stars as your memory fills up. Couchfetch is a Linux terminal app that puts live system information beside a moving pixel landscape.

![Demo of the ocean, aurora and campfire with simulated readings](preview.gif)

## Run it

Use Linux, Rust 1.88 or newer and a UTF-8 terminal with truecolor support. The animated view needs at least 72 columns and 18 rows. Try 104 × 26 for the framing above.

```sh
git clone https://github.com/Metal-Bat/couchfetch.git
cd couchfetch
cargo run --release --locked -- --demo
```

Press **Tab** to change locations, **Space** to pause or resume, and **Q** or **Esc** to exit. The demo uses synthetic readings. Omit `--demo` for your own system.

Install from the project with `cargo install --locked --path .` to use the commands below. You can also run the compiled executable directly from `./target/release/couchfetch`.

| Command | Result |
|---|---|
| `couchfetch` | Live CPU, RAM, root usage, uptime and machine details |
| `couchfetch --once` | Leave a single illustrated snapshot in your shell |
| `couchfetch art --theme lake` | Show only the landscape |
| `couchfetch say "Build passed" --theme ember` | Pair a short message with a scene |
| `echo "Ready" \| couchfetch say` | Print one illustrated message to a terminal |
| `couchfetch --random --fps 10` | Pick a starting location and cap the refresh rate |
| `couchfetch --plain` | Print text for scripts |

Messages accept up to 240 printable ASCII characters. Redirecting stdout, setting NO_COLOR or using TERM=dumb selects plain text. Animated scenes default to 15 FPS, with a range of 1–30. For shell startup use `--once` to return to your prompt.

## Make a theme

Every scene reads three signals. The built-ins use CPU utilization for motion and glow, and RAM usage for density. Local TOML files can remap any of them to CPU, RAM or root filesystem usage.

| Theme | Motion | Density | Glow |
|---|---|---|---|
| ocean · Pelagic | Currents and jellyfish drift | Plankton | Sunbeams |
| lake · Boreal | Aurora movement | Stars | Aurora brightness |
| ember · Ember | Flame height | Sparks | Firelight |

```sh
couchfetch theme list
couchfetch theme create > lagoon.toml
couchfetch theme validate lagoon.toml
couchfetch --theme lagoon.toml --simulate cpu=95,ram=70,disk=45
```

Try changing CPU from 95 to 5 with the other inputs held constant. The [sample theme](themes/lagoon.toml) binds CPU to underwater particle density. Simulation always uses fictional machine information. The missing input fallback for artwork is 35%.

Schema version 1 requires a name of 1–12 ASCII letters, numbers or hyphens, a built-in scene, a three-byte RGB accent, a speed from 0.1 to 3.0, a smoothing time from 0 to 10000 ms and all three bindings. Files are limited to 16 KiB. Settings are loaded on launch. TOML remixes existing locations. New geometry currently lives in Rust.

## Under the hood

[System sampling](src/system.rs) reads local Linux counters about once per second. [Theme mapping](src/theme.rs) normalizes readings and smooths changes independently of frame rate. [Scene rendering](src/art.rs) computes pixels from elapsed time. [Terminal output](src/view.rs) uses each half-block cell for two vertical pixels, with Ratatui updating changed cells and Crossterm handling input.

The app works offline. It does not upload metrics. A container may expose host counters. Shell and terminal names come from environment variables.

## Contributing

See the [roadmap](ROADMAP.md) for the Linux v1 scope. Include a demo-mode preview with any visual change so your machine information stays private. From the project root, run the same checks as CI.

```sh
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo build --locked --release
python3 tests/terminal.py
```

The interactive tests use Python 3's standard library. Couchfetch itself runs as a Rust executable.

## License

MIT. See [LICENSE](LICENSE).
