#![forbid(unsafe_code)]

//! Thin CLI wrapper around the pure-Rust `clearway` accessibility engine.
//!
//! Uses `clap` and `squelch` for TTY-aware formatting (`toon`, `json`, `yaml`,
//! `md`, `jsonl`), field filtering, token pagination, and `--llms`/`--schema`
//! discovery, while preserving SARIF 2.1.0 output via `--sarif`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::hint::black_box;
use std::io::{self, Read};
use std::num::NonZeroUsize;
use std::process::ExitCode;
use std::time::Instant;

use clap::{Parser, ValueEnum};
use clearway::{
    AuditOptions, AuditReport, BUILTIN_RULES, ConformanceProfile, Document, RuleLevel, RuleMeta,
    audit_document, audit_html, to_sarif_json,
};
use serde::Serialize;
use squelch::{Squelch, SquelchArgs, SquelchError, maybe_handle_discovery_from_args};

/// Maximum input size accepted from a file or stdin (64 MiB).
const MAX_INPUT_BYTES: u64 = 64 * 1024 * 1024;

/// Conformance profile selector for CLI parsing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
enum ProfileArg {
    /// Default profile (flags placeholder-only inputs).
    #[default]
    Standard,
    /// W3C ACT profile (allows placeholder fallback on label).
    #[value(alias = "w3cact", alias = "w3c-act")]
    Act,
}

impl From<ProfileArg> for ConformanceProfile {
    fn from(value: ProfileArg) -> Self {
        match value {
            ProfileArg::Standard => Self::Standard,
            ProfileArg::Act => Self::W3cAct,
        }
    }
}

/// Fast, browser-agnostic, pure-Rust accessibility auditor for HTML5 and DOM IR snapshots.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Parser)]
#[command(
    name = "clearway",
    version,
    about = "Fast, browser-agnostic, pure-Rust accessibility auditor for HTML5 and DOM IR snapshots."
)]
struct Cli {
    #[command(flatten)]
    squelch: SquelchArgs,

    /// Path to an HTML file, Document IR JSON file, or '-' to read stdin.
    #[arg(value_name = "INPUT")]
    input: Option<String>,

    /// Parse input as serialized Document IR JSON instead of HTML.
    #[arg(long)]
    ir: bool,

    /// Emit SARIF 2.1.0 JSON for GitHub Code Scanning / PR annotations.
    #[arg(
        long,
        conflicts_with_all = [
            "format",
            "json",
            "markdown",
            "full_output",
            "filter_output",
            "token_count",
            "token_limit",
            "token_offset",
        ]
    )]
    sarif: bool,

    /// List all built-in accessibility rules and exit.
    #[arg(long)]
    rules: bool,

    /// Run only rules matching at least one comma-separated tag (e.g. wcag2a,wcag2aa).
    #[arg(long, value_name = "LIST", value_delimiter = ',')]
    tags: Option<Vec<String>>,

    /// Include rules that are disabled by default.
    #[arg(long)]
    all_rules: bool,

    /// Conformance profile: 'standard' or 'act'.
    #[arg(long, value_enum, default_value_t = ProfileArg::Standard, ignore_case = true)]
    profile: ProfileArg,

    /// Run N audit iterations and report timing (us/audit).
    #[arg(long, value_name = "N")]
    bench: Option<NonZeroUsize>,
}

/// Structured timing summary emitted by `--bench`.
#[derive(Debug, Serialize)]
struct BenchReport {
    mode: &'static str,
    iterations: usize,
    total_ms: f64,
    us_per_audit: f64,
    audits_per_sec: f64,
}

fn normalize_tags(raw: Option<Vec<String>>) -> Result<Option<Vec<String>>, SquelchError> {
    let Some(values) = raw else {
        return Ok(None);
    };
    let tags: Vec<String> = values
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect();
    if tags.is_empty() {
        return Err(SquelchError::invalid_input(
            "--tags requires at least one non-empty tag",
        ));
    }
    Ok(Some(tags))
}

fn read_bounded<R: Read>(reader: R, label: &str, max_bytes: u64) -> Result<String, SquelchError> {
    let mut bytes = Vec::new();
    reader
        .take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| SquelchError::io(format!("failed to read {label}: {e}")).with_exit_code(2))?;
    if (bytes.len() as u64) > max_bytes {
        return Err(SquelchError::invalid_input(format!(
            "{label} exceeds maximum input size of {max_bytes} bytes"
        ))
        .with_exit_code(2));
    }
    String::from_utf8(bytes).map_err(|e| {
        SquelchError::invalid_input(format!("{label} is not valid UTF-8: {e}")).with_exit_code(2)
    })
}

fn read_input(path: &str) -> Result<String, SquelchError> {
    if path == "-" {
        read_bounded(io::stdin().lock(), "stdin", MAX_INPUT_BYTES)
    } else {
        let file = File::open(path).map_err(|e| {
            SquelchError::io(format!("failed to read '{path}': {e}")).with_exit_code(2)
        })?;
        read_bounded(file, &format!("'{path}'"), MAX_INPUT_BYTES)
    }
}

