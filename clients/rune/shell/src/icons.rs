use rune::Icon;

// 图形来自 appearance/icons/litheness/icon.js，和官方图标集是同一份路径。
pub static DOWN: Icon = Icon::svg(
    "iconDown",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"###,
);

pub static CLOUD: Icon = Icon::svg(
    "iconCloudSucc",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m17 15-5.5 5.5L9 18"/><path d="M5.516 16.07A7 7 0 1 1 15.71 8h1.79a4.5 4.5 0 0 1 3.501 7.327"/></svg>"###,
);

pub static CALENDAR: Icon = Icon::svg(
    "iconCalendarPlus",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M16 18h6"/><path d="M16 2v3"/><path d="M19 15v6"/><path d="M21 11.5V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8.3"/><path d="M3 9h18"/><path d="M8 2v3"/></svg>"###,
);

pub static CARDS: Icon = Icon::svg(
    "iconRiffCard",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/></svg>"###,
);

pub static BACK: Icon = Icon::svg(
    "iconBack",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m12 19-7-7 7-7"/><path d="M19 12H5"/></svg>"###,
);

pub static FORWARD: Icon = Icon::svg(
    "iconForward",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>"###,
);

pub static PLUGIN: Icon = Icon::svg(
    "iconPlugin",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M15.39 4.39a1 1 0 0 0 1.68-.474 2.5 2.5 0 1 1 3.014 3.015 1 1 0 0 0-.474 1.68l1.683 1.682a2.414 2.414 0 0 1 0 3.414L19.61 15.39a1 1 0 0 1-1.68-.474 2.5 2.5 0 1 0-3.014 3.015 1 1 0 0 1 .474 1.68l-1.683 1.682a2.414 2.414 0 0 1-3.414 0L8.61 19.61a1 1 0 0 0-1.68.474 2.5 2.5 0 1 1-3.014-3.015 1 1 0 0 0 .474-1.68l-1.683-1.682a2.414 2.414 0 0 1 0-3.414L4.39 8.61a1 1 0 0 1 1.68.474 2.5 2.5 0 1 0 3.014-3.015 1 1 0 0 1-.474-1.68l1.683-1.682a2.414 2.414 0 0 1 3.414 0z"/></svg>"###,
);

pub static TERMINAL: Icon = Icon::svg(
    "iconTerminal",
    r###"<svg viewBox="1 1 22 22" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m7 11 2-2-2-2"/><path d="M11 13h4"/><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/></svg>"###,
);

pub static SEARCH: Icon = Icon::svg(
    "iconSearch",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m21 21-4.34-4.34"/><circle cx="11" cy="11" r="8"/></svg>"###,
);

pub static LIGHT: Icon = Icon::svg(
    "iconLight",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>"###,
);

pub static MORE: Icon = Icon::svg(
    "iconMore",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="12" cy="5" r="1"/><circle cx="12" cy="19" r="1"/></svg>"###,
);

pub static MIN: Icon = Icon::svg(
    "iconMin",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/></svg>"###,
);

pub static MAX: Icon = Icon::svg(
    "iconMax",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/></svg>"###,
);

pub static CLOSE: Icon = Icon::svg(
    "iconClose",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"###,
);

pub static FILES: Icon = Icon::svg(
    "iconFiles",
    r###"<svg viewBox="40 -920 880 880" fill="currentColor"><path d="M300-172.31v-416q0-29.92 21.5-50.8Q343-660 372.92-660h414.77q29.92 0 51.12 21.19Q860-617.61 860-587.69v299.23L671.54-100H372.31q-29.92 0-51.12-21.19Q300-142.39 300-172.31ZM101-703.08Q95.39-733 112.66-757q17.26-24 47.19-29.61L569.23-859q29.92-5.61 53.92 11.66 24 17.26 29.62 47.19l9.23 52.46h-61.23L593-791.54q-.77-4.23-4.62-6.73-3.84-2.5-8.46-1.73l-409.53 72.77q-5.39.77-8.08 5-2.69 4.23-1.93 9.62l51.93 293.31v178.22q-14.85-7.84-25.39-21.5-10.53-13.65-13.53-31.11L101-703.08Zm259 115.39v415.38q0 5.39 3.46 8.85t8.85 3.46H640v-160h160v-267.69q0-5.39-3.46-8.85t-8.85-3.46H372.31q-5.39 0-8.85 3.46t-3.46 8.85ZM580-380Z"/></svg>"###,
);

