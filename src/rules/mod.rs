//! Built-in WCAG 2.1 / 2.2 A & AA rule registry.

pub mod aria_names;
pub mod aria_rules;
pub mod computed;
pub mod document;
pub mod extensions;
pub mod forms;
pub mod landmarks;
pub mod media;
pub mod names;
pub mod structure;
pub mod tables;

use crate::rule::RuleEntry;

/// Single source of truth for all 106 built-in deterministic accessibility rules.
pub const RULES: &[RuleEntry] = &[
    // Document rules (12)
    document::DOCUMENT_TITLE,
    document::HTML_HAS_LANG,
    document::HTML_LANG_VALID,
    document::HTML_XML_LANG_MISMATCH,
    document::VALID_LANG,
    document::META_VIEWPORT,
    document::META_VIEWPORT_LARGE,
    document::META_REFRESH,
    document::META_REFRESH_NO_EXCEPTIONS,
    document::BYPASS,
    document::SKIP_LINK,
    document::AVOID_INLINE_SPACING,
    // Accessible name rules (15)
    names::IMAGE_ALT,
    names::BUTTON_NAME,
    names::INPUT_BUTTON_NAME,
    names::LINK_NAME,
    names::INPUT_IMAGE_ALT,
    names::AREA_ALT,
    names::FRAME_TITLE,
    names::FRAME_TITLE_UNIQUE,
    names::SVG_IMG_ALT,
    names::ROLE_IMG_ALT,
    names::OBJECT_ALT,
    names::SUMMARY_NAME,
    names::IMAGE_REDUNDANT_ALT,
    names::SERVER_SIDE_IMAGE_MAP,
    names::IDENTICAL_LINKS_SAME_PURPOSE,
    // Form labeling & interaction rules (7)
    forms::FORM_LABEL,
    forms::SELECT_NAME,
    forms::AUTOCOMPLETE_VALID,
    forms::FORM_FIELD_MULTIPLE_LABELS,
    forms::LABEL_CONTENT_NAME_MISMATCH,
    forms::LABEL_TITLE_ONLY,
    forms::ACCESSKEYS,
    // WAI-ARIA accessible name rules (9)
    aria_names::ARIA_COMMAND_NAME,
    aria_names::ARIA_DIALOG_NAME,
    aria_names::ARIA_INPUT_FIELD_NAME,
    aria_names::ARIA_METER_NAME,
    aria_names::ARIA_PROGRESSBAR_NAME,
    aria_names::ARIA_TAB_NAME,
    aria_names::ARIA_TOGGLE_FIELD_NAME,
    aria_names::ARIA_TOOLTIP_NAME,
    aria_names::ARIA_TREEITEM_NAME,
    // WAI-ARIA 1.2 structural & attribute rules (18)
    aria_rules::ARIA_ROLES,
    aria_rules::ARIA_VALID_ATTR,
    aria_rules::ARIA_REQUIRED_ATTR,
    aria_rules::ARIA_HIDDEN_FOCUS,
    aria_rules::DUPLICATE_ID_ARIA,
    aria_rules::ARIA_ALLOWED_ATTR,
    aria_rules::ARIA_ALLOWED_ROLE,
    aria_rules::ARIA_BRAILLE_EQUIVALENT,
    aria_rules::ARIA_CONDITIONAL_ATTR,
    aria_rules::ARIA_DEPRECATED_ROLE,
    aria_rules::ARIA_HIDDEN_BODY,
    aria_rules::ARIA_PROHIBITED_ATTR,
    aria_rules::ARIA_REQUIRED_CHILDREN,
    aria_rules::ARIA_REQUIRED_PARENT,
    aria_rules::ARIA_ROLEDESCRIPTION,
    aria_rules::ARIA_TEXT,
    aria_rules::ARIA_VALID_ATTR_VALUE,
    aria_rules::PRESENTATION_ROLE_CONFLICT,
    // Structure, list & keyboard rules (10)
    structure::HEADING_ORDER,
    structure::EMPTY_HEADING,
    structure::LANDMARK_ONE_MAIN,
    structure::PAGE_HAS_HEADING_ONE,
    structure::LIST_RULE,
    structure::LIST_ITEM,
    structure::DEFINITION_LIST,
    structure::DL_ITEM,
    structure::TAB_INDEX,
    structure::NESTED_INTERACTIVE,
    // Media rules (4)
    media::BLINK,
    media::MARQUEE,
    media::VIDEO_CAPTION,
    media::AUDIO_CAPTION,
    // Landmark & region rules (9)
    landmarks::LANDMARK_BANNER_IS_TOP_LEVEL,
    landmarks::LANDMARK_COMPLEMENTARY_IS_TOP_LEVEL,
    landmarks::LANDMARK_CONTENTINFO_IS_TOP_LEVEL,
    landmarks::LANDMARK_MAIN_IS_TOP_LEVEL,
    landmarks::LANDMARK_NO_DUPLICATE_BANNER,
    landmarks::LANDMARK_NO_DUPLICATE_CONTENTINFO,
    landmarks::LANDMARK_NO_DUPLICATE_MAIN,
    landmarks::LANDMARK_UNIQUE,
    landmarks::REGION,
    // Table rules (7)
    tables::EMPTY_TABLE_HEADER,
    tables::SCOPE_ATTR_VALID,
    tables::TABLE_DUPLICATE_NAME,
    tables::TABLE_FAKE_CAPTION,
    tables::TD_HAS_HEADER,
    tables::TD_HEADERS_ATTR,
    tables::TH_HAS_DATA_CELLS,
    // Computed style, layout & runtime rules (9)
    computed::COLOR_CONTRAST,
    computed::COLOR_CONTRAST_ENHANCED,
    computed::FOCUS_ORDER_SEMANTICS,
    computed::FRAME_FOCUSABLE_CONTENT,
    computed::LINK_IN_TEXT_BLOCK,
    computed::NO_AUTOPLAY_AUDIO,
    computed::P_AS_HEADING,
    computed::SCROLLABLE_REGION_FOCUSABLE,
    computed::TARGET_SIZE,
    // Modular Clearway extension rules (6)
    extensions::ACCESSIBLE_AUTHENTICATION,
    extensions::POPOVER_TARGET_VALID,
    extensions::POINTER_EVENTS_FOCUSABLE,
    extensions::TEXT_CLIPPING_OVERFLOW,
    extensions::APCA_CONTRAST,
    extensions::PREFERS_REDUCED_MOTION,
];
