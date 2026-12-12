//! WAI-ARIA accessible name rules (`aria-*-name`).

use crate::accname::accessible_name;
use crate::aria::explicit_role;
use crate::ir::Document;
use crate::rule::{AuditOptions, Impact, RuleEntry, RuleMeta, Violation};

fn check_role_names(
    meta: &RuleMeta,
    doc: &Document,
    roles: &[&str],
    skip_tags: &[&str],
    skip_native_button: bool,
    out: &mut Vec<Violation>,
) {
    for el in doc.elements() {
        if !doc.is_in_accessibility_tree(el.id) || skip_tags.contains(&el.tag.as_str()) {
            continue;
        }
        let Some(role) = explicit_role(el) else {
            continue;
        };
        if !roles.contains(&role) || (skip_native_button && el.tag == "button" && role == "button")
        {
            continue;
        }
        if accessible_name(doc, el.id).is_empty() {
            out.push(Violation::from_node(meta, doc, el.id));
        }
    }
}

macro_rules! aria_name_rule {
    (
        $const_name:ident,
        $fn_name:ident,
        id: $id:literal,
        wcag: $wcag:literal,
        tags: $tags:expr,
        help: $help:literal,
        desc: $desc:literal,
        docs: $docs:expr,
        roles: $roles:expr,
        skip_tags: $skip_tags:expr,
        skip_native_button: $skip_btn:expr $(,)?
    ) => {
        pub const $const_name: RuleEntry = RuleEntry {
            meta: RuleMeta {
                id: $id,
                impact: Impact::Serious,
                wcag: $wcag,
                tags: $tags,
                enabled_by_default: true,
                needs_review: false,
                help: $help,
                description: $desc,
                docs_url: $docs,
            },
            run: $fn_name,
        };

        fn $fn_name(doc: &Document, _options: &AuditOptions, out: &mut Vec<Violation>) {
            check_role_names(&$const_name.meta, doc, $roles, $skip_tags, $skip_btn, out);
        }
    };
}

const NAME_ROLE_VALUE_DOCS: &str =
    "https://www.w3.org/WAI/WCAG22/Understanding/name-role-value.html";
const NON_TEXT_DOCS: &str = "https://www.w3.org/WAI/WCAG22/Understanding/non-text-content.html";

aria_name_rule!(
    ARIA_COMMAND_NAME, run_aria_command_name,
    id: "aria-command-name", wcag: "4.1.2 (A)",
    tags: &["cat.aria", "wcag2a", "wcag412", "ACT"],
    help: "ARIA commands must have an accessible name",
    desc: "Ensure every ARIA button, link and menuitem has an accessible name",
    docs: NAME_ROLE_VALUE_DOCS,
    roles: &["button", "link", "menuitem"], skip_tags: &[], skip_native_button: true,
);

aria_name_rule!(
    ARIA_DIALOG_NAME, run_aria_dialog_name,
    id: "aria-dialog-name", wcag: "Best Practice",
    tags: &["cat.aria", "best-practice"],
    help: "ARIA dialog and alertdialog nodes should have an accessible name",
    desc: "Ensure every ARIA dialog and alertdialog node has an accessible name",
    docs: "https://www.w3.org/TR/wai-aria-1.2/#dialog",
    roles: &["dialog", "alertdialog"], skip_tags: &[], skip_native_button: false,
);

aria_name_rule!(
    ARIA_INPUT_FIELD_NAME, run_aria_input_field_name,
    id: "aria-input-field-name", wcag: "4.1.2 (A)",
    tags: &["cat.aria", "wcag2a", "wcag412", "ACT"],
    help: "ARIA input fields must have an accessible name",
    desc: "Ensure every ARIA input field has an accessible name",
    docs: NAME_ROLE_VALUE_DOCS,
    roles: &["combobox", "listbox", "searchbox", "slider", "spinbutton", "textbox"],
    skip_tags: &["input", "select", "textarea"], skip_native_button: false,
);

aria_name_rule!(
    ARIA_METER_NAME, run_aria_meter_name,
    id: "aria-meter-name", wcag: "1.1.1 (A)",
    tags: &["cat.aria", "wcag2a", "wcag111"],
    help: "ARIA meter nodes must have an accessible name",
    desc: "Ensure every ARIA meter node has an accessible name",
    docs: NON_TEXT_DOCS,
    roles: &["meter"], skip_tags: &[], skip_native_button: false,
);

aria_name_rule!(
    ARIA_PROGRESSBAR_NAME, run_aria_progressbar_name,
    id: "aria-progressbar-name", wcag: "1.1.1 (A)",
    tags: &["cat.aria", "wcag2a", "wcag111"],
    help: "ARIA progressbar nodes must have an accessible name",
    desc: "Ensure every ARIA progressbar node has an accessible name",
    docs: NON_TEXT_DOCS,
    roles: &["progressbar"], skip_tags: &[], skip_native_button: false,
);

aria_name_rule!(
    ARIA_TAB_NAME, run_aria_tab_name,
    id: "aria-tab-name", wcag: "4.1.2 (A)",
    tags: &["cat.aria", "wcag2a", "wcag412", "ACT"],
    help: "ARIA tab nodes must have an accessible name",
    desc: "Ensure every ARIA tab node has an accessible name",
    docs: NAME_ROLE_VALUE_DOCS,
    roles: &["tab"], skip_tags: &[], skip_native_button: false,
);

aria_name_rule!(
    ARIA_TOGGLE_FIELD_NAME, run_aria_toggle_field_name,
    id: "aria-toggle-field-name", wcag: "4.1.2 (A)",
    tags: &["cat.aria", "wcag2a", "wcag412", "ACT"],
    help: "ARIA toggle fields must have an accessible name",
    desc: "Ensure every ARIA toggle field has an accessible name",
    docs: NAME_ROLE_VALUE_DOCS,
    roles: &["checkbox", "menuitemcheckbox", "menuitemradio", "radio", "switch"],
    skip_tags: &["input"], skip_native_button: false,
);

aria_name_rule!(
    ARIA_TOOLTIP_NAME, run_aria_tooltip_name,
    id: "aria-tooltip-name", wcag: "4.1.2 (A)",
    tags: &["cat.aria", "wcag2a", "wcag412"],
    help: "ARIA tooltip nodes must have an accessible name",
    desc: "Ensure every ARIA tooltip node has an accessible name",
    docs: NAME_ROLE_VALUE_DOCS,
    roles: &["tooltip"], skip_tags: &[], skip_native_button: false,
);

aria_name_rule!(
    ARIA_TREEITEM_NAME, run_aria_treeitem_name,
    id: "aria-treeitem-name", wcag: "Best Practice",
    tags: &["cat.aria", "best-practice"],
    help: "ARIA treeitem nodes should have an accessible name",
    desc: "Ensure every ARIA treeitem node has an accessible name",
    docs: "https://www.w3.org/TR/wai-aria-1.2/#treeitem",
    roles: &["treeitem"], skip_tags: &[], skip_native_button: false,
);
