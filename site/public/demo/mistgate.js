/* @ds-bundle: {"format":4,"namespace":"Mistgate","components":[{"name":"Button"},{"name":"IconButton"},{"name":"TextField"},{"name":"Select"},{"name":"Switch"},{"name":"Segmented"},{"name":"FilterChips"},{"name":"Stepper"},{"name":"StatusPill"},{"name":"Notice"},{"name":"Banner"},{"name":"QueryError"},{"name":"Card"},{"name":"SectionLabel"},{"name":"DangerZone"},{"name":"PageTitle"},{"name":"EmptyState"},{"name":"Chip"},{"name":"Kbd"},{"name":"Avatar"},{"name":"Flag"},{"name":"Tabs"},{"name":"Modal"},{"name":"Toast"},{"name":"Icon"},{"name":"Brand"},{"name":"CopyButton"},{"name":"AccentPicker"},{"name":"ThemeToggle"},{"name":"QrCode"},{"name":"ChartCard"},{"name":"CommandPalette"},{"name":"TurnstileFrame"},{"name":"AuthFrame"},{"name":"CodeField"},{"name":"LockedCard"},{"name":"TotpEnroll"},{"name":"WizardSteps"}]} */
/*
 * Mistgate UI kit, hand-written from the implemented admin kit (04-components/ui/*.tsx and the shared parts next to it:
 * React 19 + Tailwind 4 + Base UI; design archive v2, build main@f0215f6)
 * as one classic script over window.React (18+). Styles: bundle.css (classes mg-*). Same names, props and defaults as
 * the source; Base UI behaviour (focus, keyboard, ARIA) is reproduced in the small amount each control needs.
 */
(function () {
  "use strict";
  var React = window.React;
  var h = React.createElement;
  var useState = React.useState, useEffect = React.useEffect, useLayoutEffect = React.useLayoutEffect,
    useRef = React.useRef, useMemo = React.useMemo, useCallback = React.useCallback, useContext = React.useContext,
    createContext = React.createContext, Fragment = React.Fragment;

  function cx() {
    var out = [];
    for (var i = 0; i < arguments.length; i++) if (arguments[i]) out.push(arguments[i]);
    return out.join(" ");
  }
  function omit(obj, keys) {
    var o = {};
    for (var k in obj) if (Object.prototype.hasOwnProperty.call(obj, k) && keys.indexOf(k) < 0) o[k] = obj[k];
    return o;
  }

  /* ------------------------------------------------------------------ icons.tsx */
  // Inline stroke icons on a 24 grid, stroke 2.2, round caps and joins.
  var paths = {
    search: "M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14Z M20 20l-4-4",
    back: "M15 5l-7 7 7 7",
    chevronRight: "M9 5l7 7-7 7",
    plus: "M12 5v14M5 12h14",
    check: "M5 12.5l4.5 4.5L19 7.5",
    x: "M6 6l12 12M18 6L6 18",
    copy: "M9 9h10v11H9zM5 15V4h10",
    upload: "M12 16V4M12 4L8 8M12 4l4 4M4 20h16",
    share: "M12 15V4M12 4L8 8M12 4l4 4M6 11H5v9h14v-9h-1",
    externalLink: "M14 4h6v6M20 4l-9 9M18 14v5H5V6h5",
    trash: "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13",
    eye: "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6z",
    eyeOff: "M3 3l18 18M10.6 5.1A10 10 0 0 1 12 5c6.5 0 10 7 10 7a17 17 0 0 1-3.2 4.2M6.6 6.6A17 17 0 0 0 2 12s3.5 7 10 7c1.7 0 3.2-.4 4.6-1M9.9 9.9a3 3 0 0 0 4.2 4.2",
    refresh: "M20 12a8 8 0 1 1-2.4-5.7M20 4v5h-5",
    arrowUp: "M12 19V5M6 11l6-6 6 6",
    arrowDown: "M12 5v14M6 13l6 6 6-6",
    grip: "M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01",
    globe: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c2.5 2.7 3.8 5.7 3.8 9s-1.3 6.3-3.8 9c-2.5-2.7-3.8-5.7-3.8-9S9.5 5.7 12 3z",
    map: "M9 4L3 6.5V20l6-2.5 6 2.5 6-2.5V4l-6 2.5L9 4zM9 4v13.5M15 6.5V20",
    shield: "M12 3l7 3v5c0 4.5-3 8-7 10-4-2-7-5.5-7-10V6l7-3zM9 12l2.2 2.2L15.5 10",
    shieldOff: "M5 6.6V11c0 4.5 3 8 7 10 1.4-.6 2.6-1.5 3.6-2.7M8.8 4.4L12 3l7 3v5c0 1.6-.4 3-1 4.3M3 3l18 18",
    bugShield: "M12 3l7 3v5c0 4.5-3 8-7 10-4-2-7-5.5-7-10V6l7-3zM12 10c1.1 0 2 .9 2 2v1.6c0 1.1-.9 2-2 2s-2-.9-2-2V12c0-1.1.9-2 2-2zM10 12.4H8.6M14 12.4h1.4M10 14.8H8.8M14 14.8h1.2M10.4 10.6l-.9-1M13.6 10.6l.9-1",
    family: "M8 10a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM3 20v-2a4 4 0 0 1 4-4h2a4 4 0 0 1 4 4v2M17.5 13a2.3 2.3 0 1 0 0-4.6 2.3 2.3 0 0 0 0 4.6zM16 20v-1a3 3 0 0 1 3-3h.5a2.5 2.5 0 0 1 1.5.5",
    people: "M15 20v-1.5a4 4 0 0 0-4-4H7a4 4 0 0 0-4 4V20M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM21 20v-1.5a4 4 0 0 0-3-3.9M15.5 4.2a3.5 3.5 0 0 1 0 6.6",
    lock: "M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3",
    server: "M4 5h16v5H4zM4 14h16v5H4zM7.5 7.5h.01M7.5 16.5h.01",
    info: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v5M12 8h.01",
    link: "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
    bell: "M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15L6 16zM10 21h4",
    clock: "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 2",
    person: "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21v-1a6 6 0 0 1 6-6h4a6 6 0 0 1 6 6v1",
    tag: "M3 12V4h8l10 10-8 8L3 12zM7.5 8h.01",
    layers: "M12 3l9 5-9 5-9-5 9-5zM3 13l9 5 9-5",
    mask: "M4 6c3 1 5 1 8 0 3 1 5 1 8 0v6c0 4-3.5 7-8 8-4.5-1-8-4-8-8V6zM8.5 11h.01M15.5 11h.01M9 15c1.5 1 4.5 1 6 0",
    sliders: "M4 7h10M18 7h2M4 17h2M10 17h10M14 5v4M8 15v4",
    network: "M12 7a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM5 21a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM19 21a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM12 7v5M12 12l-7 5M12 12l7 5",
    code: "M8 8l-5 4 5 4M16 8l5 4-5 4M14 5l-4 14",
    warn: "M12 4l9 16H3L12 4zM12 10v4M12 17h.01",
    traffic: "M8 4v16M8 4L4 8M8 4l4 4M16 20V4M16 20l-4-4M16 20l4-4",
    gauge: "M4 17a8 8 0 1 1 16 0M12 17l4-5M7 17h.01",
    key: "M8 19a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM11 12l9-9M16 7l3 3M14 9l2 2",
    phone: "M7 3h10v18H7zM11 18h2",
    calendar: "M4 6h16v14H4zM4 10h16M8 3v4M16 3v4",
    list: "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01",
    pulse: "M3 12h4l3-7 4 14 3-7h4",
    cpu: "M7 7h10v10H7zM9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4",
    memory: "M3 8h18v8H3zM7 11v2M11 11v2M15 11v2M7 19v-3M12 19v-3M17 19v-3",
    disk: "M4 7c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 7v10c0 1.7 3.6 3 8 3s8-1.3 8-3V7M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3",
    bolt: "M13 3L5 14h6l-1 7 8-11h-6l1-7z",
    gear: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1",
    terminal: "M4 5h16v14H4zM8 10l3 2-3 2M13 14h3",
    text: "M4 6h16M4 10h16M4 14h10M4 18h7",
    filter: "M4 5h16l-6 8v6l-4-2v-4L4 5z",
    palette: "M12 3a9 9 0 1 0 0 18c1.1 0 2-.9 2-2 0-.6-.3-1-.5-1.4-.3-.4-.5-.8-.5-1.3 0-1.1.9-2 2-2h2.3A3.7 3.7 0 0 0 21 10.6C21 6.4 17 3 12 3zM7.5 11h.01M10 7.5h.01M14.5 7.5h.01",
    plug: "M9 3v4M15 3v4M6 7h12v4a6 6 0 0 1-12 0zM12 17v4",
    dns: "M4 6h16v5H4zM4 14h16v5H4zM8 8.5h.01M8 16.5h.01M12 8.5h4M12 16.5h4",
    sparkle: "M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8L12 3z",
    video: "M3 6h12v12H3zM15 10l6-3v10l-6-3"
  };
  var iconNames = Object.keys(paths);

  function Icon(props) {
    var name = props.name, size = props.size == null ? 16 : props.size;
    var rest = omit(props, ["name", "size", "className"]);
    return h("svg", Object.assign({
      width: size, height: size, viewBox: "0 0 24 24", fill: "none", stroke: "currentColor",
      strokeWidth: 2.2, strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": true,
      className: cx("mg-icon", props.className)
    }, rest), h("path", { d: paths[name] || "" }));
  }

  // One pastel per meaning: identity and access lavender, protocol and traffic sky, basics and limits sand,
  // disguise and profiles sage, preview and devices mint, danger rose. A tone names a section, never a state.
  var tones = ["lavender", "sky", "sand", "sage", "mint", "rose"];

  function IconChip(props) {
    var size = props.size == null ? 22 : props.size;
    return h("span", { "aria-hidden": true, "data-tone": props.tone, className: cx("mg-id-chip", props.className), style: { width: size, height: size } },
      h(Icon, { name: props.icon, size: Math.round(size * 0.6) }));
  }

  var navPaths = {
    overview: ["M3 3h8v10H3zM13 3h8v6h-8zM13 13h8v8h-8zM3 17h8v4H3z", "lavender"],
    nodes: ["M4 4h16v6H4zM4 14h16v6H4zM8 7h.01M8 17h.01M12 7h4M12 17h4", "sky"],
    users: ["M15 20v-1.5a4 4 0 0 0-4-4H7a4 4 0 0 0-4 4V20M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM21 20v-1.5a4 4 0 0 0-3-3.9M15.5 4.2a3.5 3.5 0 0 1 0 6.6", "sand"],
    profiles: ["M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1M15 4v4M9 10v4M17 16v4", "sage"],
    subscriptions: ["M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1", "mint"],
    health: ["M3 12h4l3-7 4 14 3-7h4", "rose"],
    updates: ["M20 12a8 8 0 1 1-2.4-5.7M20 4v5h-5", "sky"],
    integrations: ["M9 3v4M15 3v4M6 7h12v4a6 6 0 0 1-12 0zM12 17v4", "lavender"],
    settings: ["M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1", "sand"],
    more: ["M5 12h.01M12 12h.01M19 12h.01M5 6h.01M12 6h.01M19 6h.01M5 18h.01M12 18h.01M19 18h.01", "muted"]
  };

  function NavIcon(props) {
    var entry = navPaths[props.name], size = props.size == null ? 16 : props.size;
    var tone = entry[1];
    var color = tone === "muted" ? "var(--muted)" : "color-mix(in oklch, var(--accent-" + tone + ") var(--_text-pct), #000)";
    return h("svg", {
      width: size, height: size, viewBox: "0 0 24 24", fill: "none", stroke: color, strokeWidth: 2.2,
      strokeLinecap: "round", strokeLinejoin: "round", "aria-hidden": true, className: "mg-icon", style: { opacity: props.dim ? 0.8 : 1 }
    }, h("path", { d: entry[0] }));
  }

  /* ------------------------------------------------------------------ button.tsx */
  function buttonClass(variant, size, full) {
    return cx("mg-btn", "mg-btn--" + (variant || "secondary"), "mg-btn--" + (size || "md"), full && "mg-btn--full");
  }
  function Button(props) {
    var rest = omit(props, ["variant", "size", "full", "className"]);
    return h("button", Object.assign({ type: "button" }, rest, { className: cx(buttonClass(props.variant, props.size, props.full), props.className) }));
  }

  /* ------------------------------------------------------------------ icon-button.tsx */
  // square: back/search (34). close: round x that turns on hover. round / roundAccent: the 26px - and + of the stepper.
  // flat: a bare 28px icon in a row of controls. field: a 36px bordered tool button beside a value (copy).
  function IconButton(props) {
    var rest = omit(props, ["variant", "className"]);
    return h("button", Object.assign({ type: "button" }, rest, { className: cx("mg-ib", "mg-ib--" + (props.variant || "square"), props.className) }));
  }

  /* ------------------------------------------------------------------ bits.tsx */
  function Chip(props) {
    return h("span", { className: cx("mg-chip", props.mono && "mg-mono", props.className) }, props.children);
  }

  function Kbd(props) {
    return h("span", { className: "mg-kbds" }, (props.keys || []).map(function (k) { return h("kbd", { key: k, className: "mg-kbd" }, k); }));
  }

  function SectionLabel(props) {
    var Tag = props.as || "div", withIcon = props.icon && props.tone;
    return h(Tag, { className: cx("mg-label", withIcon && "mg-label--icon", props.className) },
      withIcon && h(IconChip, { icon: props.icon, tone: props.tone }),
      withIcon ? h("span", null, props.children) : props.children);
  }

  function DangerZone(props) {
    return h("section", { className: cx("mg-danger-zone", props.className) },
      h("h2", null, h(IconChip, { icon: "warn", tone: "rose" }), props.title),
      props.children);
  }

  // Solid pastel circles, the initial in near-black, cycling in this order.
  var avatarColors = ["var(--accent-lavender)", "var(--accent-sky)", "var(--accent-sand)", "var(--accent-rose)", "var(--accent-mint)", "var(--accent-sage)", "var(--avatar-7)", "var(--avatar-8)", "var(--avatar-9)"];
  function initialOf(name) {
    var s = String(name || "").trim();
    var ch = s ? Array.from(s)[0] : "?";
    return ch.toLocaleUpperCase();
  }
  function Avatar(props) {
    var size = props.size == null ? 28 : props.size, index = props.index || 0;
    return h("span", {
      "aria-hidden": true, className: "mg-avatar",
      style: { width: size, height: size, fontSize: Math.round(size * 0.44), background: avatarColors[index % avatarColors.length] }
    }, h("span", null, initialOf(props.name)));
  }

  function Card(props) {
    var rest = omit(props, ["lg", "lift", "className", "children"]);
    return h("div", Object.assign({}, rest, { className: cx("mg-card", props.lg && "mg-card--lg", props.lift && "mg-card-hover mg-card--lift", props.className) }), props.children);
  }

  function PageTitle(props) {
    return h("h1", { className: cx("mg-page-title", props.className) }, props.children);
  }

  /* ------------------------------------------------------------------ status.tsx */
  // Status is always colour + glyph + word, never colour alone. blip = the hoster dropped for a moment: grey-blue, not red.
  var kinds = {
    ok: { glyph: "", word: "Работает" },
    warn: { glyph: "!", word: "Внимание" },
    bad: { glyph: "×", word: "Сломано" },
    off: { glyph: "–", word: "Выключено" },
    busy: { glyph: "", word: "Обновляется" },
    blip: { glyph: "~", word: "Хостер моргнул" }
  };
  var kindTextClass = { ok: "mg-kind-text--ok", off: "mg-kind-text--off", blip: "mg-kind-text--blip", warn: "mg-kind-text--warn", bad: "mg-kind-text--bad", busy: "mg-kind-text--busy" };

  function StatusDot(props) {
    return h("span", { "aria-hidden": true, className: cx("mg-dot", "mg-tone-" + props.kind, props.kind === "busy" && "mg-dot--busy") });
  }

  function StatusPill(props) {
    var k = kinds[props.kind] || kinds.off;
    var text = props.glyphOnly ? "" : (props.label != null ? props.label : k.word);
    return h("span", {
      role: props.glyphOnly ? "img" : undefined,
      "aria-label": props.glyphOnly ? (props.label || k.word) : undefined,
      className: cx("mg-tone-" + props.kind, "mg-pill", "mg-status", props.glyphOnly ? "mg-status--glyph" : props.sm ? "mg-status--sm" : "mg-status--md")
    },
      h("span", { "aria-hidden": true, className: cx("mg-pill__glyph", props.kind === "busy" && "mg-pill__glyph--busy") },
        props.kind === "ok" ? h("span", { className: "mg-pill__check" }) : (props.kind === "busy" ? null : k.glyph)),
      text);
  }

  /* ------------------------------------------------------------------ notice.tsx */
  function Notice(props) {
    var danger = props.tone === "danger";
    return h("div", { role: danger ? "alert" : "status", className: cx("mg-notice", "mg-screen-enter", danger && "mg-notice--danger", props.className) },
      h("span", { "aria-hidden": true, className: "mg-notice__dot" }),
      h("div", { className: "mg-notice__text" }, props.title && h("b", null, props.title, " "), props.children));
  }

  function Banner(props) {
    return h("section", { className: cx("mg-tone-" + props.kind, "mg-tint", "mg-screen-enter", "mg-banner") },
      h("div", { className: "mg-banner__main" },
        h("h2", { className: "mg-banner__title" }, props.title),
        props.children && h("p", { className: "mg-banner__text" }, props.children)),
      props.actions && h("div", { className: "mg-banner__actions" }, props.actions));
  }

  function EmptyState(props) {
    return h("div", { className: cx("mg-empty", "mg-screen-enter", props.className) },
      props.icon && h("span", { className: "mg-empty__icon" }, props.icon),
      h("div", { className: "mg-empty__title" }, props.title),
      props.children && h("div", { className: "mg-empty__text" }, props.children),
      props.action && h("div", { className: "mg-empty__action" }, props.action));
  }

  /* ------------------------------------------------------------------ query-error.tsx */
  function errorText(e) {
    if (e == null) return "";
    if (typeof e === "string") return e;
    return e.message || String(e);
  }
  function QueryError(props) {
    var retryLabel = props.retryLabel || "Попробовать снова";
    var retry = props.onRetry && h(Button, { variant: "secondary", size: "sm", onClick: props.onRetry }, retryLabel);
    if (props.compact)
      return h("div", { role: "alert", className: cx("mg-qerr", props.className) },
        h("span", { className: "mg-qerr__reason" }, h("span", { "aria-hidden": true, className: "mg-qerr__dot" }), errorText(props.error)),
        retry);
    return h("div", { className: cx("mg-qerr-full", props.className) }, h(Notice, { tone: "danger" }, errorText(props.error)), retry);
  }
  function Pending(props) {
    return h("p", { className: cx("mg-pending", props.compact && "mg-pending--compact", props.className) }, props.label || "Загрузка…");
  }

  /* ------------------------------------------------------------------ radio group helper (Base UI RadioGroup) */
  function radioKeys(e, options, value, onValueChange, root) {
    var keys = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 };
    if (!(e.key in keys)) return;
    e.preventDefault();
    var i = Math.max(0, options.findIndex(function (o) { return o.value === value; }));
    var next = (i + keys[e.key] + options.length) % options.length;
    onValueChange(options[next].value);
    var btns = root && root.querySelectorAll('[role="radio"]');
    if (btns && btns[next]) btns[next].focus();
  }

  /* ------------------------------------------------------------------ chips.tsx */
  function FilterChips(props) {
    var ref = useRef(null);
    var value = props.value, options = props.options || [];
    return h("div", {
      ref: ref, role: "radiogroup", "aria-label": props["aria-label"], className: cx("mg-fchips", props.className),
      onKeyDown: function (e) { radioKeys(e, options, value, props.onValueChange, ref.current); }
    }, options.map(function (o) {
      var on = o.value === value;
      return h("button", { key: o.value, type: "button", role: "radio", "aria-checked": on, tabIndex: on ? 0 : -1, className: "mg-fchip", onClick: function () { props.onValueChange(o.value); } }, o.label);
    }));
  }

  /* ------------------------------------------------------------------ switch.tsx */
  // 40x24 toggle. Give it an accessible name with aria-label or by nesting it in a <label>.
  function Switch(props) {
    var controlled = props.checked !== undefined;
    var st = useState(!!props.defaultChecked), inner = st[0], setInner = st[1];
    var on = controlled ? !!props.checked : inner;
    var rest = omit(props, ["checked", "defaultChecked", "onCheckedChange", "className"]);
    return h("button", Object.assign({ type: "button", role: "switch" }, rest, {
      "aria-checked": on, className: cx("mg-switch", props.className),
      onClick: function (e) { if (props.onClick) props.onClick(e); var v = !on; if (!controlled) setInner(v); if (props.onCheckedChange) props.onCheckedChange(v); }
    }), h("span", { className: "mg-switch__thumb" }));
  }

  /* ------------------------------------------------------------------ segmented.tsx */
  // thumb: 36px with a sliding selection. inset / flat: the 28px-item groups of Settings and of the list filters.
  // lang: the RU/EN pill of the top bar, the selected item filled with the accent.
  function Segmented(props) {
    var ref = useRef(null);
    var variant = props.variant || "inset", options = props.options || [], value = props.value;
    var index = Math.max(0, options.findIndex(function (o) { return o.value === value; }));
    return h("div", {
      ref: ref, role: "radiogroup", "aria-label": props["aria-label"], className: cx("mg-seg", "mg-seg--" + variant, props.className),
      onKeyDown: function (e) { radioKeys(e, options, value, props.onValueChange, ref.current); }
    },
      variant === "thumb" && h("span", { "aria-hidden": true, className: "mg-seg__thumb", style: { width: "calc((100% - 6px) / " + options.length + ")", transform: "translateX(" + index * 100 + "%)" } }),
      options.map(function (o) {
        var on = o.value === value;
        return h("button", { key: o.value, type: "button", role: "radio", "aria-checked": on, tabIndex: on ? 0 : -1, title: o.title, className: "mg-seg__item", onClick: function () { props.onValueChange(o.value); } }, o.label);
      }));
  }

  /* ------------------------------------------------------------------ stepper.tsx */
  // "No limit" as the infinity sign: short enough for a stepper; the word stays for screen readers and as a tooltip.
  function Infinite(props) {
    return h("span", { title: props.label, className: "mg-infinite" }, h("span", { "aria-hidden": true }, "∞"), h("span", { className: "mg-sr" }, props.label));
  }
  // - value + with the plus in the accent. The bars are drawn, not glyphs.
  function Stepper(props) {
    return h("div", { role: "group", className: "mg-stepper" },
      h(IconButton, { variant: "round", "aria-label": props.decrementLabel, disabled: props.decrementDisabled, onClick: props.onDecrement }, h("span", { "aria-hidden": true, className: "mg-stepper__minus" })),
      h("output", { className: "mg-stepper__value" }, props.children),
      h(IconButton, { variant: "roundAccent", "aria-label": props.incrementLabel, disabled: props.incrementDisabled, onClick: props.onIncrement }, h("span", { "aria-hidden": true, className: "mg-stepper__plus" })));
  }

  /* ------------------------------------------------------------------ text-field.tsx */
  // 44px text field. Focus turns the border accent (no glow), an error turns it red.
  var uid = 0;
  function useId(prefix) {
    var r = useRef(null);
    if (r.current == null) r.current = prefix + (++uid);
    return r.current;
  }
  function TextField(props) {
    var id = useId("mg-f");
    var rest = omit(props, ["label", "hint", "error", "search", "mono", "className", "icon", "tone"]);
    var withIcon = props.icon && props.tone;
    var msgId = id + "-msg";
    return h("div", { className: cx("mg-field", props.className) },
      props.label && h("label", { htmlFor: id, className: cx("mg-field__label", withIcon && "mg-field__label--icon") }, withIcon && h(IconChip, { icon: props.icon, tone: props.tone }), props.label),
      h("div", { className: "mg-field__box" },
        props.search && h(Icon, { name: "search", className: "mg-field__search" }),
        h("input", Object.assign({ id: id, "aria-invalid": props.error ? true : undefined, "aria-describedby": (props.error || props.hint) ? msgId : undefined }, rest, {
          className: cx("mg-input", props.search && "mg-input--search", props.mono && "mg-input--mono")
        }))),
      props.error && h("div", { id: msgId, className: "mg-field__error mg-screen-enter" }, props.error),
      props.hint && !props.error && h("div", { id: msgId, className: "mg-field__hint" }, props.hint));
  }

  /* ------------------------------------------------------------------ select.tsx */
  // Dropdown styled like a 44px text field; the list pops over in a card. `hint` is a second, muted line in the list.
  function Chevron() {
    return h("svg", { width: 12, height: 12, viewBox: "0 0 12 12", fill: "none", stroke: "currentColor", strokeWidth: 2, strokeLinecap: "round", strokeLinejoin: "round" }, h("path", { d: "M3 4.5l3 3 3-3" }));
  }
  function Tick() {
    return h("svg", { width: 12, height: 12, viewBox: "0 0 12 12", fill: "none", stroke: "currentColor", strokeWidth: 2, strokeLinecap: "round", strokeLinejoin: "round" }, h("path", { d: "M2.5 6.5l2.5 2.5 4.5-5.5" }));
  }
  function Select(props) {
    var options = props.options || [], value = props.value;
    var st = useState(!!props.defaultOpen), open = st[0], setOpen = st[1];
    var hi = useState(0), active = hi[0], setActive = hi[1];
    var root = useRef(null), trigger = useRef(null);
    var listId = useId("mg-sel");
    var current = options.find(function (o) { return o.value === value; });
    useEffect(function () {
      if (!open) return;
      var i = options.findIndex(function (o) { return o.value === value; });
      setActive(i < 0 ? 0 : i);
      function away(e) { if (root.current && !root.current.contains(e.target)) setOpen(false); }
      document.addEventListener("pointerdown", away);
      return function () { document.removeEventListener("pointerdown", away); };
    }, [open]);
    function choose(v) { setOpen(false); if (v !== null && props.onValueChange) props.onValueChange(v); if (trigger.current) trigger.current.focus(); }
    function onKey(e) {
      if (e.key === "Escape") { if (open) { e.preventDefault(); setOpen(false); } return; }
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        if (!open) { setOpen(true); return; }
        var d = e.key === "ArrowDown" ? 1 : -1;
        setActive(function (a) { return (a + d + options.length) % options.length; });
        return;
      }
      if ((e.key === "Enter" || e.key === " ") && open) { e.preventDefault(); choose(options[active] && options[active].value); }
    }
    return h("div", { ref: root, className: cx("mg-select", props.className), onKeyDown: onKey },
      h("button", {
        ref: trigger, type: "button", "aria-label": props["aria-label"], "aria-haspopup": "listbox", "aria-expanded": open, "aria-controls": open ? listId : undefined,
        className: cx("mg-select__trigger", props.compact && "mg-select__trigger--compact"),
        onClick: function () { setOpen(!open); }
      }, h("span", null, current ? current.label : ""), h("span", { className: "mg-select__chev" }, h(Chevron))),
      open && h("div", { className: "mg-select__popup" },
        h("ul", { id: listId, role: "listbox", className: "mg-select__list" }, options.map(function (o, i) {
          var sel = o.value === value;
          return h("li", {
            key: o.value, role: "option", "aria-selected": sel, "data-highlighted": i === active ? "" : undefined, className: "mg-select__item",
            onPointerEnter: function () { setActive(i); }, onClick: function () { choose(o.value); }
          },
            h("span", { className: "mg-select__item-text" }, h("span", null, o.label), o.hint && h("span", { className: "mg-select__hint" }, o.hint)),
            sel && h("span", { className: "mg-select__check" }, h(Tick)));
        }))));
  }

  /* ------------------------------------------------------------------ tabs.tsx */
  // Underlined tabs (node detail, health, subscriptions). A red badge carries a problem count. A strip wider than
  // the screen scrolls: the chosen tab is brought into view, and a fade at the right edge says there is more.
  function Tabs(props) {
    var items = props.items || [], value = props.value;
    var list = useRef(null);
    var mr = useState(false), more = mr[0], setMore = mr[1];
    var ind = useState({ left: 0, width: 0 }), bar = ind[0], setBar = ind[1];
    var index = items.findIndex(function (it) { return it.value === value; });
    var baseId = useId("mg-tabs");
    useLayoutEffect(function () {
      var el = list.current; if (!el) return;
      var active = el.querySelectorAll('[role="tab"]')[index];
      if (!active) return;
      setBar({ left: active.offsetLeft, width: active.offsetWidth });
      var start = active.offsetLeft, end = start + active.offsetWidth;
      if (start < el.scrollLeft) el.scrollLeft = Math.max(0, start - 16);
      else if (end > el.scrollLeft + el.clientWidth) el.scrollLeft = end - el.clientWidth + 16;
    }, [index, items.length]);
    useEffect(function () {
      var el = list.current; if (!el) return;
      function update() { setMore(el.scrollLeft + el.clientWidth < el.scrollWidth - 1); }
      update();
      el.addEventListener("scroll", update, { passive: true });
      window.addEventListener("resize", update);
      return function () { el.removeEventListener("scroll", update); window.removeEventListener("resize", update); };
    }, []);
    function onKey(e) {
      var d = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
      if (!d) return;
      e.preventDefault();
      var next = (index + d + items.length) % items.length;
      props.onValueChange(items[next].value);
      var tabs = list.current.querySelectorAll('[role="tab"]');
      if (tabs[next]) tabs[next].focus();
    }
    var activeItem = items[index];
    return h("div", { className: props.className },
      h("div", { ref: list, role: "tablist", "aria-label": props["aria-label"], className: "mg-tabs__list", onKeyDown: onKey },
        items.map(function (it) {
          var on = it.value === value;
          return h("button", {
            key: it.value, type: "button", role: "tab", id: baseId + "-t-" + it.value, "aria-selected": on, "aria-controls": baseId + "-p",
            tabIndex: on ? 0 : -1, className: "mg-tab", onClick: function () { props.onValueChange(it.value); }
          }, it.label, !!it.badge && h("span", { className: "mg-tab__badge" }, it.badge));
        }),
        h("span", { "aria-hidden": true, className: "mg-tabs__fade", style: { opacity: more ? 1 : 0 } }),
        h("span", { "aria-hidden": true, className: "mg-tabs__indicator", style: { left: bar.left, width: bar.width } })),
      activeItem && h("div", { key: activeItem.value, id: baseId + "-p", role: "tabpanel", "aria-labelledby": baseId + "-t-" + activeItem.value, tabIndex: 0, className: "mg-tabs__panel mg-screen-enter" }, activeItem.content));
  }

  /* ------------------------------------------------------------------ modal.tsx */
  // Modal on the desktop, bottom sheet on the phone (same component, one breakpoint). Max 520 wide, 18px radius;
  // the sheet has 22px top corners and a grab handle. Esc and the backdrop close it.
  function Modal(props) {
    var titleId = useId("mg-mt"), descId = titleId + "-d";
    var popup = useRef(null);
    useEffect(function () {
      if (!props.open) return;
      var prev = document.activeElement;
      if (popup.current) popup.current.focus();
      function onKey(e) { if (e.key === "Escape") props.onOpenChange(false); }
      document.addEventListener("keydown", onKey);
      return function () { document.removeEventListener("keydown", onKey); if (prev && prev.focus) prev.focus(); };
    }, [props.open]);
    if (!props.open) return null;
    return h(Fragment, null,
      h("div", { className: "mg-modal__backdrop" }),
      h("div", { className: "mg-modal__viewport", onPointerDown: function (e) { if (e.target === e.currentTarget) props.onOpenChange(false); } },
        h("div", { ref: popup, role: "dialog", "aria-modal": true, "aria-labelledby": titleId, "aria-describedby": props.description ? descId : undefined, tabIndex: -1, className: cx("mg-modal", props.className) },
          h("div", { "aria-hidden": true, className: "mg-modal__grip" }),
          h("div", { className: "mg-modal__head" },
            h("div", { className: "mg-modal__titles" },
              h("h2", { id: titleId, className: "mg-modal__title" }, props.title),
              props.description && h("p", { id: descId, className: "mg-modal__desc" }, props.description)),
            props.closeLabel && h(IconButton, { variant: "close", "aria-label": props.closeLabel, className: "mg-modal__close", onClick: function () { props.onOpenChange(false); } }, h(Icon, { name: "x", size: 14 }))),
          props.children,
          props.footer && h("div", { className: "mg-modal__foot" }, props.footer))));
  }

  /* ------------------------------------------------------------------ toast.tsx */
  // toast("Saved"), toast("User removed", { undo }) or toast.error(text). A note goes in 3.4 s (8 s with Undo); an error is
  // red, read out at once and stays 8 s or until closed. One of each at a time: a new note replaces the note, a new error the
  // error, and the error sits above the note.
  function Toast(props) {
    var error = !!props.error;
    return h("div", { role: error ? "alert" : "status", "aria-live": error ? "assertive" : "polite", className: cx("mg-toast", error && "mg-toast--error", props.className) },
      h("span", { "aria-hidden": true, className: "mg-toast__icon" }, error ? h("span", { className: "mg-toast__bang" }, "!") : h("span", { className: "mg-toast__check" })),
      h("span", { className: "mg-toast__msg" }, props.message != null ? props.message : props.children),
      props.actionLabel && h("button", { type: "button", className: "mg-toast__action", onClick: props.onAction }, props.actionLabel),
      error && props.onClose && h("button", { type: "button", "aria-label": props.closeLabel || "Закрыть", className: "mg-toast__close", onClick: props.onClose }, h(Icon, { name: "x", size: 12 })));
  }
  var NotifyContext = createContext(Object.assign(function () {}, { error: function () {} }));
  function useToast() { return useContext(NotifyContext); }
  function ToastProvider(props) {
    var undoLabel = props.undoLabel || "Откатить";
    var s = useState({ note: null, error: null }), slots = s[0], setSlots = s[1];
    var timers = useRef({});
    var put = useCallback(function (slot, value, ms) {
      clearTimeout(timers.current[slot]);
      setSlots(function (prev) { var n = Object.assign({}, prev); n[slot] = value; return n; });
      if (value) timers.current[slot] = setTimeout(function () { setSlots(function (prev) { var n = Object.assign({}, prev); n[slot] = null; return n; }); }, ms);
    }, []);
    var notify = useMemo(function () {
      return Object.assign(function (message, options) {
        var undo = options && options.undo;
        put("note", { key: Date.now(), message: message, undo: undo }, undo ? 8000 : 3400);
      }, { error: function (message) { put("error", { key: Date.now(), message: message }, 8000); } });
    }, [put]);
    useEffect(function () { var t = timers.current; return function () { clearTimeout(t.note); clearTimeout(t.error); }; }, []);
    return h(NotifyContext.Provider, { value: notify }, props.children,
      h("div", { className: "mg-toasts" },
        slots.error && h(Toast, { key: "e" + slots.error.key, error: true, message: slots.error.message, closeLabel: props.closeLabel, onClose: function () { put("error", null); } }),
        slots.note && h(Toast, { key: "n" + slots.note.key, message: slots.note.message, actionLabel: slots.note.undo ? undoLabel : null, onAction: function () { var u = slots.note.undo; put("note", null); if (u) u(); } })));
  }

  /* ------------------------------------------------------------------ flag.tsx */
  // Country flags as inline SVG: Windows browsers draw a regional-indicator pair as two letters, so the admin never relies
  // on the emoji. 30x20 boxes, simplified where a flag is detailed. An unknown code falls back to its two letters.
  var stripes = {
    DE: { h: ["#000", "#d00", "#ffce00"] }, NL: { h: ["#ae1c28", "#fff", "#21468b"] }, RU: { h: ["#fff", "#0039a6", "#d52b1e"] },
    AT: { h: ["#ed2939", "#fff", "#ed2939"] }, LU: { h: ["#ed2939", "#fff", "#00a1de"] }, EE: { h: ["#0072ce", "#000", "#fff"] },
    LT: { h: ["#fdb913", "#006a44", "#c1272d"] }, LV: { h: ["#9e3039", "#fff", "#9e3039"], w: [2, 1, 2] }, HU: { h: ["#cd2a3e", "#fff", "#436f4d"] },
    BG: { h: ["#fff", "#00966e", "#d62612"] }, UA: { h: ["#0057b7", "#ffd700"] }, PL: { h: ["#fff", "#dc143c"] },
    ES: { h: ["#aa151b", "#f1bf00", "#aa151b"], w: [1, 2, 1] }, AM: { h: ["#d90012", "#0033a0", "#f2a800"] },
    FR: { v: ["#0055a4", "#fff", "#ef4135"] }, IT: { v: ["#009246", "#fff", "#ce2b37"] }, IE: { v: ["#169b62", "#fff", "#ff883e"] },
    RO: { v: ["#002b7f", "#fcd116", "#ce1126"] }, BE: { v: ["#000", "#fdda24", "#ef3340"] }
  };
  var W = 30, H = 20;
  function bands(s) {
    var dir = s.h || s.v, weights = s.w || dir.map(function () { return 1; });
    var total = weights.reduce(function (a, b) { return a + b; }, 0), at = 0;
    return dir.map(function (color, i) {
      var size = ((s.h ? H : W) * weights[i]) / total;
      var node = s.h ? h("rect", { key: i, x: 0, y: at, width: W, height: size + 0.05, fill: color }) : h("rect", { key: i, x: at, y: 0, width: size + 0.05, height: H, fill: color });
      at += size;
      return node;
    });
  }
  function cross(field, outer, inner) {
    return h(Fragment, null, h("rect", { width: W, height: H, fill: field }), h("rect", { x: 8, width: 5, height: H, fill: outer }), h("rect", { y: 7.5, width: W, height: 5, fill: outer }),
      inner && h(Fragment, null, h("rect", { x: 9.5, width: 2, height: H, fill: inner }), h("rect", { y: 9, width: W, height: 2, fill: inner })));
  }
  var special = {
    FI: function () { return cross("#fff", "#003580"); },
    SE: function () { return cross("#006aa7", "#fecc02"); },
    DK: function () { return cross("#c8102e", "#fff"); },
    NO: function () { return cross("#ba0c2f", "#fff", "#00205b"); },
    CH: function () { return h(Fragment, null, h("rect", { width: W, height: H, fill: "#d52b1e" }), h("rect", { x: 13, y: 4, width: 4, height: 12, fill: "#fff" }), h("rect", { x: 9, y: 8, width: 12, height: 4, fill: "#fff" })); },
    JP: function () { return h(Fragment, null, h("rect", { width: W, height: H, fill: "#fff" }), h("circle", { cx: 15, cy: 10, r: 6, fill: "#bc002d" })); },
    KZ: function () { return h(Fragment, null, h("rect", { width: W, height: H, fill: "#00afca" }), h("circle", { cx: 15, cy: 10, r: 4, fill: "#fec50c" })); },
    TR: function () { return h(Fragment, null, h("rect", { width: W, height: H, fill: "#e30a17" }), h("circle", { cx: 11.5, cy: 10, r: 5, fill: "#fff" }), h("circle", { cx: 13, cy: 10, r: 4, fill: "#e30a17" }), h("circle", { cx: 18, cy: 10, r: 1.6, fill: "#fff" })); },
    CZ: function () { return h(Fragment, null, h("rect", { width: W, height: H / 2, fill: "#fff" }), h("rect", { y: H / 2, width: W, height: H / 2, fill: "#d7141a" }), h("path", { d: "M0 0L15 10L0 " + H + "z", fill: "#11457e" })); },
    US: function () {
      return h(Fragment, null, h("rect", { width: W, height: H, fill: "#fff" }),
        [0, 2, 4, 6, 8, 10, 12].map(function (i) { return h("rect", { key: i, y: (i * H) / 13, width: W, height: H / 13, fill: "#b22234" }); }),
        h("rect", { width: 13, height: (7 * H) / 13, fill: "#3c3b6e" }));
    },
    GB: function () {
      var diag = "M0 0L" + W + " " + H + "M" + W + " 0L0 " + H, mid = "M" + W / 2 + " 0V" + H + "M0 " + H / 2 + "H" + W;
      return h(Fragment, null, h("rect", { width: W, height: H, fill: "#012169" }), h("path", { d: diag, stroke: "#fff", strokeWidth: 4 }), h("path", { d: diag, stroke: "#c8102e", strokeWidth: 1.6 }),
        h("path", { d: mid, stroke: "#fff", strokeWidth: 6 }), h("path", { d: mid, stroke: "#c8102e", strokeWidth: 3.4 }));
    }
  };
  function hasFlag(code) { var c = String(code).toUpperCase(); return c in stripes || c in special; }
  function Flag(props) {
    var c = String(props.code || "").toUpperCase(), size = props.size == null ? 16 : props.size, width = Math.round((size * 3) / 2);
    var art = c in special ? special[c]() : c in stripes ? bands(stripes[c]) : null;
    if (!art)
      return h("span", { "aria-hidden": true, className: cx("mg-flag mg-flag--letters", props.className), style: { width: width, height: size, fontSize: Math.max(7, Math.round(size * 0.5)) } }, c.slice(0, 2));
    return h("svg", { "aria-hidden": true, width: width, height: size, viewBox: "0 0 " + W + " " + H, preserveAspectRatio: "none", className: cx("mg-flag", props.className) }, art);
  }
  var pair = /([\u{1F1E6}-\u{1F1FF}]{2})/u;
  function letters(flag) { return Array.from(flag).map(function (ch) { return String.fromCharCode(ch.codePointAt(0) - 0x1f1e6 + 65); }).join(""); }
  // Text in which every flag emoji is swapped for the drawn flag, inline.
  function FlagText(props) {
    var size = props.size == null ? 14 : props.size;
    return h(Fragment, null, String(props.text).split(pair).map(function (part, i) {
      return i % 2 === 1 ? h(Flag, { key: i, code: letters(part), size: size, className: "mg-flag--inline" }) : part;
    }));
  }

  /* ------------------------------------------------------------------ vendored: qrcode-generator 1.4.4 (MIT, Kazuhiko Arase),
     the encoder the panel's qr-code.tsx loads; kept whole, its UMD export wrapper dropped */
