use rune::Icon;

use crate::domain::analysis::MoveCategory;

pub static BRAND_MARK: Icon = Icon {
    name: "brand-mark",
    view: 45.0,
    body: r#"<path d="M20.9 5.2h3.2v1.9h3.4v3h-3.4V14.6h-3.2v-4.5h-3.4v-3h3.4z" fill="currentColor"/><path d="M22.5 25s4.5-7.5 3-10.5c0 0-1-2.5-3-2.5s-3 2.5-3 2.5c-1.5 3 3 10.5 3 10.5" fill="currentColor"/><path d="M11.5 37c5.5 3.5 15.5 3.5 21 0v-7s9-4.5 6-10.5c-4-6.5-13.5-3.5-16 4V27v-3.5c-3.5-7.5-13-10.5-16-4-3 6 5 10 5 10z" fill="currentColor"/>"#,
};

pub static LIBRARY: Icon = Icon {
    name: "library",
    view: 24.0,
    body: r#"<path d="m16 6 4 14M12 6v14M8 8v12M4 4v16" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SWORDS: Icon = Icon {
    name: "swords",
    view: 24.0,
    body: r#"<polyline points="14.5 17.5 3 6 3 3 6 3 17.5 14.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="13" x2="19" y1="19" y2="13" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="16" x2="20" y1="16" y2="20" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="19" x2="21" y1="21" y2="19" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><polyline points="14.5 6.5 18 3 21 3 21 6 17.5 9.5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="5" x2="9" y1="14" y2="18" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="7" x2="4" y1="17" y2="20" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="3" x2="5" y1="19" y2="21" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHART_PIE: Icon = Icon {
    name: "chart-pie",
    view: 24.0,
    body: r#"<path d="M21 12c.552 0 1.005-.449.95-.998a10 10 0 0 0-8.953-8.951c-.55-.055-.998.398-.998.95v8a1 1 0 0 0 1 1z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M21.21 15.89A10 10 0 1 1 8 2.83" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static USER: Icon = Icon {
    name: "user",
    view: 24.0,
    body: r#"<path d="M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="7" r="4" stroke="currentColor" stroke-width="1.75"/>"#,
};

pub static SETTINGS: Icon = Icon {
    name: "settings",
    view: 24.0,
    body: r#"<path d="M20 7h-9M14 17H5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><circle cx="17" cy="17" r="3" stroke="currentColor" stroke-width="1.75"/><circle cx="7" cy="7" r="3" stroke="currentColor" stroke-width="1.75"/>"#,
};

