# clearway

Fast, browser-agnostic accessibility engine in pure Rust and WebAssembly. Runs 106 built-in rules for WCAG 2.1/2.2, APCA, and ARIA without a browser.

## Install

```sh
brew install TheGreatAxios/tap/clearway
# or
cargo install clearway
```

## Quick Start

```sh
clearway ./index.html
clearway ./index.html --json
clearway ./index.html --sarif > clearway.sarif
```

## Library

```toml
[dependencies]
clearway = { version = "0.3", default-features = false }
```

## Reference

Run `clearway --help` for all options, or `clearway --llms` for machine-readable command documentation.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