//---------------------------------------------------------------------
//
// QR Code Generator for JavaScript
//
// Copyright (c) 2009 Kazuhiko Arase
//
// URL: http://www.d-project.com/
//
// Licensed under the MIT license:
//  http://www.opensource.org/licenses/mit-license.php
//
// The word 'QR Code' is registered trademark of
// DENSO WAVE INCORPORATED
//  http://www.denso-wave.com/qrcode/faqpatent-e.html
//
//---------------------------------------------------------------------

var qrcode = function() {

  //---------------------------------------------------------------------
  // qrcode
  //---------------------------------------------------------------------

  /**
   * qrcode
   * @param typeNumber 1 to 40
   * @param errorCorrectionLevel 'L','M','Q','H'
   */
  var qrcode = function(typeNumber, errorCorrectionLevel) {

    var PAD0 = 0xEC;
    var PAD1 = 0x11;

    var _typeNumber = typeNumber;
    var _errorCorrectionLevel = QRErrorCorrectionLevel[errorCorrectionLevel];
    var _modules = null;
    var _moduleCount = 0;
    var _dataCache = null;
    var _dataList = [];

    var _this = {};

    var makeImpl = function(test, maskPattern) {

      _moduleCount = _typeNumber * 4 + 17;
      _modules = function(moduleCount) {
        var modules = new Array(moduleCount);
        for (var row = 0; row < moduleCount; row += 1) {
          modules[row] = new Array(moduleCount);
          for (var col = 0; col < moduleCount; col += 1) {
            modules[row][col] = null;
          }
        }
        return modules;
      }(_moduleCount);

      setupPositionProbePattern(0, 0);
      setupPositionProbePattern(_moduleCount - 7, 0);
      setupPositionProbePattern(0, _moduleCount - 7);
      setupPositionAdjustPattern();
      setupTimingPattern();
      setupTypeInfo(test, maskPattern);

      if (_typeNumber >= 7) {
        setupTypeNumber(test);
      }

      if (_dataCache == null) {
        _dataCache = createData(_typeNumber, _errorCorrectionLevel, _dataList);
      }

      mapData(_dataCache, maskPattern);
    };

    var setupPositionProbePattern = function(row, col) {

      for (var r = -1; r <= 7; r += 1) {

        if (row + r <= -1 || _moduleCount <= row + r) continue;

        for (var c = -1; c <= 7; c += 1) {

          if (col + c <= -1 || _moduleCount <= col + c) continue;

          if ( (0 <= r && r <= 6 && (c == 0 || c == 6) )
              || (0 <= c && c <= 6 && (r == 0 || r == 6) )
              || (2 <= r && r <= 4 && 2 <= c && c <= 4) ) {
            _modules[row + r][col + c] = true;
          } else {
            _modules[row + r][col + c] = false;
          }
        }
      }
    };

    var getBestMaskPattern = function() {

      var minLostPoint = 0;
      var pattern = 0;

      for (var i = 0; i < 8; i += 1) {

        makeImpl(true, i);

        var lostPoint = QRUtil.getLostPoint(_this);

        if (i == 0 || minLostPoint > lostPoint) {
          minLostPoint = lostPoint;
          pattern = i;
        }
      }

      return pattern;
    };

    var setupTimingPattern = function() {

      for (var r = 8; r < _moduleCount - 8; r += 1) {
        if (_modules[r][6] != null) {
          continue;
        }
        _modules[r][6] = (r % 2 == 0);
      }

      for (var c = 8; c < _moduleCount - 8; c += 1) {
        if (_modules[6][c] != null) {
          continue;
        }
        _modules[6][c] = (c % 2 == 0);
      }
    };

    var setupPositionAdjustPattern = function() {

      var pos = QRUtil.getPatternPosition(_typeNumber);

      for (var i = 0; i < pos.length; i += 1) {

        for (var j = 0; j < pos.length; j += 1) {

          var row = pos[i];
          var col = pos[j];

          if (_modules[row][col] != null) {
            continue;
          }

          for (var r = -2; r <= 2; r += 1) {

            for (var c = -2; c <= 2; c += 1) {

              if (r == -2 || r == 2 || c == -2 || c == 2
                  || (r == 0 && c == 0) ) {
                _modules[row + r][col + c] = true;
              } else {
                _modules[row + r][col + c] = false;
              }
            }
          }
        }
      }
    };

    var setupTypeNumber = function(test) {

      var bits = QRUtil.getBCHTypeNumber(_typeNumber);

      for (var i = 0; i < 18; i += 1) {
        var mod = (!test && ( (bits >> i) & 1) == 1);
        _modules[Math.floor(i / 3)][i % 3 + _moduleCount - 8 - 3] = mod;
      }

      for (var i = 0; i < 18; i += 1) {
        var mod = (!test && ( (bits >> i) & 1) == 1);
        _modules[i % 3 + _moduleCount - 8 - 3][Math.floor(i / 3)] = mod;
      }
    };

    var setupTypeInfo = function(test, maskPattern) {

      var data = (_errorCorrectionLevel << 3) | maskPattern;
      var bits = QRUtil.getBCHTypeInfo(data);

      // vertical
      for (var i = 0; i < 15; i += 1) {

        var mod = (!test && ( (bits >> i) & 1) == 1);

        if (i < 6) {
          _modules[i][8] = mod;
        } else if (i < 8) {
          _modules[i + 1][8] = mod;
        } else {
          _modules[_moduleCount - 15 + i][8] = mod;
        }
      }

      // horizontal
      for (var i = 0; i < 15; i += 1) {

        var mod = (!test && ( (bits >> i) & 1) == 1);

        if (i < 8) {
          _modules[8][_moduleCount - i - 1] = mod;
        } else if (i < 9) {
          _modules[8][15 - i - 1 + 1] = mod;
        } else {
          _modules[8][15 - i - 1] = mod;
        }
      }

      // fixed module
      _modules[_moduleCount - 8][8] = (!test);
    };

    var mapData = function(data, maskPattern) {

      var inc = -1;
      var row = _moduleCount - 1;
      var bitIndex = 7;
      var byteIndex = 0;
      var maskFunc = QRUtil.getMaskFunction(maskPattern);

      for (var col = _moduleCount - 1; col > 0; col -= 2) {

        if (col == 6) col -= 1;

        while (true) {

          for (var c = 0; c < 2; c += 1) {

            if (_modules[row][col - c] == null) {

              var dark = false;

              if (byteIndex < data.length) {
                dark = ( ( (data[byteIndex] >>> bitIndex) & 1) == 1);
              }

              var mask = maskFunc(row, col - c);

              if (mask) {
                dark = !dark;
              }

              _modules[row][col - c] = dark;
              bitIndex -= 1;

              if (bitIndex == -1) {
                byteIndex += 1;
                bitIndex = 7;
              }
            }
          }

          row += inc;

          if (row < 0 || _moduleCount <= row) {
            row -= inc;
            inc = -inc;
            break;
          }
        }
      }
    };

    var createBytes = function(buffer, rsBlocks) {

      var offset = 0;

      var maxDcCount = 0;
      var maxEcCount = 0;

      var dcdata = new Array(rsBlocks.length);
      var ecdata = new Array(rsBlocks.length);

      for (var r = 0; r < rsBlocks.length; r += 1) {

        var dcCount = rsBlocks[r].dataCount;
        var ecCount = rsBlocks[r].totalCount - dcCount;

        maxDcCount = Math.max(maxDcCount, dcCount);
        maxEcCount = Math.max(maxEcCount, ecCount);

        dcdata[r] = new Array(dcCount);

        for (var i = 0; i < dcdata[r].length; i += 1) {
          dcdata[r][i] = 0xff & buffer.getBuffer()[i + offset];
        }
        offset += dcCount;

        var rsPoly = QRUtil.getErrorCorrectPolynomial(ecCount);
        var rawPoly = qrPolynomial(dcdata[r], rsPoly.getLength() - 1);

        var modPoly = rawPoly.mod(rsPoly);
        ecdata[r] = new Array(rsPoly.getLength() - 1);
        for (var i = 0; i < ecdata[r].length; i += 1) {
          var modIndex = i + modPoly.getLength() - ecdata[r].length;
          ecdata[r][i] = (modIndex >= 0)? modPoly.getAt(modIndex) : 0;
        }
      }

      var totalCodeCount = 0;
      for (var i = 0; i < rsBlocks.length; i += 1) {
        totalCodeCount += rsBlocks[i].totalCount;
      }

      var data = new Array(totalCodeCount);
      var index = 0;

      for (var i = 0; i < maxDcCount; i += 1) {
        for (var r = 0; r < rsBlocks.length; r += 1) {
          if (i < dcdata[r].length) {
            data[index] = dcdata[r][i];
            index += 1;
          }
        }
      }

      for (var i = 0; i < maxEcCount; i += 1) {
        for (var r = 0; r < rsBlocks.length; r += 1) {
          if (i < ecdata[r].length) {
            data[index] = ecdata[r][i];
            index += 1;
          }
        }
      }

      return data;
    };

    var createData = function(typeNumber, errorCorrectionLevel, dataList) {

      var rsBlocks = QRRSBlock.getRSBlocks(typeNumber, errorCorrectionLevel);

      var buffer = qrBitBuffer();

      for (var i = 0; i < dataList.length; i += 1) {
        var data = dataList[i];
        buffer.put(data.getMode(), 4);
        buffer.put(data.getLength(), QRUtil.getLengthInBits(data.getMode(), typeNumber) );
        data.write(buffer);
      }

      // calc num max data.
      var totalDataCount = 0;
      for (var i = 0; i < rsBlocks.length; i += 1) {
        totalDataCount += rsBlocks[i].dataCount;
      }

      if (buffer.getLengthInBits() > totalDataCount * 8) {
        throw 'code length overflow. ('
          + buffer.getLengthInBits()
          + '>'
          + totalDataCount * 8
          + ')';
      }

      // end code
      if (buffer.getLengthInBits() + 4 <= totalDataCount * 8) {
        buffer.put(0, 4);
      }

      // padding
      while (buffer.getLengthInBits() % 8 != 0) {
        buffer.putBit(false);
      }

      // padding
      while (true) {

        if (buffer.getLengthInBits() >= totalDataCount * 8) {
          break;
        }
        buffer.put(PAD0, 8);

        if (buffer.getLengthInBits() >= totalDataCount * 8) {
          break;
        }
        buffer.put(PAD1, 8);
      }

      return createBytes(buffer, rsBlocks);
    };

    _this.addData = function(data, mode) {

      mode = mode || 'Byte';

      var newData = null;

      switch(mode) {
      case 'Numeric' :
        newData = qrNumber(data);
        break;
      case 'Alphanumeric' :
        newData = qrAlphaNum(data);
        break;
      case 'Byte' :
        newData = qr8BitByte(data);
        break;
      case 'Kanji' :
        newData = qrKanji(data);
        break;
      default :
        throw 'mode:' + mode;
      }

      _dataList.push(newData);
      _dataCache = null;
    };

    _this.isDark = function(row, col) {
      if (row < 0 || _moduleCount <= row || col < 0 || _moduleCount <= col) {
        throw row + ',' + col;
      }
      return _modules[row][col];
    };

    _this.getModuleCount = function() {
      return _moduleCount;
    };

    _this.make = function() {
      if (_typeNumber < 1) {
        var typeNumber = 1;

        for (; typeNumber < 40; typeNumber++) {
          var rsBlocks = QRRSBlock.getRSBlocks(typeNumber, _errorCorrectionLevel);
          var buffer = qrBitBuffer();

          for (var i = 0; i < _dataList.length; i++) {
            var data = _dataList[i];
            buffer.put(data.getMode(), 4);
            buffer.put(data.getLength(), QRUtil.getLengthInBits(data.getMode(), typeNumber) );
            data.write(buffer);
          }

          var totalDataCount = 0;
          for (var i = 0; i < rsBlocks.length; i++) {
            totalDataCount += rsBlocks[i].dataCount;
          }

          if (buffer.getLengthInBits() <= totalDataCount * 8) {
            break;
          }
        }

        _typeNumber = typeNumber;
      }

      makeImpl(false, getBestMaskPattern() );
    };

    _this.createTableTag = function(cellSize, margin) {

      cellSize = cellSize || 2;
      margin = (typeof margin == 'undefined')? cellSize * 4 : margin;

      var qrHtml = '';

      qrHtml += '<table style="';
      qrHtml += ' border-width: 0px; border-style: none;';
      qrHtml += ' border-collapse: collapse;';
      qrHtml += ' padding: 0px; margin: ' + margin + 'px;';
      qrHtml += '">';
      qrHtml += '<tbody>';

      for (var r = 0; r < _this.getModuleCount(); r += 1) {

        qrHtml += '<tr>';

        for (var c = 0; c < _this.getModuleCount(); c += 1) {
          qrHtml += '<td style="';
          qrHtml += ' border-width: 0px; border-style: none;';
          qrHtml += ' border-collapse: collapse;';
          qrHtml += ' padding: 0px; margin: 0px;';
          qrHtml += ' width: ' + cellSize + 'px;';
          qrHtml += ' height: ' + cellSize + 'px;';
          qrHtml += ' background-color: ';
          qrHtml += _this.isDark(r, c)? '#000000' : '#ffffff';
          qrHtml += ';';
          qrHtml += '"/>';
        }

        qrHtml += '</tr>';
      }

      qrHtml += '</tbody>';
      qrHtml += '</table>';

      return qrHtml;
    };

    _this.createSvgTag = function(cellSize, margin, alt, title) {

      var opts = {};
      if (typeof arguments[0] == 'object') {
        // Called by options.
        opts = arguments[0];
        // overwrite cellSize and margin.
        cellSize = opts.cellSize;
        margin = opts.margin;
        alt = opts.alt;
        title = opts.title;
      }

      cellSize = cellSize || 2;
      margin = (typeof margin == 'undefined')? cellSize * 4 : margin;

      // Compose alt property surrogate
      alt = (typeof alt === 'string') ? {text: alt} : alt || {};
      alt.text = alt.text || null;
      alt.id = (alt.text) ? alt.id || 'qrcode-description' : null;

      // Compose title property surrogate
      title = (typeof title === 'string') ? {text: title} : title || {};
      title.text = title.text || null;
      title.id = (title.text) ? title.id || 'qrcode-title' : null;

      var size = _this.getModuleCount() * cellSize + margin * 2;
      var c, mc, r, mr, qrSvg='', rect;

      rect = 'l' + cellSize + ',0 0,' + cellSize +
        ' -' + cellSize + ',0 0,-' + cellSize + 'z ';

      qrSvg += '<svg version="1.1" xmlns="http://www.w3.org/2000/svg"';
      qrSvg += !opts.scalable ? ' width="' + size + 'px" height="' + size + 'px"' : '';
      qrSvg += ' viewBox="0 0 ' + size + ' ' + size + '" ';
      qrSvg += ' preserveAspectRatio="xMinYMin meet"';
      qrSvg += (title.text || alt.text) ? ' role="img" aria-labelledby="' +
          escapeXml([title.id, alt.id].join(' ').trim() ) + '"' : '';
      qrSvg += '>';
      qrSvg += (title.text) ? '<title id="' + escapeXml(title.id) + '">' +
          escapeXml(title.text) + '</title>' : '';
      qrSvg += (alt.text) ? '<description id="' + escapeXml(alt.id) + '">' +
          escapeXml(alt.text) + '</description>' : '';
      qrSvg += '<rect width="100%" height="100%" fill="white" cx="0" cy="0"/>';
      qrSvg += '<path d="';

      for (r = 0; r < _this.getModuleCount(); r += 1) {
        mr = r * cellSize + margin;
        for (c = 0; c < _this.getModuleCount(); c += 1) {
          if (_this.isDark(r, c) ) {
            mc = c*cellSize+margin;
            qrSvg += 'M' + mc + ',' + mr + rect;
          }
        }
      }

      qrSvg += '" stroke="transparent" fill="black"/>';
      qrSvg += '</svg>';

      return qrSvg;
    };

    _this.createDataURL = function(cellSize, margin) {

      cellSize = cellSize || 2;
      margin = (typeof margin == 'undefined')? cellSize * 4 : margin;

      var size = _this.getModuleCount() * cellSize + margin * 2;
      var min = margin;
      var max = size - margin;

      return createDataURL(size, size, function(x, y) {
        if (min <= x && x < max && min <= y && y < max) {
          var c = Math.floor( (x - min) / cellSize);
          var r = Math.floor( (y - min) / cellSize);
          return _this.isDark(r, c)? 0 : 1;
        } else {
          return 1;
        }
      } );
    };

    _this.createImgTag = function(cellSize, margin, alt) {

      cellSize = cellSize || 2;
      margin = (typeof margin == 'undefined')? cellSize * 4 : margin;

      var size = _this.getModuleCount() * cellSize + margin * 2;

      var img = '';
      img += '<img';
      img += '\u0020src="';
      img += _this.createDataURL(cellSize, margin);
      img += '"';
      img += '\u0020width="';
      img += size;
      img += '"';
      img += '\u0020height="';
      img += size;
      img += '"';
      if (alt) {
        img += '\u0020alt="';
        img += escapeXml(alt);
        img += '"';
      }
      img += '/>';

      return img;
    };

    var escapeXml = function(s) {
      var escaped = '';
      for (var i = 0; i < s.length; i += 1) {
        var c = s.charAt(i);
        switch(c) {
        case '<': escaped += '&lt;'; break;
        case '>': escaped += '&gt;'; break;
        case '&': escaped += '&amp;'; break;
        case '"': escaped += '&quot;'; break;
        default : escaped += c; break;
        }
      }
      return escaped;
    };

    var _createHalfASCII = function(margin) {
      var cellSize = 1;
      margin = (typeof margin == 'undefined')? cellSize * 2 : margin;

      var size = _this.getModuleCount() * cellSize + margin * 2;
      var min = margin;
      var max = size - margin;

      var y, x, r1, r2, p;

      var blocks = {
        '██': '█',
        '█ ': '▀',
        ' █': '▄',
        '  ': ' '
      };

      var blocksLastLineNoMargin = {
        '██': '▀',
        '█ ': '▀',
        ' █': ' ',
        '  ': ' '
      };

      var ascii = '';
      for (y = 0; y < size; y += 2) {
        r1 = Math.floor((y - min) / cellSize);
        r2 = Math.floor((y + 1 - min) / cellSize);
        for (x = 0; x < size; x += 1) {
          p = '█';

          if (min <= x && x < max && min <= y && y < max && _this.isDark(r1, Math.floor((x - min) / cellSize))) {
            p = ' ';
          }

          if (min <= x && x < max && min <= y+1 && y+1 < max && _this.isDark(r2, Math.floor((x - min) / cellSize))) {
            p += ' ';
          }
          else {
            p += '█';
          }

          // Output 2 characters per pixel, to create full square. 1 character per pixels gives only half width of square.
          ascii += (margin < 1 && y+1 >= max) ? blocksLastLineNoMargin[p] : blocks[p];
        }

        ascii += '\n';
      }

      if (size % 2 && margin > 0) {
        return ascii.substring(0, ascii.length - size - 1) + Array(size+1).join('▀');
      }

      return ascii.substring(0, ascii.length-1);
    };

    _this.createASCII = function(cellSize, margin) {
      cellSize = cellSize || 1;

      if (cellSize < 2) {
        return _createHalfASCII(margin);
      }

      cellSize -= 1;
      margin = (typeof margin == 'undefined')? cellSize * 2 : margin;

      var size = _this.getModuleCount() * cellSize + margin * 2;
      var min = margin;
      var max = size - margin;

      var y, x, r, p;

      var white = Array(cellSize+1).join('██');
      var black = Array(cellSize+1).join('  ');

      var ascii = '';
      var line = '';
      for (y = 0; y < size; y += 1) {
        r = Math.floor( (y - min) / cellSize);
        line = '';
        for (x = 0; x < size; x += 1) {
          p = 1;

          if (min <= x && x < max && min <= y && y < max && _this.isDark(r, Math.floor((x - min) / cellSize))) {
            p = 0;
          }

          // Output 2 characters per pixel, to create full square. 1 character per pixels gives only half width of square.
          line += p ? white : black;
        }

        for (r = 0; r < cellSize; r += 1) {
          ascii += line + '\n';
        }
      }

      return ascii.substring(0, ascii.length-1);
    };

    _this.renderTo2dContext = function(context, cellSize) {
      cellSize = cellSize || 2;
      var length = _this.getModuleCount();
      for (var row = 0; row < length; row++) {
        for (var col = 0; col < length; col++) {
          context.fillStyle = _this.isDark(row, col) ? 'black' : 'white';
          context.fillRect(row * cellSize, col * cellSize, cellSize, cellSize);
        }
      }
    }

    return _this;
  };

  //---------------------------------------------------------------------
  // qrcode.stringToBytes
  //---------------------------------------------------------------------

  qrcode.stringToBytesFuncs = {
    'default' : function(s) {
      var bytes = [];
      for (var i = 0; i < s.length; i += 1) {
        var c = s.charCodeAt(i);
        bytes.push(c & 0xff);
      }
      return bytes;
    }
  };

  qrcode.stringToBytes = qrcode.stringToBytesFuncs['default'];

  //---------------------------------------------------------------------
  // qrcode.createStringToBytes
  //---------------------------------------------------------------------

  /**
   * @param unicodeData base64 string of byte array.
   * [16bit Unicode],[16bit Bytes], ...
   * @param numChars
   */
  qrcode.createStringToBytes = function(unicodeData, numChars) {

    // create conversion map.

    var unicodeMap = function() {

      var bin = base64DecodeInputStream(unicodeData);
      var read = function() {
        var b = bin.read();
        if (b == -1) throw 'eof';
        return b;
      };

      var count = 0;
      var unicodeMap = {};
      while (true) {
        var b0 = bin.read();
        if (b0 == -1) break;
        var b1 = read();
        var b2 = read();
        var b3 = read();
        var k = String.fromCharCode( (b0 << 8) | b1);
        var v = (b2 << 8) | b3;
        unicodeMap[k] = v;
        count += 1;
      }
      if (count != numChars) {
        throw count + ' != ' + numChars;
      }

      return unicodeMap;
    }();

    var unknownChar = '?'.charCodeAt(0);

    return function(s) {
      var bytes = [];
      for (var i = 0; i < s.length; i += 1) {
        var c = s.charCodeAt(i);
        if (c < 128) {
          bytes.push(c);
        } else {
          var b = unicodeMap[s.charAt(i)];
          if (typeof b == 'number') {
            if ( (b & 0xff) == b) {
              // 1byte
              bytes.push(b);
            } else {
              // 2bytes
              bytes.push(b >>> 8);
              bytes.push(b & 0xff);
            }
          } else {
            bytes.push(unknownChar);
          }
        }
      }
      return bytes;
    };
  };

  //---------------------------------------------------------------------
  // QRMode
  //---------------------------------------------------------------------

  var QRMode = {
    MODE_NUMBER :    1 << 0,
    MODE_ALPHA_NUM : 1 << 1,
    MODE_8BIT_BYTE : 1 << 2,
    MODE_KANJI :     1 << 3
  };

  //---------------------------------------------------------------------
  // QRErrorCorrectionLevel
  //---------------------------------------------------------------------

  var QRErrorCorrectionLevel = {
    L : 1,
    M : 0,
    Q : 3,
    H : 2
  };

  //---------------------------------------------------------------------
  // QRMaskPattern
  //---------------------------------------------------------------------

  var QRMaskPattern = {
    PATTERN000 : 0,
    PATTERN001 : 1,
    PATTERN010 : 2,
    PATTERN011 : 3,
    PATTERN100 : 4,
    PATTERN101 : 5,
    PATTERN110 : 6,
    PATTERN111 : 7
  };

  //---------------------------------------------------------------------
  // QRUtil
  //---------------------------------------------------------------------

  var QRUtil = function() {

    var PATTERN_POSITION_TABLE = [
      [],
      [6, 18],
      [6, 22],
      [6, 26],
      [6, 30],
      [6, 34],
      [6, 22, 38],
      [6, 24, 42],
      [6, 26, 46],
      [6, 28, 50],
      [6, 30, 54],
      [6, 32, 58],
      [6, 34, 62],
      [6, 26, 46, 66],
      [6, 26, 48, 70],
      [6, 26, 50, 74],
      [6, 30, 54, 78],
      [6, 30, 56, 82],
      [6, 30, 58, 86],
      [6, 34, 62, 90],
      [6, 28, 50, 72, 94],
      [6, 26, 50, 74, 98],
      [6, 30, 54, 78, 102],
      [6, 28, 54, 80, 106],
      [6, 32, 58, 84, 110],
      [6, 30, 58, 86, 114],
      [6, 34, 62, 90, 118],
      [6, 26, 50, 74, 98, 122],
      [6, 30, 54, 78, 102, 126],
      [6, 26, 52, 78, 104, 130],
      [6, 30, 56, 82, 108, 134],
      [6, 34, 60, 86, 112, 138],
      [6, 30, 58, 86, 114, 142],
      [6, 34, 62, 90, 118, 146],
      [6, 30, 54, 78, 102, 126, 150],
      [6, 24, 50, 76, 102, 128, 154],
      [6, 28, 54, 80, 106, 132, 158],
      [6, 32, 58, 84, 110, 136, 162],
      [6, 26, 54, 82, 110, 138, 166],
      [6, 30, 58, 86, 114, 142, 170]
    ];
    var G15 = (1 << 10) | (1 << 8) | (1 << 5) | (1 << 4) | (1 << 2) | (1 << 1) | (1 << 0);
    var G18 = (1 << 12) | (1 << 11) | (1 << 10) | (1 << 9) | (1 << 8) | (1 << 5) | (1 << 2) | (1 << 0);
    var G15_MASK = (1 << 14) | (1 << 12) | (1 << 10) | (1 << 4) | (1 << 1);

    var _this = {};

    var getBCHDigit = function(data) {
      var digit = 0;
      while (data != 0) {
        digit += 1;
        data >>>= 1;
      }
      return digit;
    };

    _this.getBCHTypeInfo = function(data) {
      var d = data << 10;
      while (getBCHDigit(d) - getBCHDigit(G15) >= 0) {
        d ^= (G15 << (getBCHDigit(d) - getBCHDigit(G15) ) );
      }
      return ( (data << 10) | d) ^ G15_MASK;
    };

    _this.getBCHTypeNumber = function(data) {
      var d = data << 12;
      while (getBCHDigit(d) - getBCHDigit(G18) >= 0) {
        d ^= (G18 << (getBCHDigit(d) - getBCHDigit(G18) ) );
      }
      return (data << 12) | d;
    };

    _this.getPatternPosition = function(typeNumber) {
      return PATTERN_POSITION_TABLE[typeNumber - 1];
    };

    _this.getMaskFunction = function(maskPattern) {

      switch (maskPattern) {

      case QRMaskPattern.PATTERN000 :
        return function(i, j) { return (i + j) % 2 == 0; };
      case QRMaskPattern.PATTERN001 :
        return function(i, j) { return i % 2 == 0; };
      case QRMaskPattern.PATTERN010 :
        return function(i, j) { return j % 3 == 0; };
      case QRMaskPattern.PATTERN011 :
        return function(i, j) { return (i + j) % 3 == 0; };
      case QRMaskPattern.PATTERN100 :
        return function(i, j) { return (Math.floor(i / 2) + Math.floor(j / 3) ) % 2 == 0; };
      case QRMaskPattern.PATTERN101 :
        return function(i, j) { return (i * j) % 2 + (i * j) % 3 == 0; };
      case QRMaskPattern.PATTERN110 :
        return function(i, j) { return ( (i * j) % 2 + (i * j) % 3) % 2 == 0; };
      case QRMaskPattern.PATTERN111 :
        return function(i, j) { return ( (i * j) % 3 + (i + j) % 2) % 2 == 0; };

      default :
        throw 'bad maskPattern:' + maskPattern;
      }
    };

    _this.getErrorCorrectPolynomial = function(errorCorrectLength) {
      var a = qrPolynomial([1], 0);
      for (var i = 0; i < errorCorrectLength; i += 1) {
        a = a.multiply(qrPolynomial([1, QRMath.gexp(i)], 0) );
      }
      return a;
    };

    _this.getLengthInBits = function(mode, type) {

      if (1 <= type && type < 10) {

        // 1 - 9

        switch(mode) {
        case QRMode.MODE_NUMBER    : return 10;
        case QRMode.MODE_ALPHA_NUM : return 9;
        case QRMode.MODE_8BIT_BYTE : return 8;
        case QRMode.MODE_KANJI     : return 8;
        default :
          throw 'mode:' + mode;
        }

      } else if (type < 27) {

        // 10 - 26

        switch(mode) {
        case QRMode.MODE_NUMBER    : return 12;
        case QRMode.MODE_ALPHA_NUM : return 11;
        case QRMode.MODE_8BIT_BYTE : return 16;
        case QRMode.MODE_KANJI     : return 10;
        default :
          throw 'mode:' + mode;
        }

      } else if (type < 41) {

        // 27 - 40

        switch(mode) {
        case QRMode.MODE_NUMBER    : return 14;
        case QRMode.MODE_ALPHA_NUM : return 13;
        case QRMode.MODE_8BIT_BYTE : return 16;
        case QRMode.MODE_KANJI     : return 12;
        default :
          throw 'mode:' + mode;
        }

      } else {
        throw 'type:' + type;
      }
    };

    _this.getLostPoint = function(qrcode) {

      var moduleCount = qrcode.getModuleCount();

      var lostPoint = 0;

      // LEVEL1

      for (var row = 0; row < moduleCount; row += 1) {
        for (var col = 0; col < moduleCount; col += 1) {

          var sameCount = 0;
          var dark = qrcode.isDark(row, col);

          for (var r = -1; r <= 1; r += 1) {

            if (row + r < 0 || moduleCount <= row + r) {
              continue;
            }

            for (var c = -1; c <= 1; c += 1) {

              if (col + c < 0 || moduleCount <= col + c) {
                continue;
              }

              if (r == 0 && c == 0) {
                continue;
              }

              if (dark == qrcode.isDark(row + r, col + c) ) {
                sameCount += 1;
              }
            }
          }

          if (sameCount > 5) {
            lostPoint += (3 + sameCount - 5);
          }
        }
      };

      // LEVEL2

      for (var row = 0; row < moduleCount - 1; row += 1) {
        for (var col = 0; col < moduleCount - 1; col += 1) {
          var count = 0;
          if (qrcode.isDark(row, col) ) count += 1;
          if (qrcode.isDark(row + 1, col) ) count += 1;
          if (qrcode.isDark(row, col + 1) ) count += 1;
          if (qrcode.isDark(row + 1, col + 1) ) count += 1;
          if (count == 0 || count == 4) {
            lostPoint += 3;
          }
        }
      }

      // LEVEL3

      for (var row = 0; row < moduleCount; row += 1) {
        for (var col = 0; col < moduleCount - 6; col += 1) {
          if (qrcode.isDark(row, col)
              && !qrcode.isDark(row, col + 1)
              &&  qrcode.isDark(row, col + 2)
              &&  qrcode.isDark(row, col + 3)
              &&  qrcode.isDark(row, col + 4)
              && !qrcode.isDark(row, col + 5)
              &&  qrcode.isDark(row, col + 6) ) {
            lostPoint += 40;
          }
        }
      }

      for (var col = 0; col < moduleCount; col += 1) {
        for (var row = 0; row < moduleCount - 6; row += 1) {
          if (qrcode.isDark(row, col)
              && !qrcode.isDark(row + 1, col)
              &&  qrcode.isDark(row + 2, col)
              &&  qrcode.isDark(row + 3, col)
              &&  qrcode.isDark(row + 4, col)
              && !qrcode.isDark(row + 5, col)
              &&  qrcode.isDark(row + 6, col) ) {
            lostPoint += 40;
          }
        }
      }

      // LEVEL4

      var darkCount = 0;

      for (var col = 0; col < moduleCount; col += 1) {
        for (var row = 0; row < moduleCount; row += 1) {
          if (qrcode.isDark(row, col) ) {
            darkCount += 1;
          }
        }
      }

      var ratio = Math.abs(100 * darkCount / moduleCount / moduleCount - 50) / 5;
      lostPoint += ratio * 10;

      return lostPoint;
    };

    return _this;
  }();

  //---------------------------------------------------------------------
  // QRMath
  //---------------------------------------------------------------------

  var QRMath = function() {

    var EXP_TABLE = new Array(256);
    var LOG_TABLE = new Array(256);

    // initialize tables
    for (var i = 0; i < 8; i += 1) {
      EXP_TABLE[i] = 1 << i;
    }
    for (var i = 8; i < 256; i += 1) {
      EXP_TABLE[i] = EXP_TABLE[i - 4]
        ^ EXP_TABLE[i - 5]
        ^ EXP_TABLE[i - 6]
        ^ EXP_TABLE[i - 8];
    }
    for (var i = 0; i < 255; i += 1) {
      LOG_TABLE[EXP_TABLE[i] ] = i;
    }

    var _this = {};

    _this.glog = function(n) {

      if (n < 1) {
        throw 'glog(' + n + ')';
      }

      return LOG_TABLE[n];
    };

    _this.gexp = function(n) {

      while (n < 0) {
        n += 255;
      }

      while (n >= 256) {
        n -= 255;
      }

      return EXP_TABLE[n];
    };

    return _this;
  }();

  //---------------------------------------------------------------------
  // qrPolynomial
  //---------------------------------------------------------------------

  function qrPolynomial(num, shift) {

    if (typeof num.length == 'undefined') {
      throw num.length + '/' + shift;
    }

    var _num = function() {
      var offset = 0;
      while (offset < num.length && num[offset] == 0) {
        offset += 1;
      }
      var _num = new Array(num.length - offset + shift);
      for (var i = 0; i < num.length - offset; i += 1) {
        _num[i] = num[i + offset];
      }
      return _num;
    }();

    var _this = {};

    _this.getAt = function(index) {
      return _num[index];
    };

    _this.getLength = function() {
      return _num.length;
    };

    _this.multiply = function(e) {

      var num = new Array(_this.getLength() + e.getLength() - 1);

      for (var i = 0; i < _this.getLength(); i += 1) {
        for (var j = 0; j < e.getLength(); j += 1) {
          num[i + j] ^= QRMath.gexp(QRMath.glog(_this.getAt(i) ) + QRMath.glog(e.getAt(j) ) );
        }
      }

      return qrPolynomial(num, 0);
    };

    _this.mod = function(e) {

      if (_this.getLength() - e.getLength() < 0) {
        return _this;
      }

      var ratio = QRMath.glog(_this.getAt(0) ) - QRMath.glog(e.getAt(0) );

      var num = new Array(_this.getLength() );
      for (var i = 0; i < _this.getLength(); i += 1) {
        num[i] = _this.getAt(i);
      }

      for (var i = 0; i < e.getLength(); i += 1) {
        num[i] ^= QRMath.gexp(QRMath.glog(e.getAt(i) ) + ratio);
      }

      // recursive call
      return qrPolynomial(num, 0).mod(e);
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // QRRSBlock
  //---------------------------------------------------------------------

  var QRRSBlock = function() {

    var RS_BLOCK_TABLE = [

      // L
      // M
      // Q
      // H

      // 1
      [1, 26, 19],
      [1, 26, 16],
      [1, 26, 13],
      [1, 26, 9],

      // 2
      [1, 44, 34],
      [1, 44, 28],
      [1, 44, 22],
      [1, 44, 16],

      // 3
      [1, 70, 55],
      [1, 70, 44],
      [2, 35, 17],
      [2, 35, 13],

      // 4
      [1, 100, 80],
      [2, 50, 32],
      [2, 50, 24],
      [4, 25, 9],

      // 5
      [1, 134, 108],
      [2, 67, 43],
      [2, 33, 15, 2, 34, 16],
      [2, 33, 11, 2, 34, 12],

      // 6
      [2, 86, 68],
      [4, 43, 27],
      [4, 43, 19],
      [4, 43, 15],

      // 7
      [2, 98, 78],
      [4, 49, 31],
      [2, 32, 14, 4, 33, 15],
      [4, 39, 13, 1, 40, 14],

      // 8
      [2, 121, 97],
      [2, 60, 38, 2, 61, 39],
      [4, 40, 18, 2, 41, 19],
      [4, 40, 14, 2, 41, 15],

      // 9
      [2, 146, 116],
      [3, 58, 36, 2, 59, 37],
      [4, 36, 16, 4, 37, 17],
      [4, 36, 12, 4, 37, 13],

      // 10
      [2, 86, 68, 2, 87, 69],
      [4, 69, 43, 1, 70, 44],
      [6, 43, 19, 2, 44, 20],
      [6, 43, 15, 2, 44, 16],

      // 11
      [4, 101, 81],
      [1, 80, 50, 4, 81, 51],
      [4, 50, 22, 4, 51, 23],
      [3, 36, 12, 8, 37, 13],

      // 12
      [2, 116, 92, 2, 117, 93],
      [6, 58, 36, 2, 59, 37],
      [4, 46, 20, 6, 47, 21],
      [7, 42, 14, 4, 43, 15],

      // 13
      [4, 133, 107],
      [8, 59, 37, 1, 60, 38],
      [8, 44, 20, 4, 45, 21],
      [12, 33, 11, 4, 34, 12],

      // 14
      [3, 145, 115, 1, 146, 116],
      [4, 64, 40, 5, 65, 41],
      [11, 36, 16, 5, 37, 17],
      [11, 36, 12, 5, 37, 13],

      // 15
      [5, 109, 87, 1, 110, 88],
      [5, 65, 41, 5, 66, 42],
      [5, 54, 24, 7, 55, 25],
      [11, 36, 12, 7, 37, 13],

      // 16
      [5, 122, 98, 1, 123, 99],
      [7, 73, 45, 3, 74, 46],
      [15, 43, 19, 2, 44, 20],
      [3, 45, 15, 13, 46, 16],

      // 17
      [1, 135, 107, 5, 136, 108],
      [10, 74, 46, 1, 75, 47],
      [1, 50, 22, 15, 51, 23],
      [2, 42, 14, 17, 43, 15],

      // 18
      [5, 150, 120, 1, 151, 121],
      [9, 69, 43, 4, 70, 44],
      [17, 50, 22, 1, 51, 23],
      [2, 42, 14, 19, 43, 15],

      // 19
      [3, 141, 113, 4, 142, 114],
      [3, 70, 44, 11, 71, 45],
      [17, 47, 21, 4, 48, 22],
      [9, 39, 13, 16, 40, 14],

      // 20
      [3, 135, 107, 5, 136, 108],
      [3, 67, 41, 13, 68, 42],
      [15, 54, 24, 5, 55, 25],
      [15, 43, 15, 10, 44, 16],

      // 21
      [4, 144, 116, 4, 145, 117],
      [17, 68, 42],
      [17, 50, 22, 6, 51, 23],
      [19, 46, 16, 6, 47, 17],

      // 22
      [2, 139, 111, 7, 140, 112],
      [17, 74, 46],
      [7, 54, 24, 16, 55, 25],
      [34, 37, 13],

      // 23
      [4, 151, 121, 5, 152, 122],
      [4, 75, 47, 14, 76, 48],
      [11, 54, 24, 14, 55, 25],
      [16, 45, 15, 14, 46, 16],

      // 24
      [6, 147, 117, 4, 148, 118],
      [6, 73, 45, 14, 74, 46],
      [11, 54, 24, 16, 55, 25],
      [30, 46, 16, 2, 47, 17],

      // 25
      [8, 132, 106, 4, 133, 107],
      [8, 75, 47, 13, 76, 48],
      [7, 54, 24, 22, 55, 25],
      [22, 45, 15, 13, 46, 16],

      // 26
      [10, 142, 114, 2, 143, 115],
      [19, 74, 46, 4, 75, 47],
      [28, 50, 22, 6, 51, 23],
      [33, 46, 16, 4, 47, 17],

      // 27
      [8, 152, 122, 4, 153, 123],
      [22, 73, 45, 3, 74, 46],
      [8, 53, 23, 26, 54, 24],
      [12, 45, 15, 28, 46, 16],

      // 28
      [3, 147, 117, 10, 148, 118],
      [3, 73, 45, 23, 74, 46],
      [4, 54, 24, 31, 55, 25],
      [11, 45, 15, 31, 46, 16],

      // 29
      [7, 146, 116, 7, 147, 117],
      [21, 73, 45, 7, 74, 46],
      [1, 53, 23, 37, 54, 24],
      [19, 45, 15, 26, 46, 16],

      // 30
      [5, 145, 115, 10, 146, 116],
      [19, 75, 47, 10, 76, 48],
      [15, 54, 24, 25, 55, 25],
      [23, 45, 15, 25, 46, 16],

      // 31
      [13, 145, 115, 3, 146, 116],
      [2, 74, 46, 29, 75, 47],
      [42, 54, 24, 1, 55, 25],
      [23, 45, 15, 28, 46, 16],

      // 32
      [17, 145, 115],
      [10, 74, 46, 23, 75, 47],
      [10, 54, 24, 35, 55, 25],
      [19, 45, 15, 35, 46, 16],

      // 33
      [17, 145, 115, 1, 146, 116],
      [14, 74, 46, 21, 75, 47],
      [29, 54, 24, 19, 55, 25],
      [11, 45, 15, 46, 46, 16],

      // 34
      [13, 145, 115, 6, 146, 116],
      [14, 74, 46, 23, 75, 47],
      [44, 54, 24, 7, 55, 25],
      [59, 46, 16, 1, 47, 17],

      // 35
      [12, 151, 121, 7, 152, 122],
      [12, 75, 47, 26, 76, 48],
      [39, 54, 24, 14, 55, 25],
      [22, 45, 15, 41, 46, 16],

      // 36
      [6, 151, 121, 14, 152, 122],
      [6, 75, 47, 34, 76, 48],
      [46, 54, 24, 10, 55, 25],
      [2, 45, 15, 64, 46, 16],

      // 37
      [17, 152, 122, 4, 153, 123],
      [29, 74, 46, 14, 75, 47],
      [49, 54, 24, 10, 55, 25],
      [24, 45, 15, 46, 46, 16],

      // 38
      [4, 152, 122, 18, 153, 123],
      [13, 74, 46, 32, 75, 47],
      [48, 54, 24, 14, 55, 25],
      [42, 45, 15, 32, 46, 16],

      // 39
      [20, 147, 117, 4, 148, 118],
      [40, 75, 47, 7, 76, 48],
      [43, 54, 24, 22, 55, 25],
      [10, 45, 15, 67, 46, 16],

      // 40
      [19, 148, 118, 6, 149, 119],
      [18, 75, 47, 31, 76, 48],
      [34, 54, 24, 34, 55, 25],
      [20, 45, 15, 61, 46, 16]
    ];

    var qrRSBlock = function(totalCount, dataCount) {
      var _this = {};
      _this.totalCount = totalCount;
      _this.dataCount = dataCount;
      return _this;
    };

    var _this = {};

    var getRsBlockTable = function(typeNumber, errorCorrectionLevel) {

      switch(errorCorrectionLevel) {
      case QRErrorCorrectionLevel.L :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 0];
      case QRErrorCorrectionLevel.M :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 1];
      case QRErrorCorrectionLevel.Q :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 2];
      case QRErrorCorrectionLevel.H :
        return RS_BLOCK_TABLE[(typeNumber - 1) * 4 + 3];
      default :
        return undefined;
      }
    };

    _this.getRSBlocks = function(typeNumber, errorCorrectionLevel) {

      var rsBlock = getRsBlockTable(typeNumber, errorCorrectionLevel);

      if (typeof rsBlock == 'undefined') {
        throw 'bad rs block @ typeNumber:' + typeNumber +
            '/errorCorrectionLevel:' + errorCorrectionLevel;
      }

      var length = rsBlock.length / 3;

      var list = [];

      for (var i = 0; i < length; i += 1) {

        var count = rsBlock[i * 3 + 0];
        var totalCount = rsBlock[i * 3 + 1];
        var dataCount = rsBlock[i * 3 + 2];

        for (var j = 0; j < count; j += 1) {
          list.push(qrRSBlock(totalCount, dataCount) );
        }
      }

      return list;
    };

    return _this;
  }();

  //---------------------------------------------------------------------
  // qrBitBuffer
  //---------------------------------------------------------------------

  var qrBitBuffer = function() {

    var _buffer = [];
    var _length = 0;

    var _this = {};

    _this.getBuffer = function() {
      return _buffer;
    };

    _this.getAt = function(index) {
      var bufIndex = Math.floor(index / 8);
      return ( (_buffer[bufIndex] >>> (7 - index % 8) ) & 1) == 1;
    };

    _this.put = function(num, length) {
      for (var i = 0; i < length; i += 1) {
        _this.putBit( ( (num >>> (length - i - 1) ) & 1) == 1);
      }
    };

    _this.getLengthInBits = function() {
      return _length;
    };

    _this.putBit = function(bit) {

      var bufIndex = Math.floor(_length / 8);
      if (_buffer.length <= bufIndex) {
        _buffer.push(0);
      }

      if (bit) {
        _buffer[bufIndex] |= (0x80 >>> (_length % 8) );
      }

      _length += 1;
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qrNumber
  //---------------------------------------------------------------------

  var qrNumber = function(data) {

    var _mode = QRMode.MODE_NUMBER;
    var _data = data;

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return _data.length;
    };

    _this.write = function(buffer) {

      var data = _data;

      var i = 0;

      while (i + 2 < data.length) {
        buffer.put(strToNum(data.substring(i, i + 3) ), 10);
        i += 3;
      }

      if (i < data.length) {
        if (data.length - i == 1) {
          buffer.put(strToNum(data.substring(i, i + 1) ), 4);
        } else if (data.length - i == 2) {
          buffer.put(strToNum(data.substring(i, i + 2) ), 7);
        }
      }
    };

    var strToNum = function(s) {
      var num = 0;
      for (var i = 0; i < s.length; i += 1) {
        num = num * 10 + chatToNum(s.charAt(i) );
      }
      return num;
    };

    var chatToNum = function(c) {
      if ('0' <= c && c <= '9') {
        return c.charCodeAt(0) - '0'.charCodeAt(0);
      }
      throw 'illegal char :' + c;
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qrAlphaNum
  //---------------------------------------------------------------------

  var qrAlphaNum = function(data) {

    var _mode = QRMode.MODE_ALPHA_NUM;
    var _data = data;

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return _data.length;
    };

    _this.write = function(buffer) {

      var s = _data;

      var i = 0;

      while (i + 1 < s.length) {
        buffer.put(
          getCode(s.charAt(i) ) * 45 +
          getCode(s.charAt(i + 1) ), 11);
        i += 2;
      }

      if (i < s.length) {
        buffer.put(getCode(s.charAt(i) ), 6);
      }
    };

    var getCode = function(c) {

      if ('0' <= c && c <= '9') {
        return c.charCodeAt(0) - '0'.charCodeAt(0);
      } else if ('A' <= c && c <= 'Z') {
        return c.charCodeAt(0) - 'A'.charCodeAt(0) + 10;
      } else {
        switch (c) {
        case ' ' : return 36;
        case '$' : return 37;
        case '%' : return 38;
        case '*' : return 39;
        case '+' : return 40;
        case '-' : return 41;
        case '.' : return 42;
        case '/' : return 43;
        case ':' : return 44;
        default :
          throw 'illegal char :' + c;
        }
      }
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qr8BitByte
  //---------------------------------------------------------------------

  var qr8BitByte = function(data) {

    var _mode = QRMode.MODE_8BIT_BYTE;
    var _data = data;
    var _bytes = qrcode.stringToBytes(data);

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return _bytes.length;
    };

    _this.write = function(buffer) {
      for (var i = 0; i < _bytes.length; i += 1) {
        buffer.put(_bytes[i], 8);
      }
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // qrKanji
  //---------------------------------------------------------------------

  var qrKanji = function(data) {

    var _mode = QRMode.MODE_KANJI;
    var _data = data;

    var stringToBytes = qrcode.stringToBytesFuncs['SJIS'];
    if (!stringToBytes) {
      throw 'sjis not supported.';
    }
    !function(c, code) {
      // self test for sjis support.
      var test = stringToBytes(c);
      if (test.length != 2 || ( (test[0] << 8) | test[1]) != code) {
        throw 'sjis not supported.';
      }
    }('\u53cb', 0x9746);

    var _bytes = stringToBytes(data);

    var _this = {};

    _this.getMode = function() {
      return _mode;
    };

    _this.getLength = function(buffer) {
      return ~~(_bytes.length / 2);
    };

    _this.write = function(buffer) {

      var data = _bytes;

      var i = 0;

      while (i + 1 < data.length) {

        var c = ( (0xff & data[i]) << 8) | (0xff & data[i + 1]);

        if (0x8140 <= c && c <= 0x9FFC) {
          c -= 0x8140;
        } else if (0xE040 <= c && c <= 0xEBBF) {
          c -= 0xC140;
        } else {
          throw 'illegal char at ' + (i + 1) + '/' + c;
        }

        c = ( (c >>> 8) & 0xff) * 0xC0 + (c & 0xff);

        buffer.put(c, 13);

        i += 2;
      }

      if (i < data.length) {
        throw 'illegal char at ' + (i + 1);
      }
    };

    return _this;
  };

  //=====================================================================
  // GIF Support etc.
  //

  //---------------------------------------------------------------------
  // byteArrayOutputStream
  //---------------------------------------------------------------------

  var byteArrayOutputStream = function() {

    var _bytes = [];

    var _this = {};

    _this.writeByte = function(b) {
      _bytes.push(b & 0xff);
    };

    _this.writeShort = function(i) {
      _this.writeByte(i);
      _this.writeByte(i >>> 8);
    };

    _this.writeBytes = function(b, off, len) {
      off = off || 0;
      len = len || b.length;
      for (var i = 0; i < len; i += 1) {
        _this.writeByte(b[i + off]);
      }
    };

    _this.writeString = function(s) {
      for (var i = 0; i < s.length; i += 1) {
        _this.writeByte(s.charCodeAt(i) );
      }
    };

    _this.toByteArray = function() {
      return _bytes;
    };

    _this.toString = function() {
      var s = '';
      s += '[';
      for (var i = 0; i < _bytes.length; i += 1) {
        if (i > 0) {
          s += ',';
        }
        s += _bytes[i];
      }
      s += ']';
      return s;
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // base64EncodeOutputStream
  //---------------------------------------------------------------------

  var base64EncodeOutputStream = function() {

    var _buffer = 0;
    var _buflen = 0;
    var _length = 0;
    var _base64 = '';

    var _this = {};

    var writeEncoded = function(b) {
      _base64 += String.fromCharCode(encode(b & 0x3f) );
    };

    var encode = function(n) {
      if (n < 0) {
        // error.
      } else if (n < 26) {
        return 0x41 + n;
      } else if (n < 52) {
        return 0x61 + (n - 26);
      } else if (n < 62) {
        return 0x30 + (n - 52);
      } else if (n == 62) {
        return 0x2b;
      } else if (n == 63) {
        return 0x2f;
      }
      throw 'n:' + n;
    };

    _this.writeByte = function(n) {

      _buffer = (_buffer << 8) | (n & 0xff);
      _buflen += 8;
      _length += 1;

      while (_buflen >= 6) {
        writeEncoded(_buffer >>> (_buflen - 6) );
        _buflen -= 6;
      }
    };

    _this.flush = function() {

      if (_buflen > 0) {
        writeEncoded(_buffer << (6 - _buflen) );
        _buffer = 0;
        _buflen = 0;
      }

      if (_length % 3 != 0) {
        // padding
        var padlen = 3 - _length % 3;
        for (var i = 0; i < padlen; i += 1) {
          _base64 += '=';
        }
      }
    };

    _this.toString = function() {
      return _base64;
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // base64DecodeInputStream
  //---------------------------------------------------------------------

  var base64DecodeInputStream = function(str) {

    var _str = str;
    var _pos = 0;
    var _buffer = 0;
    var _buflen = 0;

    var _this = {};

    _this.read = function() {

      while (_buflen < 8) {

        if (_pos >= _str.length) {
          if (_buflen == 0) {
            return -1;
          }
          throw 'unexpected end of file./' + _buflen;
        }

        var c = _str.charAt(_pos);
        _pos += 1;

        if (c == '=') {
          _buflen = 0;
          return -1;
        } else if (c.match(/^\s$/) ) {
          // ignore if whitespace.
          continue;
        }

        _buffer = (_buffer << 6) | decode(c.charCodeAt(0) );
        _buflen += 6;
      }

      var n = (_buffer >>> (_buflen - 8) ) & 0xff;
      _buflen -= 8;
      return n;
    };

    var decode = function(c) {
      if (0x41 <= c && c <= 0x5a) {
        return c - 0x41;
      } else if (0x61 <= c && c <= 0x7a) {
        return c - 0x61 + 26;
      } else if (0x30 <= c && c <= 0x39) {
        return c - 0x30 + 52;
      } else if (c == 0x2b) {
        return 62;
      } else if (c == 0x2f) {
        return 63;
      } else {
        throw 'c:' + c;
      }
    };

    return _this;
  };

  //---------------------------------------------------------------------
  // gifImage (B/W)
  //---------------------------------------------------------------------

  var gifImage = function(width, height) {

    var _width = width;
    var _height = height;
    var _data = new Array(width * height);

    var _this = {};

    _this.setPixel = function(x, y, pixel) {
      _data[y * _width + x] = pixel;
    };

    _this.write = function(out) {

      //---------------------------------
      // GIF Signature

      out.writeString('GIF87a');

      //---------------------------------
      // Screen Descriptor

      out.writeShort(_width);
      out.writeShort(_height);

      out.writeByte(0x80); // 2bit
      out.writeByte(0);
      out.writeByte(0);

      //---------------------------------
      // Global Color Map

      // black
      out.writeByte(0x00);
      out.writeByte(0x00);
      out.writeByte(0x00);

      // white
      out.writeByte(0xff);
      out.writeByte(0xff);
      out.writeByte(0xff);

      //---------------------------------
      // Image Descriptor

      out.writeString(',');
      out.writeShort(0);
      out.writeShort(0);
      out.writeShort(_width);
      out.writeShort(_height);
      out.writeByte(0);

      //---------------------------------
      // Local Color Map

      //---------------------------------
      // Raster Data

      var lzwMinCodeSize = 2;
      var raster = getLZWRaster(lzwMinCodeSize);

      out.writeByte(lzwMinCodeSize);

      var offset = 0;

      while (raster.length - offset > 255) {
        out.writeByte(255);
        out.writeBytes(raster, offset, 255);
        offset += 255;
      }

      out.writeByte(raster.length - offset);
      out.writeBytes(raster, offset, raster.length - offset);
      out.writeByte(0x00);

      //---------------------------------
      // GIF Terminator
      out.writeString(';');
    };

    var bitOutputStream = function(out) {

      var _out = out;
      var _bitLength = 0;
      var _bitBuffer = 0;

      var _this = {};

      _this.write = function(data, length) {

        if ( (data >>> length) != 0) {
          throw 'length over';
        }

        while (_bitLength + length >= 8) {
          _out.writeByte(0xff & ( (data << _bitLength) | _bitBuffer) );
          length -= (8 - _bitLength);
          data >>>= (8 - _bitLength);
          _bitBuffer = 0;
          _bitLength = 0;
        }

        _bitBuffer = (data << _bitLength) | _bitBuffer;
        _bitLength = _bitLength + length;
      };

      _this.flush = function() {
        if (_bitLength > 0) {
          _out.writeByte(_bitBuffer);
        }
      };

      return _this;
    };

    var getLZWRaster = function(lzwMinCodeSize) {

      var clearCode = 1 << lzwMinCodeSize;
      var endCode = (1 << lzwMinCodeSize) + 1;
      var bitLength = lzwMinCodeSize + 1;

      // Setup LZWTable
      var table = lzwTable();

      for (var i = 0; i < clearCode; i += 1) {
        table.add(String.fromCharCode(i) );
      }
      table.add(String.fromCharCode(clearCode) );
      table.add(String.fromCharCode(endCode) );

      var byteOut = byteArrayOutputStream();
      var bitOut = bitOutputStream(byteOut);

      // clear code
      bitOut.write(clearCode, bitLength);

      var dataIndex = 0;

      var s = String.fromCharCode(_data[dataIndex]);
      dataIndex += 1;

      while (dataIndex < _data.length) {

        var c = String.fromCharCode(_data[dataIndex]);
        dataIndex += 1;

        if (table.contains(s + c) ) {

          s = s + c;

        } else {

          bitOut.write(table.indexOf(s), bitLength);

          if (table.size() < 0xfff) {

            if (table.size() == (1 << bitLength) ) {
              bitLength += 1;
            }

            table.add(s + c);
          }

          s = c;
        }
      }

      bitOut.write(table.indexOf(s), bitLength);

      // end code
      bitOut.write(endCode, bitLength);

      bitOut.flush();

      return byteOut.toByteArray();
    };

    var lzwTable = function() {

      var _map = {};
      var _size = 0;

      var _this = {};

      _this.add = function(key) {
        if (_this.contains(key) ) {
          throw 'dup key:' + key;
        }
        _map[key] = _size;
        _size += 1;
      };

      _this.size = function() {
        return _size;
      };

      _this.indexOf = function(key) {
        return _map[key];
      };

      _this.contains = function(key) {
        return typeof _map[key] != 'undefined';
      };

      return _this;
    };

    return _this;
  };

  var createDataURL = function(width, height, getPixel) {
    var gif = gifImage(width, height);
    for (var y = 0; y < height; y += 1) {
      for (var x = 0; x < width; x += 1) {
        gif.setPixel(x, y, getPixel(x, y) );
      }
    }

    var b = byteArrayOutputStream();
    gif.write(b);

    var base64 = base64EncodeOutputStream();
    var bytes = b.toByteArray();
    for (var i = 0; i < bytes.length; i += 1) {
      base64.writeByte(bytes[i]);
    }
    base64.flush();

    return 'data:image/gif;base64,' + base64;
  };

  //---------------------------------------------------------------------
  // returns qrcode function.

  return qrcode;
}();

// multibyte support
!function() {

  qrcode.stringToBytesFuncs['UTF-8'] = function(s) {
    // http://stackoverflow.com/questions/18729405/how-to-convert-utf8-string-to-byte-array
    function toUTF8Array(str) {
      var utf8 = [];
      for (var i=0; i < str.length; i++) {
        var charcode = str.charCodeAt(i);
        if (charcode < 0x80) utf8.push(charcode);
        else if (charcode < 0x800) {
          utf8.push(0xc0 | (charcode >> 6),
              0x80 | (charcode & 0x3f));
        }
        else if (charcode < 0xd800 || charcode >= 0xe000) {
          utf8.push(0xe0 | (charcode >> 12),
              0x80 | ((charcode>>6) & 0x3f),
              0x80 | (charcode & 0x3f));
        }
        // surrogate pair
        else {
          i++;
          // UTF-16 encodes 0x10000-0x10FFFF by
          // subtracting 0x10000 and splitting the
          // 20 bits of 0x0-0xFFFFF into two halves
          charcode = 0x10000 + (((charcode & 0x3ff)<<10)
            | (str.charCodeAt(i) & 0x3ff));
          utf8.push(0xf0 | (charcode >>18),
              0x80 | ((charcode>>12) & 0x3f),
              0x80 | ((charcode>>6) & 0x3f),
              0x80 | (charcode & 0x3f));
        }
      }
      return utf8;
    }
    return toUTF8Array(s);
  };

}();

  /* the built-in badge, 01-brand/mistgate-badge.svg verbatim */
  var BADGE_SVG = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 512 512\" width=\"512\" height=\"512\" class=\"mg-badge\" role=\"img\" aria-label=\"Mistgate\">\n<style>.mg-badge{--mg-a:var(--mg-accent,#c3b2fd)}.mg-ink{fill:var(--mg-ink,#2c1254)}.mg-deep{fill:var(--mg-deep,#ac97fd)}.mg-acc{fill:var(--mg-a)}.mg-paper{fill:var(--mg-paper,#f6f1fe)}.mg-mist{fill:var(--mg-mist,#fff)}.mg-eye{fill:var(--mg-eye,var(--mg-mist,#fff))}.mg-wink{stroke:var(--mg-eye,var(--mg-mist,#fff))}@supports (color:oklch(from red l c h)){.mg-ink{fill:var(--mg-ink,oklch(from var(--mg-a) calc(.265 + .05*var(--mg-lift,0)) min(.12,calc(c*(.62 + .44*max(0,cos((h - 295)*1deg))))) calc(h + 1.5)))}.mg-deep{fill:var(--mg-deep,oklch(from var(--mg-a) calc(l - .0686) min(.2,calc(c*1.374)) calc(h - 2.4)))}.mg-paper{fill:var(--mg-paper,oklch(from var(--mg-a) .9658 calc(c*.17) calc(h + 9)))}}.mg-badge *{transition:fill .5s cubic-bezier(.4,0,.2,1),stroke .5s cubic-bezier(.4,0,.2,1)}@media (prefers-reduced-motion:reduce){.mg-badge *{transition:none}}</style>\n<defs><clipPath id=\"mg-clip\"><circle cx=\"256\" cy=\"256\" r=\"256\"/></clipPath>\n<mask id=\"mg-gap\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"512\" height=\"512\"><rect width=\"512\" height=\"512\" fill=\"#fff\"/><path d=\"M229.99 512.47C223.64 512.27 223.55 512.26 223.55 511.56C223.55 511.04 223.55 511.04 218.96 510.71C214.18 510.37 206.84 509.64 203.57 509.19C200.79 508.8 201.84 508.83 205.99 509.25C218.41 510.51 233.03 510.27 242.69 508.66C243.48 508.53 247.44 508.47 253.86 508.49C263.7 508.52 268.37 508.38 275.36 507.84C277.34 507.68 279.47 507.52 280.1 507.47L281.23 507.38L280 507.65C277.69 508.16 270.82 509.26 267.12 509.73C263.77 510.15 263.39 510.23 263.04 510.64C262.65 511.09 262.65 511.09 252.63 511.22C247.12 511.29 242.54 511.41 242.45 511.5C242.21 511.74 247.42 511.91 255.14 511.91C258.92 511.91 262.01 511.99 262.01 512.07C262.01 512.16 258.19 512.29 253.53 512.36C248.87 512.42 242.84 512.51 240.13 512.56C237.42 512.6 232.86 512.56 229.99 512.47ZM195.9 508.19C187.34 506.91 177.33 505.06 168.34 503.09C164.19 502.18 163.14 501.87 159.91 500.61C154.19 498.37 141.98 493.03 142.16 492.85C142.19 492.82 144.13 493.52 146.47 494.41C162.96 500.68 179.1 505.15 194.57 507.75C198.68 508.44 199.59 508.74 195.9 508.19Z\"/></mask></defs>\n<circle class=\"mg-ink\" cx=\"256\" cy=\"256\" r=\"256\" mask=\"url(#mg-gap)\"/>\n<g clip-path=\"url(#mg-clip)\">\n<path class=\"mg-deep\" d=\"M395.97 341.77C395.63 341.53 395.31 341.17 395.26 340.96C395.13 340.38 395.07 321.07 395.12 292.36C395.18 261.73 394.75 264.86 398.92 264.75C401.96 264.67 403.07 264.9 406.62 266.33C411.48 268.29 420.31 273.07 422.48 274.9C422.82 275.19 423.49 275.69 423.95 276C425.05 276.72 431.3 282.83 431.65 283.51C431.8 283.8 432.47 284.64 433.13 285.38C434.38 286.77 436.74 290.96 437.06 292.37C437.14 292.74 437.57 294.36 438.01 295.97C438.8 298.91 438.8 298.91 438.81 303.17C438.81 306.86 438.76 307.69 438.4 309.33C437.42 313.8 435.22 318.41 432.1 322.49C430.86 324.11 426.01 328.98 424.69 329.92C424.21 330.26 423.44 330.82 422.99 331.16C419.03 334.09 416.18 335.87 412.6 337.65C409.82 339.02 406.25 340.54 404.54 341.06C403.82 341.29 402.73 341.63 402.13 341.83C400.44 342.39 396.82 342.35 395.97 341.77ZM106.21 265.67C104.22 265.34 96.99 263.39 94.09 262.39C85.06 259.3 78.28 255.35 75.9 251.81C75.59 251.36 75.03 250.6 74.65 250.13C72.7 247.72 71.82 244.79 71.69 240.19C71.61 237.39 71.65 237.04 72.35 234.03C72.66 232.72 74.03 229.81 75.09 228.25C77.13 225.22 80.41 221.33 81.61 220.51C81.94 220.29 82.72 219.69 83.35 219.16C83.98 218.64 85.01 217.83 85.65 217.37C86.28 216.9 87.08 216.29 87.41 216.02C90.65 213.43 101.32 207.93 105.17 206.87C105.74 206.71 106.72 206.44 107.35 206.27C107.97 206.1 108.68 205.89 108.92 205.79C109.16 205.7 110.4 205.62 111.68 205.62C113.99 205.62 114 205.62 114.52 206.17C114.93 206.59 115.08 207 115.22 208.01C115.42 209.44 115.32 260.19 115.11 263.14C114.93 265.77 114.95 265.75 110.6 265.79C108.7 265.81 106.73 265.75 106.21 265.67Z\"/>\n<path class=\"mg-paper\" d=\"M369.31 358.5C369.1 358.41 368.79 358.17 368.61 357.97C368.29 357.63 368.27 352.92 368.22 271.24C368.16 175.94 368.26 184.11 367.02 176.07C359.59 127.86 321.34 90.21 272.05 82.61C259.28 80.64 247.9 80.9 234.73 83.47C206.75 88.91 181.23 105.01 164.78 127.58C152.56 144.36 145.37 163.65 143.72 184.09C143.47 187.13 143.43 193.71 143.43 228.99C143.43 270.33 143.43 270.33 142.72 271.02C141.73 271.97 141.25 272.11 138.79 272.11C136.78 272.11 136.48 272.06 134.31 271.34C133.02 270.92 131.37 270.5 130.64 270.4C129.9 270.31 129.06 270.14 128.77 270.03C128.49 269.92 127.55 269.83 126.7 269.83C125.85 269.83 124.68 269.7 124.11 269.55C123.54 269.4 122.8 269.27 122.47 269.27C122.14 269.27 120.78 269 119.44 268.68C118.1 268.35 116.32 268.03 115.49 267.97L113.98 267.85L113.95 265.8C113.92 264.16 113.85 263.68 113.59 263.39C113.31 263.08 113.29 262.79 113.41 261.18C113.66 258.08 113.63 209.41 113.38 208.74C113.2 208.25 113.23 208.09 113.52 207.72C113.83 207.34 113.88 206.95 113.88 204.82C113.88 202.54 113.91 202.36 114.25 202.27C114.61 202.17 114.61 202.15 114.31 201.58C113.66 200.35 113.96 179.57 114.73 172.86C115.34 167.54 116.7 159.72 117.54 156.66C117.69 156.14 118.04 154.86 118.32 153.82C118.96 151.47 120.24 147.32 120.7 146.05C120.89 145.53 121.45 143.99 121.93 142.64C123.32 138.76 123.9 137.3 124.96 134.97C125.51 133.77 126.01 132.58 126.07 132.32C126.21 131.74 129.86 124.65 131.43 121.9C133.22 118.77 135 115.91 136.8 113.28C137.3 112.55 137.84 111.62 138.01 111.23C138.32 110.47 138.75 109.86 139.85 108.58C140.23 108.14 140.66 107.55 140.81 107.25C141.08 106.73 142.22 105.29 143.73 103.56C144.16 103.07 144.79 102.25 145.14 101.72C145.49 101.2 146.39 100.18 147.13 99.45C147.87 98.72 148.7 97.78 148.97 97.37C149.55 96.45 155.19 90.73 158.24 87.96C166.38 80.57 175.72 73.91 185.39 68.59C188.5 66.87 194.53 63.91 195.61 63.55C196.03 63.42 197.13 62.94 198.06 62.48C198.99 62.03 199.89 61.66 200.06 61.66C200.22 61.66 200.53 61.55 200.73 61.41C200.94 61.27 202.22 60.74 203.57 60.24C204.92 59.74 206.54 59.14 207.17 58.9C207.8 58.66 209.03 58.25 209.92 57.99C210.8 57.72 212.04 57.33 212.66 57.11C213.97 56.66 219.82 55.08 221.09 54.83C223.3 54.4 224.2 54.21 226.4 53.7C227.7 53.4 229.7 53.02 230.85 52.85C231.99 52.69 233.4 52.46 233.97 52.36C234.55 52.25 235.87 52.09 236.91 51.99C237.95 51.89 239.23 51.74 239.75 51.64C240.27 51.54 241.85 51.45 243.25 51.44C244.75 51.43 246.36 51.31 247.14 51.14C248.75 50.8 261.78 50.74 263.05 51.07C263.47 51.18 265.43 51.34 267.41 51.42C269.38 51.51 271.52 51.67 272.14 51.79C272.77 51.9 274.09 52.08 275.08 52.19C283.81 53.15 295.34 55.97 305.95 59.75C307.15 60.18 308.34 60.64 308.6 60.79C308.86 60.93 309.42 61.15 309.84 61.28C310.25 61.41 310.93 61.67 311.35 61.86C311.77 62.06 313.05 62.61 314.19 63.1C315.34 63.59 318.24 64.97 320.63 66.16C339.82 75.73 355.78 88.91 368.87 105.99C371.52 109.44 376.15 116.46 377.57 119.15C377.89 119.78 378.36 120.55 378.6 120.86C379.15 121.61 384.57 132.44 385.93 135.54C386.51 136.84 387.28 138.8 387.65 139.89C388.03 140.99 388.52 142.35 388.74 142.92C388.97 143.5 389.32 144.48 389.52 145.1C389.72 145.73 390.04 146.66 390.24 147.19C390.44 147.71 390.7 148.52 390.81 148.98C390.93 149.45 391.31 150.77 391.66 151.92C392.01 153.07 392.33 154.22 392.38 154.48C392.44 154.74 392.66 155.76 392.89 156.75C393.78 160.63 393.87 161.04 394.03 161.96C394.12 162.48 394.4 164.1 394.66 165.56C394.92 167.02 395.27 169.45 395.44 170.96C395.61 172.47 395.84 174.34 395.95 175.12C396.36 178.02 396.42 186.01 396.38 226.08C396.33 262.13 396.36 267.14 396.61 267.52C396.86 267.9 396.89 272.3 396.85 303.52C396.82 323.08 396.87 339.19 396.95 339.33C397.04 339.47 396.96 339.72 396.75 339.95C396.42 340.31 396.39 340.92 396.31 349.08L396.21 357.82L394.03 357.88C392.83 357.91 391.43 357.85 390.91 357.74C390.39 357.62 388.94 357.44 387.69 357.33C386.44 357.22 384.65 357.05 383.71 356.97C381.64 356.78 375.94 356.77 375.28 356.95C375 357.02 374.78 357.24 374.75 357.48C374.62 358.36 374.07 358.57 371.8 358.62C370.64 358.65 369.52 358.59 369.31 358.5Z\"/>\n<path class=\"mg-acc\" d=\"M196.09 444.92C193.85 444.85 187.55 444.33 184.82 443.99C182.7 443.73 181.29 443.54 176.77 442.87C175.78 442.73 174.67 442.57 174.31 442.51C173 442.33 165.44 440.69 162.56 439.95C154.66 437.95 144.02 434.45 140.59 432.74C140.02 432.45 138.95 431.98 138.22 431.69C133.59 429.86 123.52 424.09 118.33 420.29C117.81 419.91 116.92 419.25 116.34 418.83C115.77 418.41 114.6 417.47 113.75 416.74C112.9 416 111.46 414.76 110.55 413.98C108.43 412.16 103.26 406.47 102.32 404.93C102.13 404.62 101.89 404.31 101.78 404.24C101.31 403.95 98.38 399.28 97.01 396.65C95.13 393.04 93.29 388.56 92.85 386.52C92.77 386.15 92.48 384.98 92.21 383.92C91.75 382.12 91.72 381.7 91.72 377.67C91.72 374.69 91.8 372.97 91.98 372.12C93.29 366.05 95.44 361.14 98.67 356.88C99.06 356.37 99.59 355.64 99.84 355.27C100.62 354.11 101.9 352.72 106.7 347.78C109.46 344.94 111.73 342.43 112.27 341.63C113.43 339.88 114.67 337.31 115.09 335.75C115.27 335.08 115.54 334.09 115.69 333.56C116.02 332.4 116.05 329.67 115.75 328.42C114.59 323.54 113.23 321.24 108.97 316.98C106.47 314.48 105.87 314 102.63 311.96C99.36 309.91 98.58 309.45 97.29 308.8C96.06 308.18 94.75 307.03 94.75 306.57C94.75 306.47 94.96 306.29 95.22 306.17C95.8 305.9 95.57 305.53 94.71 305.34C94.38 305.27 93.86 305.1 93.55 304.97C92.98 304.73 92.98 304.73 93.54 304.44C95.32 303.52 101.71 303.44 106.11 304.29C108.7 304.78 109.58 304.9 111.85 305.07C113.18 305.16 114.58 305.33 114.97 305.44C115.36 305.54 116.06 305.63 116.53 305.64C117 305.64 117.9 305.76 118.52 305.92C119.15 306.07 120.17 306.19 120.79 306.2C121.42 306.2 122.44 306.33 123.07 306.48C123.69 306.63 124.63 306.76 125.16 306.76C125.68 306.77 126.6 306.9 127.2 307.06C127.8 307.21 128.7 307.34 129.19 307.34C129.68 307.34 130.54 307.47 131.12 307.62C131.69 307.78 132.52 307.9 132.96 307.91C133.4 307.91 134.38 308.03 135.14 308.18C135.9 308.32 137.33 308.59 138.32 308.76C140.29 309.1 142.33 309.5 144.13 309.91C144.78 310.06 145.56 310.18 145.86 310.18C146.16 310.18 146.78 310.31 147.22 310.47C147.66 310.62 148.28 310.75 148.6 310.75C148.91 310.75 149.61 310.87 150.14 311.02C150.67 311.17 151.61 311.42 152.24 311.57C152.86 311.72 153.76 311.95 154.23 312.07C154.7 312.19 155.42 312.35 155.84 312.43C156.25 312.51 156.89 312.67 157.26 312.78C158.67 313.23 160.05 313.59 160.33 313.59C160.69 313.59 169.6 316.59 171.27 317.27C172.7 317.86 177.4 319.94 178.09 320.3C182.18 322.4 187.19 325.83 188.7 327.55C191.4 330.62 191.88 331.94 192.05 336.7C192.21 341.12 191.51 343 188.63 345.95C183.82 350.89 176.57 354.39 159.72 359.91C155.64 361.25 148.24 363.79 146.56 364.44C145.12 364.99 138.71 368.17 137.94 368.71C137.68 368.89 137.12 369.22 136.69 369.43C135.27 370.15 131.45 373.41 130.34 374.86C128.04 377.84 127.33 379.14 126.25 382.35C124.66 387.07 126.81 393.55 132.63 401.58C134.25 403.81 139.57 409.13 142.7 411.64C146.29 414.52 151.02 417.76 154.98 420.04C155.77 420.49 156.79 421.1 157.26 421.39C159.64 422.86 166.73 426.01 174.78 429.17C176.96 430.03 185.54 432.92 185.9 432.92C186.03 432.92 186.95 433.17 187.94 433.48C189.62 434 190.54 434.25 193.29 434.93C195.85 435.56 196.81 435.81 197.72 436.06C198.25 436.21 198.87 436.33 199.1 436.33C199.34 436.33 200.06 436.46 200.7 436.61C203.78 437.32 204.56 437.47 205.04 437.47C205.33 437.47 205.89 437.61 206.28 437.77C207.24 438.18 209.83 438.63 212.04 438.78C213.08 438.85 213.99 439 214.12 439.13C214.24 439.26 214.63 439.37 214.97 439.37C215.66 439.37 216.93 439.63 218.28 440.04C218.76 440.19 219.46 440.31 219.83 440.31C220.71 440.31 221.36 440.57 222.26 441.28C223.27 442.08 223.24 442.58 222.18 442.59C221.74 442.59 221.18 442.64 220.94 442.71C220.5 442.82 220.5 442.82 220.91 443.26C221.32 443.69 221.32 443.69 220.51 444.23C219.84 444.67 219.42 444.79 218.08 444.89C216.55 445.01 199.59 445.03 196.09 444.92ZM341.7 405.83C340.99 405.45 340.99 405.45 340.99 403.5C340.99 401.56 340.99 401.56 341.71 400.86C342.1 400.48 342.72 400.07 343.08 399.94C343.44 399.82 343.95 399.58 344.21 399.4C344.48 399.22 345.61 398.59 346.74 397.99C347.87 397.39 349.19 396.55 349.68 396.11C350.16 395.68 351 395.01 351.53 394.62C352.06 394.23 352.72 393.57 353 393.15C353.27 392.73 353.57 392.39 353.64 392.39C353.72 392.39 354.21 391.83 354.73 391.14C355.25 390.46 355.89 389.63 356.16 389.3C359.3 385.39 360.87 378.52 359.88 373.07C359.04 368.41 357.4 362.89 356.05 360.19C355.72 359.51 355.29 358.5 355.11 357.93C354.71 356.72 351.22 349.65 350.43 348.47C350.13 348.02 349.68 347.25 349.43 346.77C349.19 346.28 348.61 345.31 348.16 344.61C347.71 343.91 347.13 342.99 346.87 342.55C346.61 342.11 345.98 341.2 345.47 340.51C344.97 339.82 344.38 338.92 344.17 338.5C343.96 338.08 343.41 337.27 342.97 336.7C340.56 333.63 339.86 332.76 338.96 331.7C338.41 331.07 337.61 330.07 337.17 329.5C336.18 328.2 325.59 317.5 323.72 315.92C322.96 315.27 321.71 314.21 320.94 313.55C320.18 312.9 319.14 312.06 318.65 311.7C318.15 311.33 317.25 310.65 316.65 310.18C315.4 309.2 313.32 307.67 311.86 306.65C310.48 305.68 310.31 305.28 310.31 303.02C310.31 300.67 310.44 300.47 312.93 299.17C316.05 297.55 318.86 295.76 320.71 294.21C321.19 293.81 322.16 293 322.87 292.41C324.91 290.71 330.18 285.41 331.39 283.85C331.99 283.07 332.81 282 333.21 281.48C333.61 280.96 334.17 280.07 334.46 279.5C334.74 278.92 335.17 278.2 335.4 277.88C336.01 277.08 337.58 273.89 337.58 273.48C337.58 273.29 337.76 272.8 337.98 272.38C338.54 271.34 339.62 267.64 340 265.48C340.79 261.06 340.05 254.3 338.16 248.53C335.78 241.25 335.14 239.59 332.94 234.88C331.33 231.46 331.33 231.46 331.33 228.82C331.33 226.37 331.38 226.02 332.01 223.81C332.38 222.51 332.9 220.63 333.17 219.64C333.44 218.65 333.85 217.24 334.09 216.51C334.33 215.78 334.66 214.63 334.83 213.96C335 213.28 335.3 212.17 335.49 211.49C335.69 210.82 335.99 209.71 336.16 209.03C336.33 208.35 336.59 207.37 336.73 206.85C336.88 206.33 337.05 205.48 337.11 204.96C337.18 204.44 337.35 203.63 337.49 203.16C337.63 202.69 337.84 201.84 337.96 201.26C338.08 200.69 338.3 199.84 338.45 199.37C338.7 198.57 339.56 194.42 339.85 192.55C339.93 192.08 340.08 191.19 340.2 190.56C340.61 188.38 340.87 186.38 340.93 185.07C340.96 184.34 341.13 182.11 341.31 180.1C341.56 177.22 341.58 176.31 341.41 175.73C341.28 175.32 341.18 174.73 341.18 174.42C341.18 173.52 340.51 171.13 339.87 169.78C338.32 166.49 335.44 164.5 332.69 164.8C328.4 165.28 321.21 168.04 311.35 173C308.75 174.31 306.19 175.65 305.66 175.98C305.14 176.31 303.8 177.06 302.68 177.65C301.56 178.23 300.42 178.87 300.13 179.07C299.84 179.27 297.84 180.49 295.68 181.78C291.42 184.33 290.21 185.06 289.33 185.64C289.01 185.85 288.34 186.27 287.85 186.58C287.35 186.9 286.56 187.41 286.08 187.72C285.23 188.28 285.15 188.29 282.84 188.29C280.64 188.29 280.3 188.24 278.01 187.55C272.59 185.94 271.86 185.73 269.58 185.17C266.52 184.41 265.3 184.13 263.33 183.74C262.45 183.57 261.17 183.31 260.49 183.17C259.81 183.02 258.98 182.85 258.64 182.79C257.84 182.63 257.55 182.18 256.68 179.69C255.66 176.77 254.63 173.99 254.29 173.23C254.13 172.87 253.8 172.06 253.57 171.43C253.34 170.81 252.87 169.61 252.54 168.78C252.2 167.95 251.72 166.72 251.47 166.06C251.22 165.41 250.59 163.98 250.07 162.9C249.55 161.82 249.13 160.81 249.13 160.65C249.13 160.3 244.8 151.63 244.14 150.66C243.89 150.29 243.37 149.45 242.98 148.78C242.6 148.11 242.03 147.18 241.73 146.71C241.43 146.24 240.94 145.44 240.65 144.94C240.36 144.43 239.86 143.65 239.53 143.2C239.19 142.75 238.78 142.12 238.61 141.79C238.44 141.46 237.07 139.95 235.56 138.44C232.51 135.4 231.15 134.52 229.51 134.54C228.46 134.56 225.88 135.77 224.53 136.88C220.88 139.88 220.73 140.04 217.18 144.2C215.08 146.67 211.88 150.75 210.44 152.81C210.05 153.36 209.39 154.28 208.98 154.86C206.24 158.68 200.13 168.07 197.97 171.76C197.28 172.93 196.13 174.92 195.4 176.17C192.7 180.79 189.82 185.93 187.96 189.43C185.4 194.25 176.91 211.13 175.91 213.39C175.47 214.38 174.5 216.55 173.75 218.22C168.41 230.13 163.41 244.38 161.07 254.4C160.85 255.33 160.46 257 160.2 258.09C159.95 259.18 159.52 261.27 159.25 262.73C158.98 264.19 158.6 266.28 158.4 267.37C158.19 268.47 157.93 270.13 157.81 271.07C157.46 273.87 157.51 273.81 155.58 273.81C154.68 273.81 153.26 273.67 152.43 273.51C151 273.24 150.29 273.14 146.56 272.7C145.72 272.6 144.8 272.43 144.51 272.31C144.21 272.2 143.7 272.11 143.36 272.11C142.25 272.11 140.89 271.58 140.23 270.9C139.66 270.31 139.64 270.24 139.97 270.14C140.16 270.07 140.61 269.73 140.95 269.38C141.56 268.75 141.56 268.75 141.08 268.36C140.59 267.98 140.59 267.98 140.59 226.78C140.59 182.07 140.58 182.48 141.64 175.14C150.95 110.73 214.31 67.41 279.62 80.82C326.73 90.48 362.72 127.65 369.86 173.99C371.1 182.02 370.99 173.9 371.11 269.26C371.2 351.42 371.22 355.73 371.54 355.8C371.81 355.85 371.87 355.72 371.87 355.15C371.87 354.76 371.92 354.5 371.99 354.56C372.05 354.63 372.37 354.53 372.7 354.36C373.43 353.95 381.39 353.8 385.03 354.11C386.28 354.22 388.33 354.4 389.58 354.5C390.82 354.61 392.14 354.78 392.51 354.89C392.88 354.99 393.56 355.07 394.02 355.07C394.48 355.07 395.14 355.18 395.48 355.3C396.07 355.51 396.15 355.49 396.68 354.98C397 354.68 397.25 354.33 397.25 354.2C397.25 353.7 397.67 353.73 400.28 354.4C412.34 357.5 419.94 362.71 421.42 368.9C422 371.32 421.65 376.15 420.74 378.28C419.74 380.62 416.86 384 414.2 385.99C409.72 389.32 402.89 393.22 398.48 394.95C397.75 395.24 396.77 395.66 396.31 395.9C394.58 396.76 383.6 400.32 380.2 401.11C379.84 401.2 379.16 401.37 378.69 401.49C378.22 401.61 377.35 401.83 376.75 401.97C376.15 402.12 375.13 402.37 374.47 402.54C373.82 402.7 372.78 402.96 372.15 403.12C371.53 403.27 370.72 403.49 370.35 403.61C369.99 403.73 369.35 403.89 368.93 403.96C368.12 404.12 367.06 404.38 365.51 404.81C364.98 404.96 364.17 405.08 363.71 405.08C363.25 405.08 362.45 405.21 361.94 405.37C361.35 405.55 360.22 405.65 358.82 405.65C357.61 405.65 356.32 405.73 355.96 405.82C355.59 405.92 352.4 406.05 348.86 406.11C342.63 406.22 342.39 406.21 341.7 405.83Z\"/>\n<path class=\"mg-ink\" d=\"M320.35 406.96C316.49 406.73 311.11 406.25 308.98 405.93C307.99 405.78 306.84 405.63 306.43 405.58C306.01 405.54 305.11 405.4 304.44 405.28C301.39 404.73 300.12 404.48 299.32 404.29C298.85 404.18 298.09 404.02 297.62 403.94C296.66 403.77 293.01 402.87 290.7 402.24C289.87 402.01 288.76 401.71 288.24 401.57C279.24 399.17 268.51 394.31 262.07 389.72C256.73 385.91 252.52 381.35 249.73 376.38C246.34 370.33 245.42 361.46 247.19 351.95C247.62 349.59 247.61 343.22 247.17 341.38C246.99 340.67 246.85 339.82 246.85 339.5C246.85 339.18 246.73 338.48 246.58 337.95C246.42 337.42 245.99 335.85 245.61 334.47C244.57 330.67 243.33 327.64 241.22 323.72C234.07 310.47 220.67 298.5 203.13 289.74C198.38 287.36 192.72 284.83 190.41 284.04C190.15 283.95 189.46 283.7 188.89 283.48C184.95 281.96 178.47 279.9 172.79 278.36C171.59 278.03 170.19 277.65 169.66 277.51C169.14 277.37 168.16 277.11 167.49 276.94C166.81 276.77 165.82 276.51 165.29 276.36C164.76 276.21 164.07 276.09 163.75 276.09C163.44 276.09 162.81 275.96 162.37 275.8C161.93 275.65 161.29 275.52 160.95 275.52C160.61 275.52 159.97 275.39 159.53 275.23C159.09 275.08 158.46 274.95 158.13 274.95C157.81 274.95 157.12 274.82 156.61 274.66C156.1 274.51 155.41 274.38 155.08 274.38C154.39 274.38 153.85 273.89 153.85 273.27C153.85 272.86 154.08 272.84 155.13 273.16C155.26 273.2 155.59 273.15 155.87 273.04C156.37 272.85 156.37 272.85 155.95 272.41C155.62 272.06 155.57 271.88 155.72 271.52C155.82 271.27 156 270.3 156.11 269.36C156.23 268.42 156.49 266.76 156.69 265.67C156.89 264.57 157.28 262.49 157.55 261.03C157.81 259.57 158.24 257.48 158.5 256.39C158.75 255.29 159.14 253.63 159.36 252.69C161.7 242.68 166.7 228.43 172.05 216.51C172.79 214.85 173.77 212.67 174.21 211.68C175.21 209.43 183.7 192.54 186.26 187.72C188.11 184.22 190.99 179.09 193.69 174.46C194.42 173.21 195.58 171.23 196.26 170.06C198.42 166.36 204.54 156.97 207.28 153.15C207.69 152.58 208.34 151.66 208.73 151.1C210.18 149.05 213.37 144.97 215.48 142.5C219.02 138.33 219.18 138.18 222.82 135.17C225.12 133.29 228.4 132.25 230.81 132.66C233.26 133.08 234.19 133.67 237.26 136.74C238.77 138.25 240.15 139.76 240.32 140.08C240.49 140.41 240.9 141.05 241.23 141.49C241.56 141.94 242.07 142.72 242.36 143.23C242.65 143.74 243.13 144.54 243.44 145.01C243.74 145.48 244.3 146.41 244.69 147.07C245.07 147.74 245.59 148.59 245.84 148.96C246.5 149.93 250.83 158.59 250.83 158.94C250.83 159.1 251.26 160.12 251.78 161.2C252.3 162.28 252.93 163.7 253.18 164.36C253.43 165.02 253.91 166.24 254.24 167.07C254.58 167.91 255.04 169.1 255.27 169.73C255.51 170.35 255.83 171.16 256 171.53C256.34 172.29 257.37 175.07 258.39 177.99C259.25 180.47 259.54 180.93 260.34 181.08C260.68 181.15 261.52 181.32 262.2 181.46C262.87 181.6 264.15 181.86 265.04 182.04C268.1 182.64 272.73 183.77 275.46 184.58C283.27 186.9 283.03 186.86 284.37 186C284.85 185.7 285.65 185.19 286.14 184.88C286.64 184.57 287.3 184.14 287.62 183.93C288.51 183.35 289.71 182.62 293.98 180.07C296.14 178.79 298.14 177.57 298.42 177.37C298.71 177.17 299.86 176.53 300.98 175.94C302.09 175.36 303.43 174.61 303.96 174.27C307.53 172.01 320.6 165.99 325.18 164.5C333.99 161.62 338.91 162.61 341.43 167.79C342.99 170.99 343.61 176 343.07 180.9C342.95 182.05 342.77 184.18 342.69 185.64C342.55 188.2 342.35 189.89 341.91 192.27C341.79 192.89 341.63 193.79 341.56 194.26C341.26 196.12 340.41 200.27 340.15 201.08C340.01 201.54 339.79 202.4 339.67 202.97C339.55 203.54 339.33 204.39 339.19 204.86C339.05 205.33 338.88 206.14 338.82 206.66C338.75 207.18 338.58 208.04 338.44 208.56C338.29 209.08 338.04 210.06 337.87 210.74C337.7 211.41 337.4 212.52 337.2 213.2C337 213.88 336.7 214.98 336.53 215.66C336.37 216.34 336.04 217.49 335.8 218.22C335.56 218.95 335.14 220.35 334.87 221.34C334.6 222.33 334.08 224.21 333.71 225.52C332.73 229 332.74 229.12 334.64 233.18C336.84 237.88 337.48 239.55 339.87 246.83C340.61 249.08 341.4 252.54 341.7 254.87C342.14 258.18 342.14 264.75 341.71 267.18C341.32 269.35 340.24 273.05 339.69 274.09C339.47 274.5 339.29 274.99 339.29 275.18C339.29 275.59 337.71 278.78 337.11 279.59C336.87 279.9 336.45 280.63 336.16 281.2C335.88 281.77 335.32 282.67 334.92 283.19C334.52 283.71 333.7 284.78 333.09 285.56C331.89 287.12 326.62 292.42 324.58 294.12C323.87 294.71 322.89 295.52 322.42 295.92C320.59 297.44 318.37 298.86 314.62 300.9C311.58 302.55 311.35 303.36 313.51 304.9C315.31 306.18 317.22 307.59 318.36 308.48C318.96 308.95 319.85 309.63 320.35 309.99C320.85 310.36 321.88 311.19 322.65 311.85C323.41 312.5 324.66 313.57 325.42 314.21C327.3 315.8 337.89 326.5 338.88 327.8C339.31 328.37 340.12 329.36 340.66 330C341.57 331.05 342.27 331.93 344.67 335C345.12 335.57 345.66 336.38 345.87 336.8C346.09 337.21 346.67 338.12 347.18 338.8C347.68 339.49 348.31 340.41 348.57 340.85C348.83 341.28 349.41 342.21 349.87 342.91C350.32 343.61 350.89 344.58 351.14 345.06C351.39 345.55 351.84 346.31 352.14 346.77C352.92 347.94 356.41 355.01 356.81 356.23C357 356.79 357.42 357.81 357.76 358.48C359.1 361.18 360.72 366.64 361.59 371.36C362.19 374.59 361.98 380.72 361.16 383.96C360.49 386.64 359.27 389.25 357.86 391C357.6 391.33 356.95 392.16 356.43 392.85C355.91 393.53 355.43 394.09 355.35 394.09C355.27 394.09 354.98 394.44 354.7 394.86C354.42 395.28 353.76 395.94 353.23 396.32C352.7 396.71 351.87 397.38 351.38 397.82C350.89 398.25 349.57 399.1 348.44 399.7C347.32 400.3 346.18 400.93 345.92 401.11C345.66 401.28 345.14 401.53 344.76 401.65C344.38 401.77 343.68 402.29 343.19 402.81C342.7 403.33 342.13 403.75 341.93 403.75C341.23 403.75 341.82 404.54 342.96 405.12C343.5 405.4 343.5 405.4 342.29 405.79C341.63 406 340.49 406.23 339.75 406.29C339.02 406.35 338 406.54 337.48 406.71C336.37 407.08 325.14 407.25 320.35 406.96Z\"/>\n<ellipse class=\"mg-eye\" cx=\"225.69\" cy=\"237.38\" rx=\"13.35\" ry=\"21.3\" transform=\"rotate(6.28 225.69 237.38)\"/><path class=\"mg-wink\" d=\"M272.58 258.59Q290.44 242.1 309.98 256.27\" fill=\"none\" stroke-width=\"8.68\" stroke-linecap=\"round\"/>\n<path class=\"mg-mist\" d=\"M232.93 512.56C212.23 512 190.74 509.2 167.49 504.03C163.11 503.06 162.56 502.89 157.92 501.03C147.5 496.87 136.71 491.73 127.4 486.5C124.17 484.69 124.06 484.61 124.21 484.23C124.31 483.95 124.56 484.02 126.16 484.77C142.84 492.53 164.1 499.99 180.27 503.75C194.14 506.98 210.4 509.12 218.96 508.85C220.13 508.82 221.09 508.84 221.09 508.91C221.09 509.07 227.11 508.94 231.42 508.68C237.35 508.33 246.07 507.19 247.97 506.52C248.42 506.36 249.08 506.23 249.42 506.23C249.77 506.23 250.29 506.14 250.58 506.02C250.87 505.91 251.54 505.75 252.06 505.67C254.84 505.24 263.08 502.78 267.59 501.02C268.84 500.54 270.46 499.93 271.19 499.67C271.92 499.4 272.82 499.03 273.18 498.83C273.55 498.64 274.72 498.09 275.8 497.61C279.17 496.12 286.61 492.24 287.38 491.57C287.54 491.43 288.36 490.93 289.2 490.46C290.92 489.49 292.58 488.33 297.09 484.97C301.91 481.37 307.59 475.57 310.22 471.56C313.02 467.27 314.02 464.33 313.87 460.75C313.57 453.62 306.91 448.1 294.78 444.93C286.77 442.84 278.88 442.02 266.93 442.02C260.62 442.03 258.54 442.09 248.75 442.59C246.61 442.7 243.76 442.83 242.4 442.88C237.27 443.07 230.12 443.36 225.87 443.55C221.46 443.74 221.46 443.74 220.66 443.08C219.68 442.28 219.04 442.02 218.04 442.02C217.62 442.02 217.11 441.93 216.9 441.82C216.38 441.54 214.51 441.21 213.63 441.24C213.18 441.26 212.76 441.15 212.55 440.96C212.31 440.74 211.74 440.63 210.54 440.57C209.62 440.53 208.62 440.41 208.31 440.31C207.99 440.21 207.31 440.1 206.79 440.05C206.27 440 205.39 439.79 204.84 439.57C204.29 439.35 203.61 439.18 203.33 439.18C202.85 439.18 202.07 439.02 198.99 438.31C198.35 438.16 197.63 438.04 197.4 438.04C197.17 438.04 196.54 437.92 196.01 437.77C195.48 437.62 194.54 437.37 193.91 437.21C193.29 437.06 192.22 436.79 191.54 436.62C190.87 436.45 189.8 436.18 189.17 436.02C188.55 435.87 187.23 435.49 186.24 435.18C185.25 434.88 184.33 434.63 184.2 434.63C183.84 434.63 175.25 431.73 173.07 430.88C165.02 427.72 157.93 424.57 155.56 423.1C155.09 422.81 154.06 422.2 153.28 421.75C149.32 419.46 144.59 416.22 140.99 413.34C137.87 410.83 132.54 405.52 130.93 403.29C127.09 397.99 125.48 394.76 124.36 390.12C123.79 387.74 123.88 382.51 124.53 380.65C125.68 377.35 126.35 376.12 128.64 373.15C129.75 371.71 133.57 368.44 134.99 367.73C135.41 367.51 135.97 367.19 136.23 367C137.01 366.46 143.42 363.29 144.85 362.74C146.53 362.09 153.94 359.54 158.02 358.2C170.01 354.27 175.66 351.96 181.24 348.68C187.24 345.15 190.88 340.34 190.34 336.66C189.78 332.87 189.36 331.95 187 329.25C185.49 327.53 180.47 324.11 176.39 322.01C175.69 321.65 171 319.56 169.57 318.98C167.9 318.3 158.98 315.3 158.62 315.3C158.35 315.3 156.97 314.93 155.55 314.49C155.19 314.37 154.55 314.22 154.13 314.14C153.72 314.06 152.99 313.9 152.52 313.77C152.05 313.65 151.16 313.43 150.53 313.28C149.91 313.12 148.96 312.88 148.43 312.73C147.9 312.58 147.21 312.45 146.89 312.45C146.58 312.45 145.96 312.33 145.51 312.17C145.07 312.01 144.46 311.89 144.16 311.89C143.85 311.89 143.07 311.77 142.43 311.62C140.62 311.21 138.59 310.81 136.61 310.46C135.62 310.29 134.19 310.03 133.43 309.88C132.67 309.73 131.69 309.61 131.25 309.61C130.81 309.61 129.99 309.48 129.41 309.33C128.84 309.17 127.97 309.05 127.48 309.05C126.99 309.05 126.1 308.92 125.5 308.76C124.9 308.6 123.98 308.47 123.45 308.47C122.93 308.47 121.99 308.34 121.36 308.19C120.74 308.04 119.71 307.91 119.09 307.9C118.46 307.9 117.44 307.77 116.82 307.62C116.19 307.47 115.3 307.34 114.83 307.34C114.36 307.34 113.66 307.25 113.27 307.14C112.88 307.03 111.47 306.87 110.14 306.77C107.88 306.61 107 306.49 104.41 305.99C103.45 305.81 100.34 305.43 99.67 305.41C98.77 305.4 95.73 305.9 95.25 306.14C94.59 306.48 94.2 306.42 92.1 305.65C88.64 304.38 87.25 303.9 85.75 303.48C69.29 298.81 62.12 296.26 54.4 292.36C50.75 290.52 50.17 290.17 46.26 287.58C42.4 285.02 37.95 280.93 35.02 277.27C32.96 274.68 32.13 273.28 30.31 269.27C29.71 267.96 28.64 264.5 28.64 263.9C28.64 263.6 28.5 262.88 28.33 262.3C27.98 261.07 28.05 255.45 28.45 253.45C29.26 249.36 29.99 247.23 31.85 243.41C33.32 240.39 36 236.15 37.34 234.7C37.73 234.28 38.26 233.64 38.53 233.27C40.01 231.23 44.12 227.38 48.67 223.75C50.31 222.44 55.71 218.88 58.85 217.04C68.19 211.56 81.98 206.43 93.52 204.13C101.23 202.6 113.96 200.99 114.3 201.51C114.66 202.06 114.66 202.62 114.28 203.4C113.97 204.03 113.88 204.59 113.88 205.75C113.88 206.98 113.81 207.37 113.52 207.73C113.15 208.18 113.15 208.18 112.7 207.75C112.22 207.3 111.38 207.2 110.62 207.5C110.38 207.59 109.68 207.81 109.05 207.98C108.43 208.15 107.44 208.41 106.87 208.57C103.02 209.63 92.35 215.13 89.12 217.73C88.78 218 87.99 218.6 87.35 219.07C86.72 219.54 85.68 220.35 85.05 220.87C84.42 221.39 83.64 222 83.31 222.22C81.37 223.54 76.97 229.25 75.24 232.71C74.05 235.09 73.25 238.35 73.4 240.19C73.67 243.45 74.75 246.45 76.36 248.43C76.74 248.9 77.3 249.65 77.6 250.11C80.7 254.71 90.55 259.61 103.27 262.87C107.44 263.94 107.87 264.01 110.03 264.03C112.23 264.06 112.35 264.04 112.83 263.59C113.32 263.13 113.32 263.13 114.14 264.02C114.59 264.51 115.12 264.92 115.32 264.93C117.45 265.04 118.34 265.18 120.79 265.76C122.35 266.12 123.88 266.43 124.2 266.43C124.51 266.43 125.24 266.56 125.81 266.71C126.39 266.86 127.55 266.99 128.41 266.99C129.26 266.99 130.19 267.08 130.48 267.19C130.77 267.3 131.63 267.47 132.41 267.57C133.18 267.67 134.83 268.09 136.08 268.51C138.85 269.43 139.23 269.45 140.12 268.67C140.8 268.07 140.8 268.07 141.7 268.96C142.64 269.89 143.84 270.4 145.06 270.4C145.4 270.4 145.92 270.49 146.21 270.61C146.82 270.84 149.43 271.19 151.03 271.26C151.62 271.28 152.19 271.36 152.3 271.42C152.4 271.49 153.19 271.66 154.04 271.81C154.89 271.96 155.74 272.22 155.92 272.38C156.1 272.54 156.5 272.68 156.82 272.68C157.13 272.68 157.81 272.8 158.32 272.96C158.83 273.11 159.51 273.24 159.84 273.24C160.16 273.24 160.79 273.37 161.24 273.53C161.68 273.68 162.32 273.81 162.66 273.81C162.99 273.81 163.63 273.94 164.08 274.1C164.52 274.25 165.14 274.38 165.46 274.38C165.77 274.38 166.47 274.5 167 274.65C167.53 274.8 168.51 275.06 169.19 275.24C169.87 275.41 170.85 275.66 171.37 275.81C171.89 275.95 173.3 276.33 174.49 276.65C180.17 278.19 186.66 280.25 190.6 281.77C191.17 281.99 191.85 282.25 192.11 282.34C197.89 284.3 209.58 290.19 215.79 294.24C232.45 305.14 243.41 318.53 247.31 332.76C247.69 334.15 248.13 335.71 248.28 336.24C248.43 336.77 248.56 337.47 248.56 337.79C248.56 338.12 248.7 338.96 248.88 339.67C249.35 341.57 249.36 351.2 248.9 353.65C247.56 360.73 247.77 364.78 249.82 370.98C251.73 376.77 256.97 383.16 263.78 388.01C270.37 392.72 280.68 397.35 290.41 399.99C291.2 400.21 292.31 400.51 292.88 400.66C294.91 401.22 298.48 402.08 299.32 402.23C299.79 402.31 300.56 402.47 301.03 402.59C302.3 402.89 306.92 403.74 308.04 403.87C308.4 403.92 309.59 404.08 310.69 404.23C318.78 405.35 333.37 405.8 335.78 405.01C336.29 404.84 337.31 404.65 338.05 404.59C338.78 404.53 339.73 404.37 340.14 404.22C341.94 403.59 342.47 403.57 343.33 404.05C344.3 404.61 345.95 404.67 346.95 404.19C347.5 403.93 347.74 403.92 348.31 404.09C348.81 404.24 349.12 404.25 349.38 404.1C349.62 403.98 350.24 403.95 351.01 404.03C353.24 404.26 359.65 403.97 360.56 403.59C360.86 403.47 361.49 403.38 361.97 403.38C362.45 403.38 363.27 403.26 363.8 403.11C365.36 402.68 366.42 402.41 367.23 402.26C367.65 402.18 368.29 402.02 368.65 401.91C369.01 401.79 369.85 401.56 370.5 401.4C371.15 401.24 372.21 400.97 372.86 400.8C373.52 400.64 374.52 400.39 375.09 400.25C375.66 400.12 376.52 399.9 376.98 399.78C377.45 399.66 378.14 399.5 378.5 399.41C381.9 398.61 392.88 395.06 394.6 394.19C395.07 393.96 396.05 393.53 396.78 393.25C402.77 390.89 411.19 385.73 414.99 382.1C418.8 378.45 420.57 374.15 419.72 370.61C418.43 365.25 412.54 360.54 403.41 357.58C401.43 356.94 399.55 356.36 399.24 356.3C398.93 356.23 398.29 356.06 397.82 355.92C397.35 355.79 396.67 355.62 396.31 355.56C395.12 355.36 395 355.17 395.65 354.5C396.2 353.93 396.21 353.87 396.21 351.98C396.21 350.83 396.1 349.69 395.93 349.15C395.69 348.35 395.69 348.13 395.98 347.04C396.21 346.17 396.31 345.07 396.31 343.2C396.31 339.87 396.62 339.21 397.77 340.11C398.37 340.58 399.04 340.59 400.42 340.13C401.02 339.93 402.11 339.58 402.84 339.36C404.54 338.83 408.11 337.32 410.89 335.94C414.47 334.17 417.32 332.39 421.28 329.45C421.74 329.11 422.51 328.56 422.99 328.21C424.3 327.28 429.16 322.41 430.4 320.79C434.78 315.05 437.09 308.96 437.09 303.17C437.08 300.78 437.03 300.43 436.29 297.68C435.86 296.06 435.44 294.44 435.36 294.08C435.03 292.67 432.68 288.47 431.43 287.09C430.76 286.35 430.1 285.51 429.95 285.22C429.59 284.53 423.34 278.43 422.25 277.7C421.78 277.39 421.12 276.9 420.77 276.61C418.61 274.77 409.77 270 404.91 268.03C400.36 266.19 398.53 266.02 397.46 267.31C396.91 267.98 396.91 267.98 396.6 267.52C396.34 267.11 396.31 266.38 396.35 261.95L396.4 256.86L397.25 256.88C401.24 256.96 407.44 257.44 408.18 257.73C408.44 257.82 409.08 257.9 409.62 257.91C410.16 257.91 410.99 258 411.46 258.11C411.93 258.23 412.78 258.39 413.35 258.47C415.16 258.74 417.66 259.2 418.5 259.42C418.95 259.54 419.83 259.76 420.46 259.92C423.71 260.73 424.68 261.02 429.17 262.48C431.53 263.24 432.37 263.57 436.18 265.14C441.21 267.23 446.99 270.33 451.64 273.45C456.71 276.85 462.51 282.04 465.76 286.07C473.12 295.24 476.86 303.68 478.91 315.77C479.24 317.72 479.36 327.37 479.08 329.43C478.95 330.36 478.79 331.67 478.71 332.34C478.56 333.67 478.26 335.24 477.85 336.89C477.7 337.46 477.4 338.7 477.17 339.64C476.66 341.79 475.2 346.23 474.17 348.82C473.21 351.22 470.02 357.49 468.83 359.34C468.35 360.06 467.64 361.17 467.25 361.8C463.18 368.23 455.08 377 447.78 382.88C440.21 388.98 434.13 392.85 424.62 397.63C412.44 403.76 399.95 408.3 385.09 412.01C377.33 413.94 366.08 416.09 357.38 417.29C352.9 417.91 345.68 418.68 341.66 418.96C338.67 419.18 338.44 419.22 338.44 419.56C338.44 419.86 338.98 420.15 341.28 421.09C352.93 425.83 361.62 433.58 364.52 441.83C367.56 450.45 365.51 459.44 358.47 468.43C357.25 469.99 350.77 476.5 349.5 477.45C349.03 477.81 347.71 478.85 346.57 479.77C339.31 485.6 325.46 493.53 313.15 498.89C308.15 501.07 306.93 501.56 305.67 501.88C304.94 502.07 302.77 502.75 300.84 503.38C291.45 506.48 281.13 508.87 270.55 510.4C268.4 510.71 266.41 510.96 266.13 510.97C265.67 510.97 265.61 511.04 265.61 511.53C265.61 511.91 265.51 512.1 265.32 512.1C265.14 512.1 265.04 511.92 265.04 511.63C265.04 511.23 264.95 511.16 264.47 511.16C263.99 511.16 263.9 511.23 263.9 511.61C263.9 512.23 263.54 512.25 253.29 512.38C248.76 512.43 242.84 512.51 240.13 512.55C237.42 512.59 234.18 512.59 232.93 512.56Z\"/>\n</g>\n</svg>";

  /* ================================================================== v2 additions */

  /* ------------------------------------------------------------------ brand.tsx */
  // The built-in badge, inlined (not an <img>): its tones derive from --mg-accent, bound here to the panel accent.
  var markUid = 0;
  function DefaultMark(props) {
    var size = props.size == null ? 30 : props.size;
    var uidRef = useRef(null);
    if (uidRef.current == null) uidRef.current = "m" + (++markUid);
    var uid = uidRef.current;
    var svg = useMemo(function () {
      return BADGE_SVG.replace(/\b(mg-clip|mg-gap)\b/g, "$1-" + uid).replace(/ width="512" height="512"/, ' width="' + size + '" height="' + size + '"');
    }, [uid, size]);
    return h("span", { "aria-hidden": true, className: "mg-mark", style: { width: size, height: size, "--mg-accent": "var(--accent)" }, dangerouslySetInnerHTML: { __html: svg } });
  }
  // intro plays once (about 1 s) and ends on the static badge; loading is a gentle loop. Reduced motion: no motion.
  function AnimatedMark(props) {
    return h("span", { "aria-hidden": true, className: "mg-motion mg-mark", "data-mode": props.mode || "intro", "data-kind": "builtin" }, h(DefaultMark, { size: props.size }));
  }
  // Live text in two parts; the second one is drawn in the accent.
  function Wordmark(props) {
    var parts = props.parts || ["mist", "gate"];
    return h("span", { className: "mg-wordmark", style: { fontSize: props.size == null ? 16 : props.size } }, parts[0], h("span", null, parts[1]));
  }
  // Logo + wordmark, as in the sidebar and the auth header. `motion` plays the logo's intro once.
  function Brand(props) {
    var logoSize = props.logoSize == null ? 30 : props.logoSize;
    return h("span", { className: "mg-brand" },
      props.motion ? h(AnimatedMark, { size: logoSize, mode: props.motion }) : h(DefaultMark, { size: logoSize }),
      h(Wordmark, { size: props.textSize == null ? 16 : props.textSize, parts: props.parts }));
  }

  /* ------------------------------------------------------------------ copy-button.tsx */
  // Says "Скопировано" for two seconds; if the browser refuses, a toast asks for a manual copy.
  function CopyButton(props) {
    var size = props.size || "sm";
    var st = useState(false), done = st[0], setDone = st[1];
    var toast = useToast();
    function copy() {
      var p = navigator.clipboard && navigator.clipboard.writeText ? navigator.clipboard.writeText(props.value) : Promise.reject(new Error("no clipboard"));
      p.then(function () { setDone(true); setTimeout(function () { setDone(false); }, 2000); }, function () { toast(props.failedLabel || "Не удалось скопировать — скопируй вручную"); });
    }
    return h(Button, { variant: props.variant || "secondary", size: size, full: props.full, onClick: copy },
      h(Icon, { name: done ? "check" : "copy", size: size === "sm" ? 12 : 14 }),
      done ? (props.copiedLabel || "Скопировано") : (props.label || "Копировать"));
  }

  /* ------------------------------------------------------------------ prefs.tsx */
  function currentTheme() { return document.documentElement.getAttribute("data-theme") === "light" ? "light" : "dark"; }
  // 50x28 switch: a round knob that turns into a moon in the dark theme. Uncontrolled, it flips data-theme on <html>.
  function ThemeToggle(props) {
    var st = useState(currentTheme), own = st[0], setOwn = st[1];
    var theme = props.theme || own;
    var dark = theme === "dark";
    function toggle() {
      var next = dark ? "light" : "dark";
      if (props.onThemeChange) props.onThemeChange(next);
      if (!props.theme) { document.documentElement.setAttribute("data-theme", next); setOwn(next); }
    }
    return h("button", { type: "button", onClick: toggle, "aria-label": dark ? (props.toLightLabel || "Светлая тема") : (props.toDarkLabel || "Тёмная тема"), className: cx("mg-theme-toggle", dark && "mg-theme-toggle--dark") },
      h("span", { "aria-hidden": true, className: "mg-theme-toggle__knob" }, h("span", { className: "mg-theme-toggle__dot" })));
  }
  // RU/EN pill of the top bar, the More sheet and the auth screens.
  function LangToggle(props) {
    var st = useState(props.defaultValue || "ru"), own = st[0], setOwn = st[1];
    var value = props.value || own;
    return h(Segmented, { variant: "lang", "aria-label": props["aria-label"] || "Язык", value: value, onValueChange: function (v) { setOwn(v); if (props.onValueChange) props.onValueChange(v); }, options: (props.langs || ["ru", "en"]).map(function (l) { return { value: l, label: l.toUpperCase() }; }) });
  }

  /* ------------------------------------------------------------------ accent-picker.tsx */
  var accentPresets = [
    { id: "mint", color: "#7dd3a0", label: "Мятный" }, { id: "lavender", color: "#b8acf2", label: "Лаванда" }, { id: "sky", color: "#8ec8ea", label: "Небесный" },
    { id: "sand", color: "#dcc68c", label: "Песочный" }, { id: "rose", color: "#e6a6b0", label: "Роза" }, { id: "sage", color: "#b0cc90", label: "Шалфей" }
  ];
  function isHex(s) { return /^#[0-9a-f]{6}$/i.test(s); }
  // Six 38px swatches (the chosen one rings) plus a custom #rrggbb field.
  function AccentPicker(props) {
    var ref = useRef(null);
    var st = useState(props.defaultValue || "#b8acf2"), own = st[0], setOwn = st[1];
    var accent = (props.value || own).toLowerCase();
    function pick(hex) { setOwn(hex); if (props.onChange) props.onChange(hex); }
    var options = accentPresets.map(function (p) { return { value: p.color, label: p.label }; });
    var dr = useState(null), draft = dr[0], setDraft = dr[1];
    var shown = draft != null ? draft : accent.slice(1);
    var valid = isHex("#" + shown);
    return h("div", { className: "mg-accent" },
      h("div", { ref: ref, role: "radiogroup", "aria-label": props["aria-label"] || "Акцент", className: "mg-accent__swatches", onKeyDown: function (e) { radioKeys(e, options, accent, pick, ref.current); } },
        accentPresets.map(function (p) {
          var on = p.color === accent;
          return h("button", { key: p.id, type: "button", role: "radio", "aria-checked": on, "aria-label": p.label, tabIndex: on || (!accentPresets.some(function (x) { return x.color === accent; }) && p.id === "mint") ? 0 : -1, className: "mg-swatch", onClick: function () { pick(p.color); } },
            h("span", { className: "mg-swatch__dot", style: { background: p.color, "--swatch": p.color } }, h("span", { className: "mg-swatch__check" })),
            h("span", { "aria-hidden": true, className: "mg-swatch__label" }, p.label));
        })),
      h("label", { className: "mg-hex" },
        h("span", { className: "mg-hex__label" }, props.customLabel || "Свой"),
        h("span", { className: cx("mg-hex__box", !valid && "mg-hex__box--bad") },
          h("span", { "aria-hidden": true, className: "mg-hex__hash" }, "#"),
          h("input", {
            value: shown, maxLength: 6, spellCheck: false, autoCapitalize: "off", autoComplete: "off", "aria-invalid": !valid, className: "mg-hex__input",
            onChange: function (e) { var v = e.target.value.replace(/[^0-9a-f]/gi, "").slice(0, 6); setDraft(v); if (isHex("#" + v)) pick("#" + v.toLowerCase()); },
            onBlur: function () { setDraft(null); }
          }),
          h("span", { "aria-hidden": true, className: "mg-hex__preview", style: { background: valid ? "#" + shown : "var(--surface-2)" } }))));
  }

  /* ------------------------------------------------------------------ qr-code.tsx */
  // Dark cells on a white card (scanners need the light quiet zone in both themes). `size` is the side in px.
  // A text too long for any QR version calls onFail and draws nothing.
  function QrCode(props) {
    var size = props.size == null ? 132 : props.size;
    var cells = useMemo(function () {
      try {
        var qr = qrcode(0, "M");
        qr.addData(String(props.value));
        qr.make();
        var n = qr.getModuleCount(), d = "";
        for (var y = 0; y < n; y++) for (var x = 0; x < n; x++) if (qr.isDark(y, x)) d += "M" + x + " " + y + "h1v1h-1z";
        return { n: n, d: d };
      } catch (e) { return null; }
    }, [props.value]);
    useEffect(function () { if (!cells && props.onFail) props.onFail(); }, [cells]);
    var n = cells ? cells.n : 25;
    return h("div", { className: "mg-qr" },
      h("svg", { role: "img", "aria-label": props.label, viewBox: "0 0 " + n + " " + n, shapeRendering: "crispEdges", style: { width: size } },
        cells && h("path", { d: cells.d, fill: "#0c0c0e" })));
  }

  /* ------------------------------------------------------------------ chart.tsx */
  // A smooth line through the points. The panel's lib/series.smoothPath is not in the design archive: this is a
  // monotone cubic (no overshoot above the data), which draws the same calm curve.
  function smoothPath(xs, ys) {
    var n = xs.length;
    if (n === 0) return "";
    if (n === 1) return "M" + xs[0] + "," + ys[0];
    var dx = [], m = [], t = [];
    for (var i = 0; i < n - 1; i++) { dx[i] = xs[i + 1] - xs[i]; m[i] = (ys[i + 1] - ys[i]) / dx[i]; }
    t[0] = m[0]; t[n - 1] = m[n - 2];
    for (i = 1; i < n - 1; i++) t[i] = m[i - 1] * m[i] <= 0 ? 0 : (3 * (dx[i - 1] + dx[i])) / ((2 * dx[i] + dx[i - 1]) / m[i - 1] + (dx[i] + 2 * dx[i - 1]) / m[i]);
    var d = "M" + xs[0] + "," + ys[0];
    for (i = 0; i < n - 1; i++) {
      var h3 = dx[i] / 3;
      d += "C" + (xs[i] + h3) + "," + (ys[i] + t[i] * h3) + " " + (xs[i + 1] - h3) + "," + (ys[i + 1] - t[i + 1] * h3) + " " + xs[i + 1] + "," + ys[i + 1];
    }
    return d;
  }
  var CW = 600, CPAD = 4;
  var chartUid = 0;
  function Plot(props) {
    var lines = props.lines, max = props.max, height = props.height, hover = props.hover, onHover = props.onHover;
    var uidRef = useRef(null);
    if (uidRef.current == null) uidRef.current = "mgc" + (++chartUid);
    var uid = uidRef.current;
    var n = lines[0] ? lines[0].values.length : 0;
    function xOf(i) { return n < 2 ? CW / 2 : (i / (n - 1)) * CW; }
    function yOf(v) { return height - CPAD - (Math.min(v, max) / max) * (height - CPAD * 2); }
    var xs = []; for (var i = 0; i < n; i++) xs.push(xOf(i));
    var dotAt = hover != null ? hover : n - 1;
    var primary = lines[0];
    function tone(t) { return t === "accent" ? "var(--chart-line)" : "var(--them)"; }
    function move(e) {
      var box = e.currentTarget.getBoundingClientRect();
      var frac = box.width > 0 ? (e.clientX - box.left) / box.width : 0;
      onHover(n < 2 ? 0 : Math.max(0, Math.min(n - 1, Math.round(frac * (n - 1)))));
    }
    function key(e) {
      if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
        e.preventDefault();
        onHover(Math.max(0, Math.min(n - 1, (hover != null ? hover : n - 1) + (e.key === "ArrowLeft" ? -1 : 1))));
      } else if (e.key === "Escape") onHover(null);
    }
    return h("div", { role: "img", "aria-label": props.label, tabIndex: 0, onPointerMove: move, onPointerDown: move, onPointerLeave: function () { onHover(null); }, onBlur: function () { onHover(null); }, onKeyDown: key, className: "mg-plot", style: { height: height } },
      h("svg", { viewBox: "0 0 " + CW + " " + height, preserveAspectRatio: "none", width: "100%", height: "100%", "aria-hidden": true },
        h("defs", null, lines.map(function (l, k) {
          return h("linearGradient", { key: l.key, id: uid + "-" + k, x1: 0, y1: 0, x2: 0, y2: 1 },
            h("stop", { offset: "0%", stopColor: tone(l.tone), style: { stopOpacity: "var(--chart-fill-" + (k === 0 ? "a" : "b") + ")" } }),
            h("stop", { offset: "100%", stopColor: tone(l.tone), stopOpacity: 0 }));
        })),
        [0.33, 0.66].map(function (g) { return h("line", { key: g, x1: 0, x2: CW, y1: height * g, y2: height * g, stroke: "var(--border)", strokeDasharray: "3 5", vectorEffect: "non-scaling-stroke" }); }),
        n > 1 && lines.map(function (l, k) {
          var d = smoothPath(xs, l.values.map(yOf));
          return h("g", { key: l.key },
            h("path", { d: d + " L" + CW + "," + height + " L0," + height + " Z", fill: "url(#" + uid + "-" + k + ")" }),
            h("path", { d: d, fill: "none", stroke: tone(l.tone), strokeWidth: l.width, strokeLinecap: "round", vectorEffect: "non-scaling-stroke" }));
        })),
      hover != null && n > 1 && h("span", { "aria-hidden": true, className: "mg-plot__guide", style: { left: (hover / (n - 1)) * 100 + "%" } }),
      primary && n > 0 && h("span", { "aria-hidden": true, className: "mg-plot__dot", style: { left: (n < 2 ? 50 : (dotAt / (n - 1)) * 100) + "%", top: yOf(primary.values[dotAt] || 0) } }));
  }
  // A chart card: eyebrow title and optional control, the headline number with its time label and a legend (both follow
  // the hover), then the plot with a y axis and x labels. Lines: first = accent (Hysteria2, 2px), the rest = them (1.5px).
  function ChartCard(props) {
    var hs = useState(null), hover = hs[0], setHover = hs[1];
    var lines = props.lines || [];
    var n = lines[0] ? lines[0].values.length : 0;
    var i = hover != null && hover < n ? hover : null;
    var head = i == null ? props.idle : props.at ? props.at(i) : props.idle;
    var withIcon = props.icon && props.iconTone;
    var legend = props.legend ? (typeof props.legend === "function" ? props.legend(i) : props.legend) : [];
    return h("section", { className: cx("mg-chart", props.className) },
      h("div", { className: "mg-chart__top" },
        h("h2", { className: cx("mg-chart__title", withIcon && "mg-chart__title--icon") }, withIcon && h(IconChip, { icon: props.icon, tone: props.iconTone }), props.title),
        props.control),
      h("div", { className: "mg-chart__head" },
        h("div", { className: "mg-chart__now" }, h("span", { className: "mg-chart__when" }, head.when), h("span", { className: "mg-chart__main" }, head.main)),
        h("ul", { className: "mg-chart__legend" }, legend.map(function (l) {
          return h("li", { key: l.key }, h("i", { className: l.tone === "them" ? "them" : "" }), l.label, " ", h("b", null, l.value));
        }))),
      h("div", { className: "mg-chart__body" },
        h("div", { "aria-hidden": true, className: "mg-chart__y", style: { height: props.height } }, (props.yLabels || []).map(function (y, k) { return h("span", { key: k }, y); })),
        h("div", { className: "mg-chart__plotcol" },
          h(Plot, { lines: lines, max: props.max, height: props.height, hover: i, onHover: setHover, label: props.label }),
          h("div", { "aria-hidden": true, className: "mg-chart__x" }, (props.xLabels || []).map(function (x, k) { return h("span", { key: k }, x); })))));
  }

  /* ------------------------------------------------------------------ palette.tsx */
  // Command palette (Cmd+K / Ctrl+K): groups of items (tag, label, meta); type to filter, arrows and Enter to run.
  function CommandPalette(props) {
    var qs = useState(""), query = qs[0], setQuery = qs[1];
    var as = useState(0), active = as[0], setActive = as[1];
    var listId = useId("mg-pal");
    var input = useRef(null);
    useEffect(function () {
      if (!props.open) return;
      if (input.current) input.current.focus();
      function onKey(e) { if (e.key === "Escape") change(false); }
      document.addEventListener("keydown", onKey);
      return function () { document.removeEventListener("keydown", onKey); };
    }, [props.open]);
    function change(next) { props.onOpenChange(next); if (!next) { setQuery(""); setActive(0); } }
    var q = query.trim().toLowerCase();
    var groups = (props.groups || []).map(function (g) {
      return { title: g.title, items: g.items.filter(function (it) { return !q || [it.label, it.meta || "", it.words || ""].join(" ").toLowerCase().indexOf(q) >= 0; }) };
    }).filter(function (g) { return g.items.length > 0; });
    var flat = [];
    groups.forEach(function (g) { g.items.forEach(function (it) { flat.push(it); }); });
    var current = Math.min(active, flat.length - 1);
    function run(it) { change(false); if (it.onSelect) it.onSelect(); }
    function onKeyDown(e) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        setActive(flat.length ? (current + (e.key === "ArrowDown" ? 1 : -1) + flat.length) % flat.length : 0);
      } else if (e.key === "Enter" && flat[current]) { e.preventDefault(); run(flat[current]); }
    }
    if (!props.open) return null;
    return h(Fragment, null,
      h("div", { className: "mg-palette__backdrop" }),
      h("div", { className: "mg-palette__viewport", onPointerDown: function (e) { if (e.target === e.currentTarget) change(false); } },
        h("div", { role: "dialog", "aria-modal": true, "aria-label": props.title || "Командная палитра", className: "mg-palette" },
          h("div", { className: "mg-field__box" },
            h(Icon, { name: "search", className: "mg-field__search" }),
            h("input", {
              ref: input, role: "combobox", "aria-expanded": true, "aria-controls": listId, "aria-activedescendant": flat[current] ? listId + "-" + flat[current].id : undefined,
              "aria-label": props.placeholder || "Нода, пользователь, раздел…", placeholder: props.placeholder || "Нода, пользователь, раздел…", value: query,
              onChange: function (e) { setQuery(e.target.value); setActive(0); }, onKeyDown: onKeyDown, className: "mg-input mg-input--search"
            })),
          h("div", { id: listId, role: "listbox" },
            groups.map(function (g) {
              return h("div", { key: g.title, role: "group", "aria-label": g.title, className: "mg-palette__group" },
                h("div", { className: "mg-palette__gtitle" }, g.title),
                g.items.map(function (it) {
                  var on = flat[current] === it;
                  return h("div", { key: it.id, id: listId + "-" + it.id, role: "option", "aria-selected": on, className: "mg-palette__item", onClick: function () { run(it); }, onMouseMove: function () { setActive(flat.indexOf(it)); } },
                    h("span", { className: "mg-palette__tag" }, it.tag),
                    h("span", { className: "mg-palette__label" }, it.label),
                    it.meta && h("span", { className: "mg-palette__meta" }, it.meta));
                }));
            }),
            flat.length === 0 && h("div", { role: "status", className: "mg-palette__empty" }, props.emptyLabel || "Ничего не нашлось")))));
  }

  /* ------------------------------------------------------------------ turnstile.tsx */
  // The 65 px block: checkbox, spinner, green check or "!", a label and the CLOUDFLARE sign. It fills the space before
  // Cloudflare's own widget paints over it, and stands in when the script cannot load.
  function TurnstileFrame(props) {
    var status = props.status || "idle";
    var body = [
      h("span", { key: "i", "aria-hidden": true, className: "mg-cf__ind mg-cf__ind--" + status }, status === "error" ? "!" : null),
      h("span", { key: "l", className: "mg-cf__label" }, props.label),
      h("span", { key: "s", className: "mg-cf__sign" }, h("b", null, "CLOUDFLARE"), h("small", null, props.linksLabel || "Конфиденциальность · Условия"))
    ];
    return props.onClick ? h("button", { type: "button", onClick: props.onClick, className: "mg-cf" }, body) : h("div", { role: "status", className: "mg-cf" }, body);
  }

  /* ------------------------------------------------------------------ auth-parts.tsx */
  // Centred column (max 380) shared by sign-in and first-run setup: brand row with an optional slot on the right
  // (the wizard's progress dots), then the content; language and theme sit in the corner.
  function AuthFrame(props) {
    return h("div", { className: cx("mg-auth", props.fill !== false && "mg-auth--fill") },
      h("div", { className: "mg-auth__tools" }, props.tools !== undefined ? props.tools : h(Fragment, null, h(LangToggle, null), h(ThemeToggle, null))),
      h("div", { className: "mg-auth__col" },
        h("div", { className: "mg-auth__brand mg-screen-enter" }, h(Brand, { logoSize: 41, textSize: 20, motion: "intro" }), h("div", { className: "mg-auth__spacer" }), props.aside),
        h("div", { key: props.viewKey, className: "mg-auth__body mg-screen-enter" }, props.children)));
  }
  function StepDots(props) {
    var dots = [];
    for (var i = 0; i < props.total; i++) dots.push(h("span", { key: i, className: cx(i <= props.step && "on", i === props.step && "cur") }));
    return h("div", { role: "img", "aria-label": props.label || "Шаг " + (props.step + 1) + " из " + props.total, className: "mg-dots" }, dots);
  }
  function AuthHeading(props) {
    return h("div", { className: "mg-auth-heading" }, h("h1", null, props.title), props.children && h("p", null, props.children));
  }
  // Primary passkey button with its one-line hint underneath.
  function PasskeyBlock(props) {
    return h("div", { className: "mg-passkey" }, h(Button, { variant: "primary", size: "lg", full: true, disabled: props.disabled, onClick: props.onClick }, props.label), h("span", null, props.hint));
  }
  // "---- другим способом ----" divider that shows or hides the password form.
  function OtherWay(props) {
    return h("button", { type: "button", "aria-expanded": props.open, onClick: props.onToggle, className: "mg-otherway" }, h("i", { "aria-hidden": true }), props.label, h("i", { "aria-hidden": true }));
  }
  // Six digits, mono 22px, tracked wide. Numeric keypad and one-time-code autofill on phones.
  function CodeField(props) {
    var id = useId("mg-otp");
    return h("div", { className: "mg-field" },
      h("label", { htmlFor: id, className: "mg-field__label" }, props.label),
      h("input", {
        id: id, value: props.value, onChange: function (e) { props.onChange(e.target.value.replace(/\D/g, "").slice(0, 6)); },
        inputMode: "numeric", autoComplete: "one-time-code", maxLength: 6, placeholder: "000000", "aria-invalid": !!props.error, "aria-describedby": props.error ? id + "-e" : undefined, className: "mg-code"
      }),
      props.error && h("span", { id: id + "-e", className: "mg-field__error mg-screen-enter" }, props.error));
  }
  // Password field: the TextField look, masked, with the right autofill hint.
  function PasswordField(props) {
    return h(TextField, { label: props.label, type: "password", value: props.value, onChange: function (e) { props.onChange(e.target.value); }, autoComplete: props.autoComplete || "current-password", error: props.error, hint: props.hint });
  }
  // QR + the secret to type by hand, for adding the account to an authenticator app.
  function TotpEnroll(props) {
    return h("div", { className: "mg-totp" },
      h(QrCode, { value: props.uri, label: props.caption }),
      h("div", { className: "mg-totp__t" }, h("b", null, props.caption), h("span", null, String(props.secret).replace(/(.{4})/g, "$1 ").trim())));
  }
  function mmss(ms) {
    var s = Math.max(0, Math.ceil(ms / 1000));
    return String(Math.floor(s / 60)).padStart(2, "0") + ":" + String(s % 60).padStart(2, "0");
  }
  // Lockout: a danger card with a mm:ss countdown to `until` (epoch ms). Calls onExpire at zero.
  function LockedCard(props) {
    var st = useState(function () { return Date.now(); }), now = st[0], setNow = st[1];
    useEffect(function () { var id = setInterval(function () { setNow(Date.now()); }, 1000); return function () { clearInterval(id); }; }, []);
    var left = props.until - now;
    useEffect(function () { if (left <= 0 && props.onExpire) props.onExpire(); }, [left <= 0]);
    return h("div", { role: "alert", className: "mg-locked" },
      h("span", { className: "mg-locked__title" }, props.title),
      h("span", { className: "mg-locked__time", "aria-label": mmss(left) }, mmss(left)),
      props.children && h("span", { className: "mg-locked__body" }, props.children));
  }

  /* ------------------------------------------------------------------ ssh-node-install.tsx (Steps) */
  // Wizard progress: four labelled bars on a computer, one bar with "2 / 4 · label" on a phone.
  function WizardSteps(props) {
    var labels = props.labels || [], current = props.current || 0;
    return h(Fragment, null,
      h("ol", { className: "mg-wsteps", "aria-label": props["aria-label"], style: { "--n": labels.length } }, labels.map(function (label, i) {
        var done = i < current, cur = i === current;
        return h("li", { key: label, "aria-current": cur ? "step" : undefined, className: cx((done || cur) && "on", done && "done", cur && "cur") }, h("i", null), h("span", null, h("b", null, i + 1), label));
      })),
      h("div", { className: "mg-wsteps-m" },
        h("div", { role: "progressbar", "aria-label": labels[current], "aria-valuemin": 1, "aria-valuemax": labels.length, "aria-valuenow": current + 1, className: "mg-wsteps-m__bar" },
          h("span", { style: { width: ((current + 1) / labels.length) * 100 + "%" } })),
        h("span", { "aria-live": "polite" }, current + 1 + " / " + labels.length + " · " + labels[current])));
  }

  var api = {
    Button: Button, buttonClass: buttonClass, IconButton: IconButton,
    TextField: TextField, Select: Select, Switch: Switch, Segmented: Segmented, FilterChips: FilterChips, Stepper: Stepper, Infinite: Infinite,
    StatusPill: StatusPill, StatusDot: StatusDot, kindTextClass: kindTextClass, Notice: Notice, Banner: Banner, QueryError: QueryError, Pending: Pending,
    Card: Card, SectionLabel: SectionLabel, DangerZone: DangerZone, PageTitle: PageTitle, EmptyState: EmptyState,
    Chip: Chip, Kbd: Kbd, Avatar: Avatar, Flag: Flag, FlagText: FlagText, hasFlag: hasFlag,
    Tabs: Tabs, Modal: Modal, Toast: Toast, ToastProvider: ToastProvider, useToast: useToast,
    Icon: Icon, IconChip: IconChip, NavIcon: NavIcon, iconNames: iconNames, navIconNames: Object.keys(navPaths), tones: tones,
    Brand: Brand, DefaultMark: DefaultMark, AnimatedMark: AnimatedMark, Wordmark: Wordmark, CopyButton: CopyButton, ThemeToggle: ThemeToggle, LangToggle: LangToggle,
    AccentPicker: AccentPicker, accentPresets: accentPresets, QrCode: QrCode, ChartCard: ChartCard, smoothPath: smoothPath, CommandPalette: CommandPalette,
    TurnstileFrame: TurnstileFrame, AuthFrame: AuthFrame, StepDots: StepDots, AuthHeading: AuthHeading, PasskeyBlock: PasskeyBlock, OtherWay: OtherWay,
    CodeField: CodeField, PasswordField: PasswordField, TotpEnroll: TotpEnroll, LockedCard: LockedCard, WizardSteps: WizardSteps
  };
  window.Mistgate = Object.assign(window.Mistgate || {}, api);
})();
