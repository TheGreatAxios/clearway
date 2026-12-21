#![forbid(unsafe_code)]

//! Thin CLI wrapper around the pure-Rust `clearway` accessibility engine.
//!
//! Uses `clap` and `squelch` for TTY-aware formatting (`toon` and `json`) and
//! `--llms`/`--schema` discovery, while preserving SARIF 2.1.0 output via `--sarif`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, Read};
use std::process::ExitCode;

use clap::Parser;
use clearway::{
    AuditOptions, AuditReport, Document, Impact, RULES, RuleLevel, RuleMeta, Violation,
    audit_document, audit_html, to_sarif_json,
};
use squelch::style::{Align, Badge, Bar, Card, Color, Palette, Style, Table};
use squelch::{Squelch, SquelchArgs, SquelchError};

/// Maximum input size accepted from a file or stdin (64 MiB).
const MAX_INPUT_BYTES: u64 = 64 * 1024 * 1024;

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
    #[arg(long, conflicts_with_all = ["format", "json"])]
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

    /// Accept placeholder as a fallback accessible name on the label rule.
    #[arg(long)]
    allow_placeholder_label: bool,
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

fn impact_badge(impact: Impact) -> String {
    let (label, fg, bg) = match impact {
        Impact::Critical => ("CRITICAL", Color::Ansi(15), Palette::ERROR),
        Impact::Serious => ("SERIOUS", Color::Ansi(15), Palette::ERROR),
        Impact::Moderate => ("MODERATE", Color::Ansi(0), Palette::WARN),
        Impact::Minor => ("MINOR", Color::Ansi(0), Palette::INFO),
    };
    Badge::new(label).fg(fg).bg(bg).render()
}

fn level_badge(level: RuleLevel) -> String {
    let (label, fg, bg) = match level {
        RuleLevel::Error => ("ERROR", Color::Ansi(15), Palette::ERROR),
        RuleLevel::Warn => ("WARN", Color::Ansi(0), Palette::WARN),
        RuleLevel::Off => ("OFF", Color::Ansi(15), Palette::MUTED),
    };
    Badge::new(label).fg(fg).bg(bg).render()
}

fn ratio_f64(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        return 1.0;
    }
    let num = f64::from(u32::try_from(numerator).unwrap_or(u32::MAX));
    let den = f64::from(u32::try_from(denominator).unwrap_or(u32::MAX));
    num / den
}

fn format_rules_text(rules: &[RuleMeta]) -> String {
    let muted = Style::new().fg(Palette::MUTED);
    let bold = Style::new().bold();
    let enabled_count = rules.iter().filter(|r| r.enabled_by_default).count();
    let optional_count = rules.len().saturating_sub(enabled_count);

    let card = Card::new("clearway rules")
        .line(format!(
            "{} built-in  {}  {} default on  {}  {} optional",
            bold.render(&rules.len().to_string()),
            muted.render("·"),
            Style::new()
                .fg(Palette::SUCCESS)
                .bold()
                .render(&enabled_count.to_string()),
            muted.render("·"),
            muted.render(&optional_count.to_string()),
        ))
        .render();

    let mut table = Table::new(["Rule", "WCAG", "Impact", "Default", "Help", "Tags"])
        .align_col(3, Align::Center);
    for rule in rules {
        let default_badge = if rule.enabled_by_default {
            Badge::new("ON")
                .fg(Color::Ansi(0))
                .bg(Palette::SUCCESS)
                .render()
        } else {
            Badge::new("OFF")
                .fg(Color::Ansi(15))
                .bg(Palette::MUTED)
                .render()
        };
        table = table.row([
            bold.render(rule.id),
            muted.render(rule.wcag),
            impact_badge(rule.impact),
            default_badge,
            rule.help.to_owned(),
            muted.render(&rule.tags.join(", ")),
        ]);
    }

    format!("{card}\n\n{}\n", table.render())
}

fn format_violation_detail(v: &Violation, muted: &Style) -> String {
    format!(
        "{}\n{} {}\n{} {}\n{} {}",
        v.help,
        muted.render("selector:"),
        v.selector,
        muted.render("detail:  "),
        v.description,
        muted.render("snippet: "),
        v.html_snippet,
    )
}

fn format_findings_table(
    violations: &[Violation],
    is_review: bool,
    bold: &Style,
    muted: &Style,
) -> String {
    let mut table = Table::new(["Level", "Impact", "Rule", "Details"]);
    let review_badge = Badge::new("REVIEW")
        .fg(Color::Ansi(0))
        .bg(Palette::INFO)
        .render();
    for v in violations {
        let badge = if is_review {
            review_badge.clone()
        } else {
            level_badge(v.level)
        };
        table = table.row([
            badge,
            impact_badge(v.impact),
            bold.render(&v.rule_id),
            format_violation_detail(v, muted),
        ]);
    }
    table.render()
}

