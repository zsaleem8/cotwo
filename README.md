# CO₂

`cotwo` is a Rust terminal screensaver in development. The first scene will
show a rotating Earth with a local clock and sunlight based on system time.

The current build prints the selected display mode and exits. It leaves the
terminal settings unchanged.

## Try the CLI

Use stable Rust with support for the 2024 edition. Run these commands from
the directory containing `Cargo.toml`.

```sh
cargo run -- --help
cargo run           # Monochrome ASCII
cargo run -- -c     # ANSI color ASCII
cargo run -- -u     # Monochrome UTF-8
cargo run -- -cu    # ANSI color UTF-8
```

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

CLI tests live in the `tests` module in `src/main.rs`. They cover display
modes, help text and invalid options.
