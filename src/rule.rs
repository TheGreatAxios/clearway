//! Rule entry, violation model, audit options, and report types.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ir::{Document, NodeId};

/// User-facing severity impact of an accessibility violation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Impact {
    Minor,
    Moderate,
    Serious,
    Critical,
}

/// Configurable enforcement level for a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleLevel {
    Off,
    Warn,
    #[default]
    Error,
}

/// Static metadata describing a built-in accessibility rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RuleMeta {
    pub id: &'static str,
    pub impact: Impact,
    pub wcag: &'static str,
    pub tags: &'static [&'static str],
    pub enabled_by_default: bool,
    pub needs_review: bool,
    pub help: &'static str,
    pub description: &'static str,
    pub docs_url: &'static str,
}

/// A registered accessibility rule pairing static metadata with its evaluator.
#[derive(Debug, Clone, Copy)]
pub struct RuleEntry {
    pub meta: RuleMeta,
    pub run: fn(&Document, &AuditOptions, &mut Vec<Violation>),
}

/// A single accessibility finding reported against a node in a [`Document`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Violation {
    pub rule_id: Cow<'static, str>,
    pub impact: Impact,
    pub level: RuleLevel,
    pub help: Cow<'static, str>,
    pub description: String,
    pub docs_url: Cow<'static, str>,
    pub selector: String,
    pub html_snippet: String,
    #[serde(skip)]
    pub is_incomplete: bool,
}

impl Violation {
    /// Constructs a [`Violation`] for `node_id` using the rule's default description.
    pub fn from_node(meta: &RuleMeta, doc: &Document, node_id: NodeId) -> Self {
        Self::with_detail(meta, doc, node_id, meta.description)
    }

    /// Constructs a [`Violation`] for `node_id` with a customized description.
    pub fn with_detail(
        meta: &RuleMeta,
        doc: &Document,
        node_id: NodeId,
        description: impl Into<String>,
    ) -> Self {
        Self {
            rule_id: Cow::Borrowed(meta.id),
            impact: meta.impact,
            level: RuleLevel::Error,
            help: Cow::Borrowed(meta.help),
            description: description.into(),
            docs_url: Cow::Borrowed(meta.docs_url),
            selector: doc.css_selector(node_id),
            html_snippet: doc.html_snippet(node_id),
            is_incomplete: false,
        }
    }

    /// Marks this finding as requiring manual/visual review (`incomplete`).
    #[must_use]
    pub const fn into_incomplete(mut self) -> Self {
        self.is_incomplete = true;
        self
    }
}

/// Options controlling which rules run and at what level (`off`, `warn`, `error`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditOptions {
    #[serde(default)]
    pub rules: BTreeMap<String, RuleLevel>,
    /// Optional tag filter (e.g. `["wcag2a", "wcag2aa"]`). When `Some`, only rules
    /// matching at least one requested tag are executed.
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    /// When `true`, also run rules with `enabled_by_default == false`.
    #[serde(default)]
    pub include_disabled: bool,
    /// When `true`, accept `placeholder` as a fallback accessible name on the
    /// `label` rule per W3C `AccName`.
    #[serde(default)]
    pub allow_placeholder_label: bool,
}

impl AuditOptions {
    /// Returns the configured [`RuleLevel`] override for `rule_id` (defaults to [`RuleLevel::Error`]).
    pub fn level_for(&self, rule_id: &str) -> RuleLevel {
        self.rules.get(rule_id).copied().unwrap_or(RuleLevel::Error)
    }

    /// Returns the effective [`RuleLevel`] for a rule given its metadata, tag
    /// filter, `include_disabled` setting, and per-rule overrides.
    pub fn effective_level(&self, meta: &RuleMeta) -> RuleLevel {
        let override_level = self.rules.get(meta.id).copied();
        if override_level == Some(RuleLevel::Off) {
            return RuleLevel::Off;
        }
        if !meta.enabled_by_default
            && !self.include_disabled
            && !matches!(override_level, Some(RuleLevel::Warn | RuleLevel::Error))
        {
            return RuleLevel::Off;
        }
        if let Some(filter) = &self.tags {
            let matches_tag = meta
                .tags
                .iter()
                .any(|tag| filter.iter().any(|wanted| tag.eq_ignore_ascii_case(wanted)));
            if !matches_tag {
                return RuleLevel::Off;
            }
        }
        override_level.unwrap_or(RuleLevel::Error)
    }
}

/// High-level summary counts for an [`AuditReport`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditSummary {
    pub violations: usize,
    pub warnings: usize,
    #[serde(default)]
    pub incomplete: usize,
    pub rules_run: usize,
    pub nodes_checked: usize,
}

/// Complete output of auditing a [`Document`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditReport {
    pub violations: Vec<Violation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub incomplete: Vec<Violation>,
    pub summary: AuditSummary,
}
