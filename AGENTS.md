# AGENTS.md

## Mission

`clearway` is a pure-Rust, browser-agnostic accessibility engine for HTML5 and DOM IR snapshots.

## Hard Boundaries

- Keep the library core synchronous with zero filesystem, network, or process I/O.
- Keep private domains, personal paths, and secrets out of code, tests, and docs. Use RFC 2606 domains (`example.com`).
- Keep `unsafe_code = "forbid"` and zero `.unwrap()` or `.expect()` in production code.

## Core Rules

- Emit deterministic rule IDs, selectors, and impact levels for every finding.
- Keep CLI output TTY-aware via `squelch` (styled TTY, TOON when piped, JSON with `--json`, SARIF with `--sarif`).

## Verification

Run `cargo test --all-features` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` with zero warnings.
