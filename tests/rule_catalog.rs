//! Built-in rule catalog integrity tests.

use std::collections::BTreeSet;

use clearway::RULES;

const KNOWN_PACK_TAGS: &[&str] = &[
    "wcag2a",
    "wcag2aa",
    "wcag21a",
    "wcag21aa",
    "wcag22aa",
    "wcag2aaa",
    "wcag2a-obsolete",
    "best-practice",
    "ACT",
    "experimental",
    "clearway",
    "wcag3-draft",
];

const ALLOWED_DOCS_PREFIXES: &[&str] = &[
    "https://www.w3.org/",
    "https://html.spec.whatwg.org/",
    "https://developer.mozilla.org/",
];

#[test]
fn builtin_rule_catalog_has_106_unique_consistent_rules() {
    assert_eq!(
        RULES.len(),
        106,
        "expected 106 built-in rules (100 core + 6 clearway extensions)"
    );

    let meta_ids: BTreeSet<&str> = RULES.iter().map(|r| r.meta.id).collect();
    assert_eq!(
        RULES.len(),
        meta_ids.len(),
        "RULES contains duplicate rule IDs"
    );

    let extension_count = RULES
        .iter()
        .filter(|r| r.meta.tags.contains(&"clearway"))
        .count();
    assert_eq!(
        extension_count, 6,
        "expected 6 modular clearway extension rules"
    );
}

#[test]
fn builtin_rules_have_valid_metadata_docs_and_pack_tags() {
    let known_packs: BTreeSet<&str> = KNOWN_PACK_TAGS.iter().copied().collect();

    for entry in RULES {
        let rule = &entry.meta;
        assert!(!rule.id.trim().is_empty(), "rule ID must not be empty");
        assert!(
            !rule.help.trim().is_empty(),
            "rule `{}` must have non-empty help text",
            rule.id
        );
        assert!(
            !rule.description.trim().is_empty(),
            "rule `{}` must have non-empty description text",
            rule.id
        );
        assert!(
            ALLOWED_DOCS_PREFIXES
                .iter()
                .any(|prefix| rule.docs_url.starts_with(prefix)),
            "rule `{}` has non-standard docs_url: {}",
            rule.id,
            rule.docs_url
        );
        assert!(
            rule.tags.iter().any(|tag| known_packs.contains(tag)),
            "rule `{}` must carry at least one recognized pack tag (found: {:?})",
            rule.id,
            rule.tags
        );
    }
}