pub static OUTLINE: Icon = Icon::svg(
    "iconOutline",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M16 5H3"/><path d="M16 12H3"/><path d="M16 19H3"/><path d="M21 5h.01"/><path d="M21 12h.01"/><path d="M21 19h.01"/></svg>"###,
);

pub static INBOX: Icon = Icon::svg(
    "iconInbox",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/></svg>"###,
);

pub static BOOKMARK: Icon = Icon::svg(
    "iconBookmark",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z"/></svg>"###,
);

pub static TAG: Icon = Icon::svg(
    "iconTag",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/></svg>"###,
);

pub static SPARKLES: Icon = Icon::svg(
    "iconSparkles",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="m21.64 3.64-1.28-1.28a1.21 1.21 0 0 0-1.72 0L2.36 18.64a1.21 1.21 0 0 0 0 1.72l1.28 1.28a1.2 1.2 0 0 0 1.72 0L21.64 5.36a1.2 1.2 0 0 0 0-1.72"/><path d="m14 7 3 3"/><path d="M5 6v4"/><path d="M19 14v4"/><path d="M10 2v2"/><path d="M7 8H3"/><path d="M21 16h-4"/><path d="M11 3H9"/></svg>"###,
);

pub static GRAPH: Icon = Icon::svg(
    "iconGraph",
    r###"<svg viewBox="30 -930 900 900" fill="currentColor"><path d="M286.99-100.39q-44.68 0-76.03-31.29-31.34-31.3-31.34-76.01 0-36.31 21.92-64.81t55.38-37.81v-340.15q-33.46-9.31-55.38-37.81t-21.92-64.81q0-44.55 31.27-75.73Q242.17-860 286.86-860q44.68 0 76.02 31.3 31.35 31.3 31.35 76.01 0 36.31-21.73 64.61-21.73 28.31-55.58 37.62v192q23.85-24 55.7-37.96 31.84-13.96 68.92-13.96h76.92q51.76 0 88-36.73 36.23-36.74 36.23-88.66v-14.69q-33.46-9.31-55.19-37.62-21.73-28.3-21.73-64.61 0-44.71 31.2-76.01 31.2-31.3 75.77-31.3 44.57 0 76.1 31.3 31.54 31.3 31.54 76.01 0 36.31-21.92 64.61-21.92 28.31-55.77 37.62v14.69q0 76.94-53.89 131.16-53.88 54.22-130.34 54.22h-76.92q-51.92 0-88.27 36.69-36.35 36.68-36.35 89.08v14.31q33.85 9.31 55.58 37.81 21.73 28.5 21.73 64.81 0 44.71-31.28 76.01-31.28 31.29-75.96 31.29Zm.13-605.38q19.88 0 33.5-13.59 13.61-13.6 13.61-33.7 0-20.09-13.6-33.71-13.6-13.61-33.71-13.61-19.69 0-33.5 13.8-13.8 13.81-13.8 33.5 0 19.7 13.8 33.5 13.81 13.81 33.7 13.81Zm385.76 0q19.89 0 33.5-13.59 13.62-13.6 13.62-33.7 0-20.09-13.6-33.71-13.6-13.61-33.71-13.61-19.69 0-33.5 13.8-13.81 13.81-13.81 33.5 0 19.7 13.81 33.5 13.81 13.81 33.69 13.81ZM287.12-160.38q19.88 0 33.5-13.6 13.61-13.6 13.61-33.69 0-20.1-13.6-33.72Q307.03-255 286.92-255q-19.69 0-33.5 13.81-13.8 13.8-13.8 33.5 0 19.69 13.8 33.5 13.81 13.81 33.7 13.81Zm-.2-592.7Zm385.77 0ZM286.92-207.69Z"/></svg>"###,
);

