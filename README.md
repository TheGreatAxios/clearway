# clearway

Accessibility engine that runs anywhere Rust or WebAssembly does — WCAG 2.1/2.2, APCA, and ARIA with no browser required.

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
clearway = { version = "0.2", default-features = false }
```

## Reference

Run `clearway --help` for all options, or `clearway --llms` for machine-readable command documentation.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
