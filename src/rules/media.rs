//! Media and deprecated animation rules: `blink`, `marquee`, `video-caption`,
//! and `audio-caption`.

use crate::ir::{Document, Node};
use crate::rule::{AuditOptions, Impact, RuleEntry, RuleMeta, Violation};

fn has_captions_track(doc: &Document, media: &Node) -> bool {
    media.children.iter().any(|&cid| {
        doc.node(cid).is_some_and(|child| {
            child.tag == "track"
                && child
                    .attr("kind")
                    .is_some_and(|k| k.trim().eq_ignore_ascii_case("captions"))
        })
    })
}

pub const BLINK: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "blink",
        impact: Impact::Serious,
        wcag: "2.2.2 (A)",
        tags: &["cat.time-and-media", "wcag2a", "wcag222"],
        enabled_by_default: true,
        needs_review: false,
        help: "<blink> elements are deprecated and must not be used",
        description: "Remove deprecated <blink> elements, which cause distracting flashing content without user controls.",
        docs_url: "https://www.w3.org/WAI/WCAG21/Understanding/pause-stop-hide.html",
    },
    run: run_blink,
};

fn run_blink(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    for el in doc.elements() {
        if el.tag == "blink" && doc.is_rendered(el.id) {
            out.push(Violation::from_node(&BLINK.meta, doc, el.id));
        }
    }
}

pub const MARQUEE: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "marquee",
        impact: Impact::Serious,
        wcag: "2.2.2 (A)",
        tags: &["cat.parsing", "wcag2a", "wcag222"],
        enabled_by_default: true,
        needs_review: false,
        help: "<marquee> elements are deprecated and must not be used",
        description: "Remove deprecated <marquee> elements, which create moving content that cannot be paused or stopped.",
        docs_url: "https://www.w3.org/WAI/WCAG21/Understanding/pause-stop-hide.html",
    },
    run: run_marquee,
};

fn run_marquee(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    for el in doc.elements() {
        if el.tag == "marquee" && doc.is_rendered(el.id) {
            out.push(Violation::from_node(&MARQUEE.meta, doc, el.id));
        }
    }
}

pub const VIDEO_CAPTION: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "video-caption",
        impact: Impact::Critical,
        wcag: "1.2.2 (A)",
        tags: &["cat.text-alternatives", "wcag2a", "wcag122"],
        enabled_by_default: true,
        needs_review: true,
        help: "<video> elements must have captions",
        description: "Include a <track kind=\"captions\"> child inside every accessible <video> element.",
        docs_url: "https://www.w3.org/WAI/WCAG21/Understanding/captions-prerecorded.html",
    },
    run: run_video_caption,
};

fn run_video_caption(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    for el in doc.elements() {
        if el.tag == "video" && doc.is_in_accessibility_tree(el.id) && !has_captions_track(doc, el)
        {
            out.push(Violation::from_node(&VIDEO_CAPTION.meta, doc, el.id));
        }
    }
}

pub const AUDIO_CAPTION: RuleEntry = RuleEntry {
    meta: RuleMeta {
        id: "audio-caption",
        impact: Impact::Critical,
        wcag: "1.2.1 (A)",
        tags: &["cat.time-and-media", "wcag2a", "wcag121", "deprecated"],
        enabled_by_default: false,
        needs_review: true,
        help: "<audio> elements must have a captions track",
        description: "Include a <track kind=\"captions\"> child inside every accessible <audio> element.",
        docs_url: "https://www.w3.org/WAI/WCAG21/Understanding/audio-only-and-video-only-prerecorded.html",
    },
    run: run_audio_caption,
};

fn run_audio_caption(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
    for el in doc.elements() {
        if el.tag == "audio" && doc.is_in_accessibility_tree(el.id) && !has_captions_track(doc, el)
        {
            out.push(Violation::from_node(&AUDIO_CAPTION.meta, doc, el.id));
        }
    }
}
