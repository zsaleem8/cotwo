# CO₂

`cotwo` turns the terminal into a rotating Earth screensaver. It renders
the globe offline, using the system time for sunlight, lunar phase and a
local clock. The default display uses monochrome ASCII.

## Build from source

Use a current stable Rust toolchain with Cargo. The first build may need
internet access to download dependencies. The Earth map is included.

1. Open a terminal in the directory containing this README and `Cargo.toml`.
   If you're in the parent `cotwo/` directory, run `cd root` first.
2. Build the optimized executable.

   ```sh
   cargo build --locked --release
   ```

3. Once Cargo finishes, launch the executable with color and UTF-8 shading.

   ```sh
   ./target/release/cotwo -cu
   ```

Press **q** to return to your shell. You can reuse the executable without
rebuilding until you change the source.

### Smaller build on Apple silicon

On Apple silicon with Rust 1.100.1, this build reduced the executable
from 422,208 to 406,368 bytes by sharing repeated machine instructions.
It writes to the same path as the regular release build.

```sh
cargo rustc --locked --release -- -Cllvm-args=-enable-machine-outliner=always
```

This option depends on the LLVM version bundled with Rust. Use the regular
release command if your toolchain rejects it.

## Run options

To build and run in one command, use Cargo.

```sh
cargo run --locked --release -- -cu
```

To use the examples below without installing anything, replace `cotwo`
with `./target/release/cotwo`. To install the command for your user
account, run `cargo install --locked --path .`.

| Command | Display |
| --- | --- |
| `cotwo` | Monochrome ASCII |
| `cotwo -c` | ANSI truecolor terrain |
| `cotwo -u` | Monochrome UTF-8 shading |
| `cotwo -cu` | Color and UTF-8 shading |

## Controls

| Key | Action |
| --- | --- |
| `i` | Show or hide the local clock, selected speed and pause status |
| `→` | Speed up by 0.25× |
| `←` | Slow down by 0.25× |
| Space | Pause or resume Earth, Sun and Moon together |
| `q` or Ctrl+C | Quit |

One rotation takes **90 seconds at 1.00×**. The speed ranges from 0.25×
(six minutes per turn) to 4.00× (22.5 seconds). While paused, the arrows
set the speed for when you resume.
The clock always shows real time.

The screensaver uses the alternate screen and restores the cursor, keyboard
mode and wrapping on exit. Redirected input or output is rejected.

Try 80 × 24 or larger with a dark background. The projection assumes cells
twice as tall as they are wide. Use a font that displays block characters
in a single column with `-u`. The info overlay moves between corners to
avoid the globe and sky markers. It disappears if no corner fits. If the
system offset is unavailable, the time is labeled UTC.

## How the scene works

- Earth, sunlight and both sky markers share one camera angle. Space holds
  the current view, including the day/night boundary and lunar phase.
  Resuming keeps the same longitude and refreshes the sky from current UTC.
- Each second, `sky.rs` computes the Sun and Moon directions from their
  right ascension, declination and Greenwich sidereal time. Lunar phase
  follows UTC at every speed. Marker sizes and distances
  are exaggerated to fit the screen. They can overlap or pass behind Earth.
- `globe.rs` projects one cell at a time. `terrain.rs` searches the
  [compressed map](assets/README.md) directly and blends colors with
  sunlight. Forests, deserts, ice and shallow coastal water are approximate.
  The stars are decorative.
- `terminal.rs` targets 24 fps using a monotonic clock. It skips missed
  deadlines and checks input between frames. During a pause it redraws
  on input, resize and visible clock ticks. With the info overlay turned
  off, it waits for input or a resize. An 8 KiB output buffer
  streams the cells to the terminal. Resizing does not allocate a larger
  frame or retain the previous screen. No video files, network access or
  location permissions are needed.

## Verify

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
```

Unit tests live alongside the Rust modules. Fixed dates cover solar seasons,
lunar phases, clock behavior, shading and camera rotation. On macOS or Linux
with Python 3.11 or newer, test the release binary in a pseudo-terminal.

```sh
python3 tools/test_terminal.py --seconds 60
```

This exercises all display modes, speed changes, pause and resume, the info
overlay, resizes, both exit keys and terminal restoration. The optional timed
run counts frames delivered to an 80 × 24 pseudo-terminal in color UTF-8
mode. Actual display speed depends on your terminal emulator.

## Third-party material

The map uses [Natural Earth](https://www.naturalearthdata.com/about/terms-of-use/)
public domain coastlines. See [map generation](assets/README.md) for the
source and regeneration steps.

Include [third-party notices](THIRD-PARTY-NOTICES.txt) with distributed
binaries. They cover the locked crates, including the unmodified
[skymath 0.7.2 source](https://crates.io/api/v1/crates/skymath/0.7.2/download)
under MPL-2.0. Recheck the notices when changing dependencies.