#[allow(clippy::cast_precision_loss)]
fn run_bench(
    raw: &str,
    is_ir: bool,
    iterations: usize,
    options: &AuditOptions,
    io: &Squelch,
) -> ExitCode {
    let (mode, elapsed) = if is_ir {
        let doc: Document = match serde_json::from_str(raw) {
            Ok(d) => d,
            Err(e) => {
                return io.emit_error(&SquelchError::invalid_input(format!(
                    "invalid IR JSON: {e}"
                )));
            }
        };
        let _ = black_box(audit_document(black_box(&doc), options));
        let start = Instant::now();
        for _ in 0..iterations {
            let report = audit_document(black_box(&doc), options);
            black_box(report.summary.violations);
        }
        ("IR", start.elapsed())
    } else {
        let _ = black_box(audit_html(black_box(raw), options));
        let start = Instant::now();
        for _ in 0..iterations {
            let report = audit_html(black_box(raw), options);
            black_box(report.summary.violations);
        }
        ("HTML5 parse + audit", start.elapsed())
    };

    let total_ms = elapsed.as_secs_f64() * 1000.0;
    let us_per_audit = elapsed.as_secs_f64() * 1_000_000.0 / (iterations as f64);
    let audits_per_sec = if us_per_audit > 0.0 {
        1_000_000.0 / us_per_audit
    } else {
        0.0
    };

    let result = BenchReport {
        mode,
        iterations,
        total_ms,
        us_per_audit,
        audits_per_sec,
    };

    match io.emit(&result, format_bench_text) {
        Ok(code) => code,
        Err(err) => io.emit_error(&err),
    }
}

fn format_bench_text(result: &BenchReport) -> String {
    format!(
        "bench ({}): {} audits in {:.2} ms ({:.2} us/audit, {:.0} audits/sec)",
        result.mode, result.iterations, result.total_ms, result.us_per_audit, result.audits_per_sec,
    )
}

fn format_rules_text(rules: &[RuleMeta]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Built-in rules ({}):", rules.len());
    for rule in rules {
        let default_state = if rule.enabled_by_default { "on" } else { "off" };
        let _ = writeln!(
            out,
            "  {:<24} {:<22} [{:?}] [default:{default_state}] {} [tags: {}]",
            rule.id,
            rule.wcag,
            rule.impact,
            rule.help,
            rule.tags.join(", ")
        );
    }
    out
}

fn format_text_report(report: &AuditReport) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "clearway: {} violation(s), {} warning(s), {} incomplete across {} rules ({} elements checked)",
        report.summary.violations,
        report.summary.warnings,
        report.summary.incomplete,
        report.summary.rules_run,
        report.summary.nodes_checked
    );
    for v in &report.violations {
        let tag = match v.level {
            RuleLevel::Error => "ERROR",
            RuleLevel::Warn => "WARN ",
            RuleLevel::Off => "OFF  ",
        };
        let _ = writeln!(out, "  [{tag}] ({:?}) {} — {}", v.impact, v.rule_id, v.help);
        let _ = writeln!(out, "          selector: {}", v.selector);
        let _ = writeln!(out, "          detail:   {}", v.description);
        let _ = writeln!(out, "          snippet:  {}", v.html_snippet);
    }
    for v in &report.incomplete {
        let _ = writeln!(
            out,
            "  [REVIEW] ({:?}) {} — {}",
            v.impact, v.rule_id, v.help
        );
        let _ = writeln!(out, "           selector: {}", v.selector);
        let _ = writeln!(out, "           detail:   {}", v.description);
        let _ = writeln!(out, "           snippet:  {}", v.html_snippet);
    }
    out
}