pub static CHEVRON_LEFT: Icon = Icon {
    name: "chevron-left",
    view: 24.0,
    body: r#"<path d="m15 18-6-6 6-6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHEVRON_RIGHT: Icon = Icon {
    name: "chevron-right",
    view: 24.0,
    body: r#"<path d="m9 18 6-6-6-6" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHEVRONS_LEFT: Icon = Icon {
    name: "chevrons-left",
    view: 24.0,
    body: r#"<path d="m11 17-5-5 5-5M18 17l-5-5 5-5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHEVRONS_RIGHT: Icon = Icon {
    name: "chevrons-right",
    view: 24.0,
    body: r#"<path d="m6 17 5-5-5-5M13 17l5-5-5-5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static IMPORT: Icon = Icon {
    name: "import",
    view: 24.0,
    body: r#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M14 2v4a2 2 0 0 0 2 2h4M12 18v-6M9 15l3 3 3-3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static EXPORT: Icon = Icon {
    name: "export",
    view: 24.0,
    body: r#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M14 2v4a2 2 0 0 0 2 2h4M12 12v6M15 15l-3-3-3 3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static REFRESH: Icon = Icon {
    name: "refresh",
    view: 24.0,
    body: r#"<path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M21 3v5h-5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static ANALYZE: Icon = Icon {
    name: "analyze",
    view: 24.0,
    body: r#"<path d="M3 3v16a2 2 0 0 0 2 2h16" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M7 16v-3M11 16V9M15 16v-5M19 16V5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SYNC: Icon = Icon {
    name: "sync",
    view: 24.0,
    body: r#"<path d="M12 13v8l-4-4M12 21l4-4" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M4.393 15.269A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 2.436 8.284" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static DOWNLOAD: Icon = Icon {
    name: "download",
    view: 24.0,
    body: r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CPU: Icon = Icon {
    name: "cpu",
    view: 24.0,
    body: r#"<rect width="16" height="16" x="4" y="4" rx="2" stroke="currentColor" stroke-width="1.75"/><rect width="6" height="6" x="9" y="9" rx="1" stroke="currentColor" stroke-width="1.75"/><path d="M15 2v2M15 20v2M2 15h2M2 9h2M20 15h2M20 9h2M9 2v2M9 20v2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static STAR: Icon = Icon {
    name: "star",
    view: 24.0,
    body: r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static STAR_FILLED: Icon = Icon {
    name: "star-filled",
    view: 24.0,
    body: r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" fill="currentColor" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static TRASH: Icon = Icon {
    name: "trash",
    view: 24.0,
    body: r#"<path d="M3 6h18M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static PLUS: Icon = Icon {
    name: "plus",
    view: 24.0,
    body: r#"<path d="M5 12h14M12 5v14" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CLOSE: Icon = Icon {
    name: "close",
    view: 24.0,
    body: r#"<path d="M18 6 6 18M6 6l12 12" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static CHECK: Icon = Icon {
    name: "check",
    view: 24.0,
    body: r#"<path d="M20 6 9 17l-5-5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static PAUSE: Icon = Icon {
    name: "pause",
    view: 24.0,
    body: r#"<rect x="14" y="4" width="4" height="16" rx="1" stroke="currentColor" stroke-width="1.75"/><rect x="6" y="4" width="4" height="16" rx="1" stroke="currentColor" stroke-width="1.75"/>"#,
};

pub static PLAY: Icon = Icon {
    name: "play",
    view: 24.0,
    body: r#"<polygon points="6 3 20 12 6 21 6 3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static FLIP: Icon = Icon {
    name: "flip",
    view: 24.0,
    body: r#"<path d="m21 16-4 4-4-4M17 20V4M3 8l4-4 4 4M7 4v16" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static BOARD: Icon = Icon {
    name: "board",
    view: 24.0,
    body: r#"<rect width="18" height="18" x="3" y="3" rx="2" stroke="currentColor" stroke-width="1.75"/><path d="M3 9h18M3 15h18M9 3v18M15 3v18" stroke="currentColor" stroke-width="1.75"/>"#,
};

pub static ARROWS: Icon = Icon {
    name: "arrows",
    view: 24.0,
    body: r#"<path d="M13 5h6v6M19 5 5 19" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static ACTIVITY: Icon = Icon {
    name: "activity",
    view: 24.0,
    body: r#"<path d="M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static EXPAND: Icon = Icon {
    name: "expand",
    view: 24.0,
    body: r#"<polyline points="15 3 21 3 21 9" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><polyline points="9 21 3 21 3 15" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="21" x2="14" y1="3" y2="10" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><line x1="3" x2="10" y1="21" y2="14" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static SHRINK: Icon = Icon {
    name: "shrink",
    view: 24.0,
    body: r#"<polyline points="4 14 10 14 10 20" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><polyline points="20 10 14 10 14 4" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><line x1="14" x2="21" y1="10" y2="3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><line x1="3" x2="10" y1="21" y2="14" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static TARGET: Icon = Icon {
    name: "target",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="10" stroke="currentColor" stroke-width="1.75"/><circle cx="12" cy="12" r="6" stroke="currentColor" stroke-width="1.75"/><circle cx="12" cy="12" r="2" stroke="currentColor" stroke-width="1.75"/>"#,
};

pub static INFO: Icon = Icon {
    name: "info",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="10" stroke="currentColor" stroke-width="1.75"/><path d="M12 16v-4M12 8h.01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static ALERT: Icon = Icon {
    name: "alert",
    view: 24.0,
    body: r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M12 9v4M12 17h.01" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static EYE: Icon = Icon {
    name: "eye",
    view: 24.0,
    body: r#"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" stroke="currentColor" stroke-width="1.75"/><circle cx="12" cy="12" r="3" stroke="currentColor" stroke-width="1.75"/>"#,
};

pub static RETRY: Icon = Icon {
    name: "retry",
    view: 24.0,
    body: r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M3 3v5h5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static COPY: Icon = Icon {
    name: "copy",
    view: 24.0,
    body: r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2" stroke="currentColor" stroke-width="1.75"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

pub static SEARCH: Icon = Icon {
    name: "search",
    view: 24.0,
    body: r#"<circle cx="11" cy="11" r="8" stroke="currentColor" stroke-width="1.75"/><path d="m21 21-4.3-4.3" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#,
};

// ---------- Move Category Glyphs (24x24 box) ----------

static CAT_BRILLIANT: Icon = Icon {
    name: "cat-brilliant",
    view: 24.0,
    body: r#"<path d="M8.4 4.4v9.4M15.6 4.4v9.4M8.4 19.3h.01M15.6 19.3h.01" stroke="currentColor" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_GREAT: Icon = Icon {
    name: "cat-great",
    view: 24.0,
    body: r#"<path d="M12 4.4v9.4M12 19.3h.01" stroke="currentColor" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_BEST: Icon = Icon {
    name: "cat-best",
    view: 24.0,
    body: r#"<path d="M12 2.7l2.9 5.9 6.5.9-4.7 4.6 1.1 6.5L12 17.5l-5.8 3.1 1.1-6.5-4.7-4.6 6.5-.9z" fill="currentColor"/>"#,
};
static CAT_EXCELLENT: Icon = Icon {
    name: "cat-excellent",
    view: 24.0,
    body: r#"<path d="M3.3 9.6h2.7v10.8H3.3z" fill="currentColor"/><path d="M8.3 20.4h9.1a2 2 0 0 0 1.94-1.5l1.5-5.9a2 2 0 0 0-1.94-2.5h-4.9l.62-3.2a2.6 2.6 0 0 0-2.56-3.1 1.6 1.6 0 0 0-1.46.9L7.7 9.9a2 2 0 0 0-.2.85v7.85a1.8 1.8 0 0 0 .8 1.8z" fill="currentColor"/>"#,
};
static CAT_GOOD: Icon = Icon {
    name: "cat-good",
    view: 24.0,
    body: r#"<path d="M20 6.4 9.4 17 4 11.6" stroke="currentColor" stroke-width="3.0" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_BOOK: Icon = Icon {
    name: "cat-book",
    view: 24.0,
    body: r#"<path d="M12 7.3v13.4M3 17.9a1 1 0 0 1-1-1V4.6a1 1 0 0 1 1-1h4.6a4.2 4.2 0 0 1 4.4 4.2 4.2 4.2 0 0 1 4.4-4.2H21a1 1 0 0 1 1 1v12.3a1 1 0 0 1-1 1h-5.6a3.4 3.4 0 0 0-3.4 3.4 3.4 3.4 0 0 0-3.4-3.4z" stroke="currentColor" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_INACCURACY: Icon = Icon {
    name: "cat-inaccuracy",
    view: 24.0,
    body: r#"<path d="M3.6 8.8a3.1 3.1 0 1 1 4.6 2.7c-.9.6-1.4 1.2-1.4 2.3M6.1 17.1h.01M15.4 6.5v6.9M15.4 17.1h.01" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_MISTAKE: Icon = Icon {
    name: "cat-mistake",
    view: 24.0,
    body: r#"<path d="M7.2 8.9a4.8 4.8 0 1 1 7.2 4.2c-1.4.9-2.4 1.9-2.4 3.6M12 19.9h.01" stroke="currentColor" stroke-width="2.7" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_MISS: Icon = Icon {
    name: "cat-miss",
    view: 24.0,
    body: r#"<path d="M6.9 6.9l10.2 10.2M17.1 6.9L6.9 17.1" stroke="currentColor" stroke-width="3.0" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_BLUNDER: Icon = Icon {
    name: "cat-blunder",
    view: 24.0,
    body: r#"<path d="M2.9 8.7a3 3 0 1 1 4.4 2.6c-.85.6-1.35 1.15-1.35 2.2M5.2 17h.01M13 8.7a3 3 0 1 1 4.4 2.6c-.85.6-1.35 1.15-1.35 2.2M15.3 17h.01" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
};
static CAT_FORCED: Icon = Icon {
    name: "cat-forced",
    view: 24.0,
    body: r#"<path d="M3.6 12h10.8M10.6 7.2 15.4 12l-4.8 4.8M19.2 5.4v13.2" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static ARROW_LEFT: Icon = Icon {
    name: "arrow-left",
    view: 24.0,
    body: r#"<path d="m12 19-7-7 7-7M19 12H5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static SQUARE_STOP: Icon = Icon {
    name: "square-stop",
    view: 24.0,
    body: r#"<rect width="12" height="12" x="6" y="6" rx="2" fill="currentColor" stroke="currentColor" stroke-width="1.5"/>"#,
};

pub static SPARKLES: Icon = Icon {
    name: "sparkles",
    view: 24.0,
    body: r#"<path d="m12 3-1.912 5.813a2 2 0 0 1-1.275 1.275L3 12l5.813 1.912a2 2 0 0 1 1.275 1.275L12 21l1.912-5.813a2 2 0 0 1 1.275-1.275L21 12l-5.813-1.912a2 2 0 0 1-1.275-1.275L12 3Z" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static UNDO_2: Icon = Icon {
    name: "undo-2",
    view: 24.0,
    body: r#"<path d="M9 14 4 9l5-5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5 5.5 5.5 0 0 1-5.5 5.5H11" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static REDO_2: Icon = Icon {
    name: "redo-2",
    view: 24.0,
    body: r#"<path d="m15 14 5-5-5-5" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5 5.5 5.5 0 0 0 9.5 20H13" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub static PANEL_LEFT: Icon = Icon {
    name: "panel-left",
    view: 24.0,
    body: r#"<rect width="18" height="18" x="3" y="3" rx="2" stroke="currentColor" stroke-width="1.75"/><path d="M9 3v18" stroke="currentColor" stroke-width="1.75"/>"#,
};

pub use self::{
    ANALYZE as BAR_CHART_3, BOARD as COMPASS, CHEVRONS_LEFT as CHEVRON_FIRST,
    CHEVRONS_RIGHT as CHEVRON_LAST, CLOSE as X, COPY as CLIPBOARD, EXPAND as MAXIMIZE_2,
    EXPORT as UPLOAD, FLIP as REPEAT_FLIP, REFRESH as REFRESH_CW, SHRINK as MINIMIZE_2,
    TRASH as TRASH_2,
};

pub fn el(icon: &'static Icon, size: f32, color: rune::Color) -> rune::El {
    rune::icon(icon, size).color(color)
}

pub fn category_icon(cat: MoveCategory) -> &'static Icon {
    match cat {
        MoveCategory::Brilliant => &CAT_BRILLIANT,
        MoveCategory::Great => &CAT_GREAT,
        MoveCategory::Best => &CAT_BEST,
        MoveCategory::Excellent => &CAT_EXCELLENT,
        MoveCategory::Good => &CAT_GOOD,
        MoveCategory::Book => &CAT_BOOK,
        MoveCategory::Inaccuracy => &CAT_INACCURACY,
        MoveCategory::Mistake => &CAT_MISTAKE,
        MoveCategory::Miss => &CAT_MISS,
        MoveCategory::Blunder => &CAT_BLUNDER,
        MoveCategory::Forced => &CAT_FORCED,
    }
}
