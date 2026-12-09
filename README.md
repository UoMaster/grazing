# grazing

A command-line tool written in Rust.

## Development

```bash
cargo run -- --help
cargo build
cargo test
```

## Use it globally while developing

Link the debug binary into `~/.cargo/bin` once:

```bash
cargo build
ln -sf "$PWD/target/debug/grazing" ~/.cargo/bin/grazing
```

After that, every `cargo build` updates the global `grazing` command automatically
(the Rust equivalent of `pnpm link`).

For a release build installed into `~/.cargo/bin`:

```bash
cargo install --path . --locked
```

## Distribution

- `cargo install grazing` once the crate is published to crates.io
- Homebrew via a tap: `brew install <you>/tap/grazing`
- GitHub Releases with a shell installer, automated with
  [`cargo-dist`](https://opensource.axo.dev/cargo-dist/)
