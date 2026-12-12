//! Modular Clearway extension rules for modern web accessibility checks.
//!
//! Covers WCAG 2.2 authentication, WCAG 3.0 APCA contrast, modern HTML popover
//! validation, pointer-events traps, text-clipping overflow, and
//! `prefers-reduced-motion`. All rules in this module carry the `"clearway"` tag.

use crate::accname::collect_raw_text;
use crate::aria::is_sequentially_focusable;
use crate::ir::{Document, NodeId};
use crate::rule::{AuditOptions, Impact, RuleEntry, RuleMeta, Violation};
use crate::rules::computed::{
    ContrastMetric, evaluate_contrast, is_node_or_ancestor_disabled, is_visually_hidden,
};

// ---------------------------------------------------------------------------
// 1. accessible-authentication
// ---------------------------------------------------------------------------

pub const ACCESSIBLE_AUTHENTICATION: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "accessible-authentication",
        impact: Impact::Serious,
        wcag: "3.3.8 (AA)",
        tags: &["cat.forms", "wcag22aa", "wcag338", "clearway"],
        enabled_by_default: true,
        needs_review: false,
        help: "Password inputs must not block paste",
        description: "Ensure <input type=\"password\"> elements do not block pasting via onpaste handlers so password managers and users with cognitive disabilities can sign in.",
        docs_url: "https://www.w3.org/WAI/WCAG22/Understanding/accessible-authentication-minimum.html",
    },
    run: run_accessible_authentication,
};

fn handler_blocks_paste(handler: &str) -> bool {
    let lower = handler.to_ascii_lowercase();
    if lower.contains("preventdefault") {
        return true;
    }
    let mut rest = lower.as_str();
    while let Some(pos) = rest.find("return") {
        let after = &rest[pos + "return".len()..];
        let trimmed = after.trim_start();
        if let Some(after_false) = trimmed.strip_prefix("false") {
            let next_ok = after_false
                .chars()
                .next()
                .is_none_or(|ch| !ch.is_ascii_alphanumeric() && ch != '_');
            if next_ok {
                return true;
            }
        }
        rest = after;
    }
    false
}

fn run_accessible_authentication(
    doc: &Document,
    _options: &AuditOptions,
    out: &mut Vec<Violation>,
) {
    for el in doc.elements() {
        if !doc.is_in_accessibility_tree(el.id) || el.tag != "input" {
            continue;
        }
        let is_password = el
            .attr("type")
            .is_some_and(|t| t.trim().eq_ignore_ascii_case("password"));
        if !is_password {
            continue;
        }
        if let Some(onpaste) = el.attr("onpaste")
            && handler_blocks_paste(onpaste)
        {
            out.push(Violation::with_detail(
                    &ACCESSIBLE_AUTHENTICATION.meta,
                    doc,
                    el.id,
                    "Password input blocks paste via onpaste handler, failing WCAG 2.2 Accessible Authentication.",
                ));
        }
    }
}

/// Strips `/* ... */` CSS block comments while preserving remaining text.
fn strip_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        if let Some(end) = after_open.find("*/") {
            rest = &after_open[end + 2..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

// ---------------------------------------------------------------------------
// 2. popover-target-valid
// ---------------------------------------------------------------------------

pub const POPOVER_TARGET_VALID: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "popover-target-valid",
        impact: Impact::Serious,
        wcag: "Best Practice",
        tags: &["cat.semantics", "best-practice", "clearway"],
        enabled_by_default: true,
        needs_review: false,
        help: "popovertarget must reference an existing element with a popover attribute",
        description: "Ensure elements with popovertarget reference an existing DOM element that declares the popover attribute.",
        docs_url: "https://html.spec.whatwg.org/multipage/popover.html#attr-popovertarget",
    },
    run: run_popover_target_valid,
};