pub static GLOBAL_GRAPH: Icon = Icon::svg(
    "iconGlobalGraph",
    r###"<svg viewBox="30 -930 900 900" fill="currentColor"><path d="M480.05-100q-44.57 0-75.77-31.19-31.2-31.18-31.2-75.73 0-6.16.88-12.73.89-6.58 2.66-12.74l-94.93-53.53q-14.46 14.38-33.6 22.26-19.15 7.89-41.17 7.89-44.55 0-75.73-31.28Q100-318.33 100-363.01q0-44.68 31.19-76.03 31.18-31.34 75.73-31.34 23.16 0 43.43 9.19t35.34 25.58l129-65q-4.54-23.39 1.35-46.16 5.88-22.77 21.42-41l-42.07-63.15q-7.39 2.77-15.64 4.15-8.25 1.38-17.06 1.38-44.55 0-75.73-31.27-31.19-31.28-31.19-75.96 0-44.69 31.2-76.03Q318.17-860 362.74-860q44.57 0 76.11 31.3 31.53 31.3 31.53 76.01 0 19.61-6.88 37.34-6.89 17.74-18.65 31.58l42.69 63.16q8-2.77 15.61-4.16 7.61-1.38 16.31-1.38 16.86 0 31.74 4.57 14.88 4.58 27.72 13.35l76-62.08q-4.38-10-6.96-20.5-2.57-10.5-2.57-21.88 0-44.71 31.19-76.01 31.2-31.3 75.77-31.3 44.57 0 76.11 31.28T860-712.76q0 44.68-31.54 76.03-31.54 31.34-76.15 31.34-17 0-31.62-5.07-14.61-5.08-27.46-13.85l-75.62 62.69q4.77 10.19 7.16 20.88 2.38 10.69 2.38 21.89 0 44.72-31.54 76.01-31.53 31.3-76.15 31.3-23.23 0-43.38-9.38-20.16-9.39-35.23-25.77l-128.39 64.38q3.15 10.92 2.4 21.98-.76 11.05-3.78 22.1l95.15 54.15q14.46-14.38 33.12-22.27 18.65-7.88 40.65-7.88 44.61 0 76.15 31.2 31.54 31.2 31.54 75.77 0 44.57-31.54 75.91Q524.61-100 480.05-100ZM207.12-315.77q19.88 0 33.69-13.59 13.81-13.6 13.81-33.7 0-20.09-13.72-33.9-13.71-13.81-33.98-13.81-19.69 0-33.3 13.71Q160-383.35 160-363.08q0 19.7 13.62 33.5 13.61 13.81 33.5 13.81Zm155.76-389.61q19.89 0 33.7-13.6 13.81-13.59 13.81-33.69 0-20.1-13.72-33.71Q382.96-800 362.69-800q-19.69 0-33.31 13.81-13.61 13.81-13.61 33.5 0 19.69 13.61 33.5 13.62 13.81 33.5 13.81Zm117.31 545.76q19.89 0 33.5-13.59 13.62-13.6 13.62-33.69 0-20.1-13.6-33.72-13.6-13.61-33.71-13.61-19.69 0-33.5 13.81-13.81 13.8-13.81 33.5 0 19.69 13.81 33.5 13.81 13.8 33.69 13.8Zm38.85-311.92q19.88 0 33.5-13.59 13.61-13.6 13.61-33.7 0-20.09-13.6-33.71-13.6-13.61-33.7-13.61-19.7 0-33.5 13.8-13.81 13.81-13.81 33.5 0 19.7 13.81 33.5 13.8 13.81 33.69 13.81ZM752.5-665.38q19.88 0 33.69-13.6Q800-692.57 800-712.67q0-20.1-13.71-33.71Q772.58-760 752.31-760q-19.7 0-33.31 13.6-13.62 13.6-13.62 33.71 0 19.69 13.62 33.5 13.61 13.81 33.5 13.81Z"/></svg>"###,
);

pub static LINK: Icon = Icon::svg(
    "iconLink",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/></svg>"###,
);

pub static HIDE_DOCK: Icon = Icon::svg(
    "iconHideDock",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M15 10V9"/><path d="M15 15v-1"/><path d="M15 21v-2"/><path d="M15 5V3"/><path d="M9 10V9"/><path d="M9 15v-1"/><path d="M9 21v-2"/><path d="M9 5V3"/><rect x="3" y="3" width="18" height="18" rx="2"/></svg>"###,
);

pub static HELP: Icon = Icon::svg(
    "iconHelp",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/></svg>"###,
);

pub static PANEL_LEFT: Icon = Icon::svg(
    "iconPanelLeft",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/></svg>"###,
);

pub static PANEL_RIGHT: Icon = Icon::svg(
    "iconPanelRight",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/><path d="M15 3v18"/></svg>"###,
);

pub static LEFT: Icon = Icon::svg(
    "iconLeft",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"###,
);

pub static RIGHT: Icon = Icon::svg(
    "iconRight",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"###,
);

pub static ADD: Icon = Icon::svg(
    "iconAdd",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"###,
);

pub static FILE: Icon = Icon::svg(
    "iconFile",
    r###"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z"/><path d="M14 2v5a1 1 0 0 0 1 1h5"/></svg>"###,
);