fn format_text_report(report: &AuditReport) -> String {
    let muted = Style::new().fg(Palette::MUTED);
    let bold = Style::new().bold();

    let status_badge = if report.summary.violations > 0 {
        Badge::new("FAILED")
            .fg(Color::Ansi(15))
            .bg(Palette::ERROR)
            .render()
    } else if report.summary.warnings > 0 {
        Badge::new("WARN")
            .fg(Color::Ansi(0))
            .bg(Palette::WARN)
            .render()
    } else {
        Badge::new("PASSED")
            .fg(Color::Ansi(0))
            .bg(Palette::SUCCESS)
            .render()
    };

    let failing_rules: BTreeSet<&str> = report
        .violations
        .iter()
        .map(|v| v.rule_id.as_ref())
        .collect();
    let passed_rules = report
        .summary
        .rules_run
        .saturating_sub(failing_rules.len());
    let pass_ratio = ratio_f64(passed_rules, report.summary.rules_run);
    let pct = (pass_ratio * 100.0).round();
    let bar_fg = if report.summary.violations > 0 {
        Palette::ERROR
    } else if report.summary.warnings > 0 {
        Palette::WARN
    } else {
        Palette::SUCCESS
    };
    let bar = Bar::new(pass_ratio, 20).fill_fg(bar_fg).render();

    let card_border = if report.summary.violations > 0 {
        Palette::ERROR
    } else {
        Palette::BORDER
    };
    let sep = muted.render("·");
    let counts_line = format!(
        "{}  {sep}  {}  {sep}  {}",
        Style::new()
            .fg(Palette::ERROR)
            .bold()
            .render(&format!("{} violation(s)", report.summary.violations)),
        Style::new()
            .fg(Palette::WARN)
            .bold()
            .render(&format!("{} warning(s)", report.summary.warnings)),
        Style::new()
            .fg(Palette::INFO)
            .bold()
            .render(&format!("{} incomplete", report.summary.incomplete)),
    );
    let scope_line = muted.render(&format!(
        "{} rules run · {} elements checked",
        report.summary.rules_run, report.summary.nodes_checked
    ));

    let card = Card::new("clearway")
        .border_fg(card_border)
        .line(format!("{status_badge}  {bar}  {pct:.0}% rules clean"))
        .line(counts_line)
        .line(scope_line)
        .render();

    let mut out = String::new();
    let _ = writeln!(out, "{card}");

    if !report.violations.is_empty() {
        let _ = writeln!(out, "\n{}", bold.render("Findings"));
        let _ = writeln!(
            out,
            "{}",
            format_findings_table(&report.violations, false, &bold, &muted)
        );
    }

    if !report.incomplete.is_empty() {
        let _ = writeln!(
            out,
            "\n{}",
            Style::new()
                .fg(Palette::INFO)
                .bold()
                .render("Needs Review")
        );
        let _ = writeln!(
            out,
            "{}",
            format_findings_table(&report.incomplete, true, &bold, &muted)
        );
    }

    out
}

fn main() -> ExitCode {
    let cli = squelch::parse::<Cli>();
    let io = Squelch::new(&cli.squelch);

    if cli.rules {
        let rules: Vec<RuleMeta> = RULES.iter().map(|r| r.meta).collect();
        return match io.emit(&rules, |list| format_rules_text(list)) {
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
            .with_hint("Pass an HTML/IR file path, '-' for stdin, or '--rules' to list rules.");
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
        allow_placeholder_label: cli.allow_placeholder_label,
    };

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
    use clearway::{AuditOptions, RULES, RuleMeta, audit_html};
    use squelch::style::strip_ansi;
    use squelch::{Format, Squelch, SquelchArgs};

    use super::{Cli, format_rules_text, format_text_report, normalize_tags, read_bounded};

    #[test]
    fn read_bounded_enforces_size_limit() {
        let ok = read_bounded(Cursor::new("hello"), "test", 5);
        assert_eq!(ok.ok().as_deref(), Some("hello"));

        let too_big = read_bounded(Cursor::new("hello!"), "test", 5);
        assert!(too_big.is_err());
    }

    #[test]
    fn parses_flags_and_stdin_positional() {
        let parsed = Cli::try_parse_from([
            "clearway",
            "-",
            "--ir",
            "--tags",
            "wcag2a,wcag2aa",
            "--all-rules",
            "--allow-placeholder-label",
            "--format",
            "toon",
        ]);
        assert!(parsed.is_ok());
        if let Ok(cli) = parsed {
            assert_eq!(cli.input.as_deref(), Some("-"));
            assert!(cli.ir);
            assert!(cli.all_rules);
            assert!(cli.allow_placeholder_label);
            assert_eq!(cli.squelch.resolved_format(), Format::Toon);
            let tags = normalize_tags(cli.tags);
            assert_eq!(
                tags.ok().flatten(),
                Some(vec!["wcag2a".to_owned(), "wcag2aa".to_owned()])
            );
        }
    }

    #[test]
    fn rejects_conflicting_output_flags() {
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--json"]).is_err());
        assert!(Cli::try_parse_from(["clearway", "-", "--sarif", "--format", "toon"]).is_err());
        assert!(normalize_tags(Some(vec!["  ".to_owned()])).is_err());
    }

    #[test]
    fn renders_audit_report_in_toon_json_and_human() {
        let html = r#"<!doctype html><html><head><title>Test</title></head><body><main><img src="a.png"></main></body></html>"#;
        let report = audit_html(html, &AuditOptions::default());

        let toon = Squelch::with_tty(&SquelchArgs::default(), false)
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
        let json =
            Squelch::with_tty(&json_args, true).render_to_string(&report, format_text_report);
        assert!(json.is_ok());
        if let Ok(text) = json {
            let parsed: Result<serde_json::Value, _> = serde_json::from_str(&text);
            assert!(parsed.is_ok());
        }

        let human = Squelch::with_tty(&SquelchArgs::default(), true)
            .render_to_string(&report, format_text_report);
        assert!(human.is_ok());
        if let Ok(text) = human {
            let plain = strip_ansi(&text);
            assert!(plain.contains('╭'));
            assert!(plain.contains("clearway"));
            assert!(plain.contains("FAILED"));
            assert!(plain.contains("image-alt"));
        }

        let rules: Vec<RuleMeta> = RULES.iter().map(|r| r.meta).collect();
        let rules_text = strip_ansi(&format_rules_text(&rules));
        assert!(rules_text.contains('╭'));
        assert!(rules_text.contains("clearway rules"));
        assert!(rules_text.contains("image-alt"));
    }
}