fn run_popover_target_valid(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    for el in doc.elements() {
        if !doc.is_in_accessibility_tree(el.id) {
            continue;
        }
        let Some(raw_target) = el.attr("popovertarget") else {
            continue;
        };
        let target_id = raw_target.trim();
        match doc.find_by_id(target_id) {
            None => {
                out.push(Violation::with_detail(
                        &POPOVER_TARGET_VALID.meta,
                        doc,
                        el.id,
                        format!(
                            "popovertarget references \"#{target_id}\", which does not exist in the document."
                        ),
                    ));
            }
            Some(tid) => {
                if doc.node(tid).is_some_and(|n| !n.has_attr("popover")) {
                    out.push(Violation::with_detail(
                            &POPOVER_TARGET_VALID.meta,
                            doc,
                            el.id,
                            format!(
                                "popovertarget references \"#{target_id}\", which does not have a popover attribute."
                            ),
                        ));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 4. pointer-events-focusable
// ---------------------------------------------------------------------------

pub const POINTER_EVENTS_FOCUSABLE: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "pointer-events-focusable",
        impact: Impact::Moderate,
        wcag: "Best Practice",
        tags: &["cat.keyboard", "best-practice", "clearway"],
        enabled_by_default: true,
        needs_review: false,
        help: "Focusable elements must not have pointer-events: none",
        description: "Ensure keyboard-focusable interactive elements do not set pointer-events: none, which breaks pointer and touch activation.",
        docs_url: "https://www.w3.org/WAI/WCAG21/Understanding/concurrent-input-mechanisms.html",
    },
    run: run_pointer_events_focusable,
};

fn run_pointer_events_focusable(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    for el in doc.elements() {
        if !doc.is_in_accessibility_tree(el.id)
            || !is_sequentially_focusable(el)
            || is_node_or_ancestor_disabled(doc, el.id)
            || is_visually_hidden(doc, el.id)
        {
            continue;
        }
        let has_pointer_events_none = el
            .computed
            .as_ref()
            .and_then(|c| c.pointer_events.as_deref())
            .is_some_and(|pe| pe.trim().eq_ignore_ascii_case("none"));
        if has_pointer_events_none {
            out.push(Violation::with_detail(
                &POINTER_EVENTS_FOCUSABLE.meta,
                doc,
                el.id,
                format!(
                    "Focusable <{}> element has computed pointer-events: none.",
                    el.tag
                ),
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// 5. text-clipping-overflow
// ---------------------------------------------------------------------------

pub const TEXT_CLIPPING_OVERFLOW: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "text-clipping-overflow",
        impact: Impact::Moderate,
        wcag: "1.4.4 (AA)",
        tags: &["cat.text-alternatives", "wcag2aa", "wcag144", "clearway"],
        enabled_by_default: false,
        needs_review: false,
        help: "Text-bearing elements must not clip overflowing content vertically",
        description: "Ensure elements containing text do not clip vertical overflow with overflow-y: hidden when scrollHeight exceeds clientHeight.",
        docs_url: "https://www.w3.org/WAI/WCAG21/Understanding/resize-text.html",
    },
    run: run_text_clipping_overflow,
};

fn run_text_clipping_overflow(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    for el in doc.elements() {
        if !doc.is_in_accessibility_tree(el.id) {
            continue;
        }
        let Some(computed) = &el.computed else {
            continue;
        };
        let is_hidden_y = computed
            .overflow_y
            .as_deref()
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("hidden"));
        if !is_hidden_y {
            continue;
        }
        let (Some(scroll_h), Some(client_h)) = (computed.scroll_height, computed.client_height)
        else {
            continue;
        };
        if scroll_h > client_h + 2.0 && !collect_raw_text(doc, el.id).trim().is_empty() {
            out.push(Violation::with_detail(
                    &TEXT_CLIPPING_OVERFLOW.meta,
                    doc,
                    el.id,
                    format!(
                        "Element clips text vertically with overflow-y: hidden (scrollHeight {scroll_h:.0}px > clientHeight {client_h:.0}px)."
                    ),
                ));
        }
    }
}

// ---------------------------------------------------------------------------
// 5. apca-contrast
// ---------------------------------------------------------------------------

pub const APCA_CONTRAST: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "apca-contrast",
        impact: Impact::Serious,
        wcag: "WCAG 3.0 Draft (APCA)",
        tags: &["cat.color", "wcag3-draft", "clearway"],
        enabled_by_default: false,
        needs_review: false,
        help: "Text must meet WCAG 3.0 APCA perceptual lightness contrast thresholds",
        description: "Text must achieve at least |Lc| >= 60 for body text or |Lc| >= 45 for large text (>= 24px or >= 18.66px bold) using APCA-W3 0.0.98G-4g.",
        docs_url: "https://www.w3.org/TR/wcag-3.0/",
    },
    run: run_apca_contrast,
};

fn run_apca_contrast(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    evaluate_contrast(&APCA_CONTRAST.meta, doc, ContrastMetric::Apca, out);
}

// ---------------------------------------------------------------------------
// 8. prefers-reduced-motion
// ---------------------------------------------------------------------------

pub const PREFERS_REDUCED_MOTION: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "prefers-reduced-motion",
        impact: Impact::Minor,
        wcag: "2.3.3 (AAA)",
        tags: &[
            "cat.sensory-and-visual-cues",
            "wcag21aaa",
            "wcag233",
            "clearway",
        ],
        enabled_by_default: false,
        needs_review: false,
        help: "CSS animations should respect prefers-reduced-motion",
        description: "Ensure stylesheets declaring @keyframes or CSS animations include a @media (prefers-reduced-motion) query to reduce or disable motion.",
        docs_url: "https://www.w3.org/WAI/WCAG21/Understanding/animation-from-interactions.html",
    },
    run: run_prefers_reduced_motion,
};

fn css_has_reduced_motion_query(lower_css: &str) -> bool {
    let mut rest = lower_css;
    while let Some(pos) = rest.find("@media") {
        let after = &rest[pos + "@media".len()..];
        let cond_end = after.find('{').unwrap_or(after.len());
        if after[..cond_end].contains("prefers-reduced-motion") {
            return true;
        }
        rest = &after[cond_end..];
    }
    false
}

fn css_declares_animation(lower_css: &str) -> bool {
    if lower_css.contains("@keyframes") {
        return true;
    }
    let mut rest = lower_css;
    while let Some(pos) = rest.find("animation") {
        let before_ok = pos == 0
            || !lower_css.as_bytes()[lower_css.len() - rest.len() + pos - 1]
                .is_ascii_alphanumeric();
        let after = &rest[pos + "animation".len()..];
        let trimmed = after.trim_start();
        if before_ok && let Some(after_colon) = trimmed.strip_prefix(':') {
            let val_end = after_colon.find([';', '}']).unwrap_or(after_colon.len());
            let val = after_colon[..val_end]
                .split('!')
                .next()
                .map_or("", str::trim);
            if !val.is_empty() && val != "none" {
                return true;
            }
        }
        rest = after;
    }
    false
}

fn run_prefers_reduced_motion(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    let styles: Vec<(NodeId, String)> = doc
        .elements()
        .filter(|el| el.tag == "style")
        .map(|el| {
            let raw = collect_raw_text(doc, el.id);
            (el.id, strip_css_comments(&raw).to_ascii_lowercase())
        })
        .collect();

    if styles
        .iter()
        .any(|(_, css)| css_has_reduced_motion_query(css))
    {
        return;
    }

    for (style_id, css) in &styles {
        if css_declares_animation(css) {
            out.push(Violation::with_detail(
                    &PREFERS_REDUCED_MOTION.meta,
                    doc,
                    *style_id,
                    "Stylesheet declares CSS animations without a @media (prefers-reduced-motion) rule.",
                ));
        }
    }
}
