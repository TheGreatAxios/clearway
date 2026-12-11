# clearway

[![Crates.io](https://img.shields.io/crates/v/clearway.svg)](https://crates.io/crates/clearway)
[![docs.rs](https://img.shields.io/docsrs/clearway)](https://docs.rs/clearway)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Fast, browser-agnostic WCAG 2.1 and 2.2 accessibility engine for HTML5, live browsers, CI, and WebAssembly.

## Features

- 113 built-in rules covering WCAG 2.0/2.1/2.2, WAI-ARIA 1.2/1.3, and HTML-AAM.
- Static HTML CLI, live Chrome/Playwright/CDP snapshots, pure-Rust library, and WebAssembly support.
- Deterministic split between `violations` (fails CI with exit code 1) and `incomplete` (flags ambiguous cases for manual review).
- Machine-readable output through `squelch` (`--format <toon|json|yaml|md|jsonl>`, `--json`, `--markdown`, `--llms`, `--schema`) plus `--sarif` for GitHub Code Scanning.

## Install

Install with Homebrew (macOS and Linux):

```sh
brew install TheGreatAxios/tap/clearway
```

Or install from crates.io:

```sh
cargo install clearway
```

## Quickstart

```sh
clearway index.html
curl -s https://example.com | clearway -
clearway index.html --json
clearway index.html --format yaml
clearway index.html --sarif > clearway.sarif
clearway index.html --tags wcag2a,wcag2aa
clearway --llms
clearway --schema
```

When stdout is piped to another process, `clearway` defaults to compact `toon` output. On a terminal, it prints a human-readable report:

```text
clearway: 1 violation(s), 0 warning(s), 0 incomplete across 95 rules (7 elements checked)
  [ERROR] (Critical) image-alt — Images must have alternate text
          selector: html > body > main > img
          detail:   Provide an alt attribute (or empty alt="" for decorative images) on every <img> element.
          snippet:  <img src="hero.png">
```

### Common CLI Flags

- `--format <toon|json|yaml|md|jsonl>`: Select structured output format (defaults to `toon` when piped).
- `--json`: Shorthand for `--format json`.
- `--markdown`: Shorthand for `--format md`.
- `--sarif`: Emit SARIF 2.1.0 JSON for GitHub Code Scanning.
- `--ir`: Parse input as serialized Document IR JSON instead of HTML.
- `--tags <LIST>`: Run rules matching comma-separated tags (for example `wcag2a,wcag2aa`).
- `--profile <standard|act>`: Select `standard` (default) or `act` conformance profile.
- `--all-rules`: Include rules disabled by default.
- `--rules`: List all built-in accessibility rules and exit.
- `--bench <N>`: Run `N` audit iterations and report timing (`us/audit`).
- `--llms`, `--llms-full`, `--schema`: Print command documentation or JSON Schema and exit.
- `--full-output`, `--filter-output <PATHS>`, `--token-count`, `--token-limit <N>`, `--token-offset <N>`: Envelope, field projection, and token pagination controls.

### Rust Library

Disable default features to use the pure-Rust engine without CLI dependencies:

```toml
[dependencies]
clearway = { version = "0.1", default-features = false }
```

```rust
use clearway::{AuditOptions, audit_html};

let html = r#"<!doctype html><html lang="en"><head><title>Home</title></head><body><main><h1>Hello</h1></main></body></html>"#;
let report = audit_html(html, &AuditOptions::default());
assert_eq!(report.summary.violations, 0);
```

## Benchmark

Measured locally in static HTML5 mode (1 warmup run and 3 timed runs, median reported) across the 5 fixtures in `benchmarks/fixtures/`:

```sh
cargo build --release && node benchmarks/run.mjs --runner benchmarks/runners/clearway.mjs
```

| Fixture | Elements | Expected bounds | Violations | Median latency |
| --- | ---: | ---: | ---: | ---: |
| `small-landing.html` | 123 | 0 | 0 | 3.5 ms |
| `medium-violations.html` | 52 | 12–30 | 15 | 4.1 ms |
| `large-table.html` | 2856 | 0 | 0 | 9.8 ms |
| `modern-shadow-dom.html` | 31 | 3–15 | 3 | 2.1 ms |
| `contrast-and-layout.html` | 50 | 4–12 (browser) | 0 | 2.1 ms |
| **Median** | - | - | - | **3.5 ms** |

`contrast-and-layout.html` requires a live browser (`puppeteer-core` and Chrome or Chromium) to evaluate computed layout and contrast bounds. See [`benchmarks/README.md`](benchmarks/README.md) for the runner contract.

## Testing

Run the unit, integration, and conformance test suites:

```sh
cargo test
```

Generate local API documentation with `cargo doc --no-deps --open`.

## Documentation

- [API Documentation (docs.rs)](https://docs.rs/clearway) — Rust crate reference
- [CLI Reference & CI Integration](docs/cli.md) — flags, exit codes, structured formats, SARIF, and GitHub Code Scanning
- [Live Browsers & WebAssembly](docs/browser-and-wasm.md) — Playwright, Puppeteer, CDP snapshots, and `clearway-wasm`
- [Rust Examples](examples/) — `basic.rs`, `browser_ir.rs`, and `batch_scan.rs`
- [Benchmarks](benchmarks/README.md) — fixtures, runner protocol, and reproduction steps

## License

Dual-licensed under MIT (`LICENSE-MIT`) or Apache-2.0 (`LICENSE-APACHE`), at your option.
