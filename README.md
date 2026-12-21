# clearway

Check HTML for accessibility issues without a browser. Runs 106 built-in WCAG 2.1, WCAG 2.2, APCA, and ARIA rules in pure Rust and WebAssembly.

[![CI](https://github.com/TheGreatAxios/clearway/actions/workflows/ci.yml/badge.svg)](https://github.com/TheGreatAxios/clearway/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/TheGreatAxios/clearway)](https://github.com/TheGreatAxios/clearway/releases)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](LICENSE-MIT)

## Quickstart

```sh
clearway ./index.html
curl -s https://example.com | clearway - --json
clearway ./index.html --sarif > clearway.sarif
clearway ./snapshot.json --ir --json
clearway --rules
```

```text
╭──────────────────────────────────────────────────╮
│ clearway                                         │
│  FAILED   ███████████████████░  97% rules clean  │
│ 2 violation(s)  ·  0 warning(s)  ·  0 incomplete │
│ 97 rules run · 14 elements checked               │
╰──────────────────────────────────────────────────╯
```

## Install

```sh
brew install TheGreatAxios/tap/clearway
cargo install clearway
```

Or use it as a Rust library with zero I/O dependencies:

```toml
[dependencies]
clearway = { version = "0.3", default-features = false }
```

## Commands

| Command | What it does |
| --- | --- |
| clearway FILE.html | Check a local HTML file and return a non-zero exit code on errors. |
| clearway - | Read HTML or browser snapshot JSON from standard input. |
| clearway FILE.json --ir | Check a saved browser DOM snapshot. |
| clearway FILE.html --sarif | Write SARIF 2.1.0 JSON for GitHub Code Scanning. |
| clearway FILE.html --tags LIST | Run only rules matching tags such as wcag2a or wcag2aa. |
| clearway --rules | List all 106 built-in rules and their WCAG levels. |

Run clearway --help for all flags, or clearway --llms for agent docs.

## Output and Design

- Shows clean cards and findings tables in a terminal. Outputs compact TOON when piped, or JSON and SARIF for CI.
- Runs all 106 rules with no headless browser. Compiles to WebAssembly for live page checks.
- Uses zero unsafe Rust code and caps input size at 64 MiB. Exits with 0 (clean), 1 (violations), or 2 (error).
- See [docs/cli.md](docs/cli.md) for CI examples and [docs/browser-and-wasm.md](docs/browser-and-wasm.md) for WebAssembly usage.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