fn main() -> ExitCode {
    match maybe_handle_discovery_from_args::<Cli>() {
        Ok(true) => return ExitCode::SUCCESS,
        Ok(false) => {}
        Err(err) => {
            let io = Squelch::new(&SquelchArgs::default(), "clearway");
            return io.emit_error(&err);
        }
    }

    let cli = Cli::parse();
    let io = Squelch::new(&cli.squelch, "clearway");

    if cli.rules {
        return match io.emit(&BUILTIN_RULES, |rules| format_rules_text(rules)) {
            Ok(code) => code,
            Err(err) => io.emit_error(&err),
        };
    }

    let tags = match normalize_tags(cli.tags) {
        Ok(t) => t,
        Err(err) => return io.emit_error(&err),
    };

    let Some(input_path) = cli.input else {
        let err = SquelchError::invalid_input("missing input path (use '-' for stdin or --rules)")
            .with_hint("Pass an HTML/IR file path, '-' for stdin, or '--rules' to list rules.")
            .with_cta("clearway --rules", "List all built-in accessibility rules");
        return io.emit_error(&err);
    };

    let raw = match read_input(&input_path) {
        Ok(s) => s,
        Err(err) => return io.emit_error(&err),
    };

    let options = AuditOptions {
        rules: BTreeMap::new(),
        tags,
        include_disabled: cli.all_rules,
        profile: cli.profile.into(),
    };

    if let Some(iterations) = cli.bench {
        return run_bench(&raw, cli.ir, iterations.get(), &options, &io);
    }

    let report = if cli.ir {
        let doc: Document = match serde_json::from_str(&raw) {
            Ok(d) => d,
            Err(e) => {
                return io.emit_error(&SquelchError::invalid_input(format!(
                    "invalid IR JSON: {e}"
                )));
            }
        };
        audit_document(&doc, &options)
    } else {
        audit_html(&raw, &options)
    };

    if cli.sarif {
        let target_uri = if input_path == "-" {
            "stdin"
        } else {
            input_path.as_str()
        };
        match to_sarif_json(&report, target_uri) {
            Ok(out) => println!("{out}"),
            Err(e) => {
                return io.emit_error(
                    &SquelchError::serialize(format!("failed to serialize SARIF report: {e}"))
                        .with_exit_code(2),
                );
            }
        }
    } else if let Err(err) = io.emit(&report, format_text_report) {
        return io.emit_error(&err);
    }

    if report.summary.violations > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use clap::Parser;
    use clearway::{AuditOptions, audit_html};
    use squelch::{Format, Squelch, SquelchArgs};

    use super::{Cli, ProfileArg, format_text_report, normalize_tags, read_bounded};

    #[test]
    fn read_bounded_enforces_size_limit() {
        let ok = read_bounded(Cursor::new("hello"), "test", 5);
        assert_eq!(ok.ok().as_deref(), Some("hello"));

        let too_big = read_bounded(Cursor::new("hello!"), "test", 5);
        assert!(too_big.is_err());
    }

    #[test]
    fn parses_existing_flags_and_stdin_positional() {
        let parsed = Cli::try_parse_from([
            "clearway",
            "-",
            "--ir",
            "--tags",
            "wcag2a,wcag2aa",
            "--all-rules",
            "--profile",
            "w3c-act",
            "--bench",
            "5",
            "--format",
            "toon",
        ]);
        assert!(parsed.is_ok());
        if let Ok(cli) = parsed {
            assert_eq!(cli.input.as_deref(), Some("-"));
            assert!(cli.ir);
            assert!(cli.all_rules);
            assert_eq!(cli.profile, ProfileArg::Act);
            assert_eq!(cli.bench.map(std::num::NonZeroUsize::get), Some(5));
            assert_eq!(cli.squelch.resolved_format(), Format::Toon);
            let tags = normalize_tags(cli.tags);
            assert_eq!(
                tags.ok().flatten(),
                Some(vec!["wcag2a".to_owned(), "wcag2aa".to_owned()])
            );
        }
    }

    #[test]
    fn rejects_zero_bench_and_conflicting_output_flags() {
        assert!(Cli::try_parse_from(["clearway", "-", "--bench", "0"]).is_err());
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--json"]).is_err());
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--markdown"]).is_err());
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--format", "toon"]).is_err());
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--full-output"]).is_err());
        assert!(
            Cli::try_parse_from(["clearway", "-", "--sarif", "--filter-output", "summary"])
                .is_err()
        );
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--token-count"]).is_err());
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--token-limit", "100"]).is_err());
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--token-offset", "10"]).is_err());
        assert!(normalize_tags(Some(vec!["  ".to_owned()])).is_err());
    }

    #[test]
    fn renders_audit_report_in_toon_json_markdown_and_human() {
        let html = r#"<!doctype html><html><head><title>Test</title></head><body><main><img src="a.png"></main></body></html>"#;
        let report = audit_html(html, &AuditOptions::default());

        let toon = Squelch::with_tty(&SquelchArgs::default(), "clearway", false)
            .render_to_string(&report, format_text_report);
        assert!(toon.is_ok());
        if let Ok(text) = toon {
            assert!(text.contains("image-alt"));
            assert!(text.contains("html-has-lang"));
        }

        let json_args = SquelchArgs {
            json: true,
            ..SquelchArgs::default()
        };
        let json = Squelch::with_tty(&json_args, "clearway", true)
            .render_to_string(&report, format_text_report);
        assert!(json.is_ok());
        if let Ok(text) = json {
            let parsed: Result<serde_json::Value, _> = serde_json::from_str(&text);
            assert!(parsed.is_ok());
        }

        let md_args = SquelchArgs {
            markdown: true,
            ..SquelchArgs::default()
        };
        let md = Squelch::with_tty(&md_args, "clearway", true)
            .render_to_string(&report, format_text_report);
        assert!(md.is_ok());
        if let Ok(text) = md {
            assert!(text.contains("image-alt"));
            assert!(text.contains("html-has-lang"));
        }

        let human = Squelch::with_tty(&SquelchArgs::default(), "clearway", true)
            .render_to_string(&report, format_text_report);
        assert!(human.is_ok());
        if let Ok(text) = human {
            assert!(text.starts_with("clearway:"));
            assert!(text.contains("image-alt"));
        }
    }
}
