const PLATFORMS = ["macOS", "iOS", "Android", "Windows", "Linux", "Web"];
const RUST = `use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

#[component]
fn Toolbar() -> impl IntoElement {
    view()
        .flex_row()
        .gap_2()
        .child(ui::button("Save").on_press(|| save()))
        .child(ui::button("Cancel").outline())
        .child(ui::button("Delete").destructive().sm())
        .child(ui::icon_button(IconName::Plus, "Add").ghost())
}`;
const TSX = `import { Button } from "nsh-shadcn";

export default function Toolbar() {
  return <Button label="Save" variant="outline" size="sm" onPress={save} />;
}`;
const INSTALL = { "New Rust app": "__NEW_APP__", "Rust": "cargo add nsh-shadcn", "TSX / any NSH app": "nsh add nsh-shadcn" };

function introPage() {
  const featured = ["button", "card", "dialog", "calendar", "dropdown-menu", "chart", "field", "sidebar", "message-scroller"]
    .map((id) => DATA.find((c) => c.id === id)).filter(Boolean);
  const tabs = Object.keys(INSTALL);
  return `<div class="page"><div class="content">
  <section class="hero">
    <a class="announce" href="${REPO}/releases/tag/v__VERSION__"><b>${tr("New")}</b>${tr("v{version} runs on NSH {nsh}", { version: "__VERSION__", nsh: "__NSH_MINOR__" })} ${ICON.arrow}</a>
    <h1>${tr("shadcn/ui, drawn natively.")}</h1>
    <p class="lead">${tr(`shadcn/ui for native Rust apps, on desktop and mobile: every component of new-york-v4, with its own
      classes, variants and look, drawn by <a href="https://nsh.dev">NSH</a> with native views. TSX apps can use it too.`)}</p>
    <div class="actions">
      <a class="btn primary lg" href="components/">${tr("Browse components")} ${ICON.arrow}</a>
      ${starButton()}
    </div>
    <div class="install" id="install">
      <div class="install-tabs" role="tablist">${tabs.map((t, i) => `<button role="tab" data-install="${esc(t)}" aria-selected="${i === 0}">${esc(tr(t))}</button>`).join("")}</div>
      <div id="install-code">${codeblock(INSTALL[tabs[0]], { lang: "sh" })}</div>
    </div>
    <div class="platforms">${PLATFORMS.map((p) => `<span class="badge">${tr(p)}</span>`).join("")}</div>
  </section>
  <div class="section-head"><div><h2>${tr("Components")}</h2><p>${tr(`{count} components, <a href="compare/">compared with shadcn/ui</a> in light and dark.`, { count: DATA.length })}</p></div>
    <a class="btn sm" href="components/">${tr("View all")} ${ICON.arrow}</a></div>
  <div class="grid">${featured.map(card).join("")}</div>
  <div class="features">
    <div class="feature"><div class="ic">${ICON.classes}</div><h3>${tr("shadcn's own classes")}</h3><p>${tr("Every class string is copied from shadcn's source; each page lists the few places NSH needs another.")}</p></div>
    <div class="feature"><div class="ic">${ICON.native}</div><h3>${tr("Native views")}</h3><p>${tr("No web view: NSH draws them with the platform's views, on desktop, mobile and the web.")}</p></div>
    <div class="feature"><div class="ic">${ICON.rust}</div><h3>${tr("Rust and TSX")}</h3><p>${tr("An nshm: one crate a Rust app calls and a TSX app imports, with props named as shadcn's.")}</p></div>
    <div class="feature"><div class="ic">${ICON.live}</div><h3>${tr("Live here")}</h3><p>${tr("Every page runs the component on NSH's web runtime. Press, type and open things.")}</p></div>
  </div>
  <div class="prose">
  <h2 id="rust">${tr("Use it from Rust")}</h2>
  ${codeblock(RUST, { label: "src/toolbar.rs" })}
  <p>${tr(`Each component has a constructor taking what it needs (<code>button("Save")</code>, <code>badge("New")</code>,
  <code>card()</code>) and setters named as shadcn's props (<code>.variant(..)</code>, <code>.size(..)</code>,
  <code>.disabled(..)</code>), with shorthands for the variants (<code>.outline()</code>, <code>.sm()</code>).
  Restyle one as you would with <code>className</code>: <code>.app_class("w-full")</code>. Its classes come last, so
  they win. Every component page shows the Rust that draws it under <b>Rust</b>.`)}</p>
  <h2 id="tsx">${tr("Use it from TSX")}</h2>
  ${codeblock(TSX, { label: "src/Toolbar.tsx" })}
  <p>${tr("Components keep their Rust names; props are camelCase.")}</p>
  <h2 id="theme">${tr("Theme")}</h2>
  <p>${tr(`The components draw on the app's theme, whose tokens are shadcn's (<code>background</code>, <code>primary</code>,
  <code>muted-foreground</code>, <code>radius</code>…). NSH's default theme is shadcn's neutral; set
  <code>"theme"</code> in <code>nsh.json</code> to a file of shadcn <code>cssVars</code> (from shadcn's themes or
  tweakcn) for another look. Light and dark follow the system.`)}</p>
  <h2 id="differences">${tr("Differences from the browser")}</h2>
  <p>${tr(`A component uses shadcn's own class strings. Where NSH has no equivalent (descendant selectors, some
  <code>calc()</code>, tw-animate-css…), its page lists what it does instead, under <b>Where NSH differs</b>.`)}</p>
  <div class="callout">${ICON.info}<p>${tr(`Requires NSH {nsh} (<code>nsh-core</code> and <code>nsh-base</code>). An app still
  on NSH 0.11.0 stays on <code>nsh-shadcn = "=0.1.6"</code>, one on NSH 0.10 on <code>"=0.1.3"</code>, one on NSH 0.9 on
  <code>"=0.1.2"</code>, one on NSH 0.7 on <code>"=0.1.0"</code>.`, { nsh: "__NSH__" })}</p></div>
  </div>
  </div>
  <aside class="toc"><p>${tr("On this page")}</p>
    <a data-to="install">${tr("Install")}</a><a data-to="rust">${tr("Use it from Rust")}</a><a data-to="tsx">${tr("Use it from TSX")}</a>
    <a data-to="theme">${tr("Theme")}</a><a data-to="differences">${tr("Differences")}</a></aside>
  </div>`;
}

function componentsPage() {
  const list = DATA.filter((c) => state.filter === "All" || c.family === state.filter);
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="./">${tr("Docs")}</a>${ICON.right}<span>${tr("Components")}</span></div>
    <h1>${tr("Components")}</h1>
    <p class="lead">${tr("{count} components of shadcn/ui's new-york-v4, each running live on its page.", { count: DATA.length })}</p>
    <div class="filters" style="margin-top:24px">${["All", ...FAMILIES].map((f) =>
      `<button data-filter="${esc(f)}" aria-pressed="${f === state.filter}">${esc(tr(f))}</button>`).join("")}</div>
    <div class="grid">${list.map(card).join("")}</div>
  </div></div>`;
}

function componentPage(c) {
  const i = DATA.indexOf(c);
  const prev = DATA[i - 1], next = DATA[i + 1];
  const notes = c.notes.length ? `<h2 id="differs">${tr("Where NSH differs")}</h2>
    <p class="prose" style="color:var(--muted-foreground)">${tr("The component uses shadcn's own classes; these are the places NSH needs something else.")}</p>
    <ul class="notes" lang="en">${c.notes.map((n) => `<li>${inline(n)}</li>`).join("")}</ul>` : "";
  const code = c.usage ? `<div class="callout" style="margin-top:0">${ICON.info}<p>${tr(`The Rust that draws the preview, from
      <a href="{gallery}">the gallery</a> (<code>use nsh_shadcn as ui;</code>).`, { gallery: c.gallery })}</p></div>${codeblock(c.usage)}`
    : `<p class="prose">${tr(`See <a href="{gallery}">the gallery's source</a>.`, { gallery: c.gallery })}</p>`;
  return `<div class="page"><div class="content">
    <div class="crumbs"><a href="components/">${tr("Components")}</a>${ICON.right}<span>${esc(tr(c.family))}</span></div>
    <h1>${esc(c.title)}</h1>
    <p class="lead">${esc(tr(c.description))}</p>
    <div class="actions">
      <a class="btn sm" href="${c.source}">${ICON.github} ${tr("Source")}</a>
      <a class="btn sm" href="${c.shadcn}">${tr("shadcn/ui docs")} ${ICON.external}</a>
      <button class="btn sm" id="copy-page" title="${tr("Copy this page as Markdown, for a coding agent")}">${ICON.copy} ${tr("Copy page")}</button>
      <a class="btn sm" href="${SHARED}components/${c.id}.md">Markdown</a>
      ${c.partial ? `<span class="badge warn" title="${esc(c.partial)}">${esc(c.partial)}</span>` : ""}
    </div>
    <div class="tabs" role="tablist" id="preview">
      <button class="tab" role="tab" data-tab="preview" aria-selected="${state.tab === "preview"}">${tr("Preview")}</button>
      <button class="tab" role="tab" data-tab="code" aria-selected="${state.tab === "code"}">Rust</button>
      <button class="tab" role="tab" data-tab="tsx" aria-selected="${state.tab === "tsx"}">TSX</button>
    </div>
    <div class="panel" id="panel-preview" ${state.tab === "preview" ? "" : "hidden"}>
      <div class="preview">
        <div class="preview-bar"><span class="live-dot"></span><span>${tr("Live on NSH's web runtime")}</span><span class="spacer"></span>
          <button class="icon-btn" id="reload" aria-label="${tr("Reload the preview")}" title="${tr("Reload")}">${ICON.refresh}</button>
          <a class="icon-btn" id="popout" href="${SHARED}demo/index.html" target="_blank" rel="noopener" aria-label="${tr("Open in a new tab")}" title="${tr("Open in a new tab")}">${ICON.external}</a></div>
        <div class="stage"><iframe id="demo" title="${tr("The live component")}"></iframe>
          <div class="loading" id="loading">${shots(c, "eager")}<p><span class="spinner"></span>${tr("Starting NSH…")}</p></div></div>
      </div>
    </div>
    <div class="panel" id="panel-code" ${state.tab === "code" ? "" : "hidden"}>${code}</div>
    <div class="panel" id="panel-tsx" ${state.tab === "tsx" ? "" : "hidden"}>${codeblock(c.tsx)}</div>
    <h2 id="install">${tr("Installation")}</h2>
    ${codeblock("cargo add nsh-shadcn   # a Rust app\nnsh add nsh-shadcn     # any NSH app, TSX included", { lang: "sh" })}
    <div id="props" class="props" data-for="${c.id}"></div>
    ${notes}
    ${starAsk()}
    <nav class="pager">
      ${prev ? `<a href="${link(prev.id)}"><small>${ICON.left} ${tr("Previous")}</small><span>${esc(prev.title)}</span></a>` : ""}
      ${next ? `<a class="next" href="${link(next.id)}"><small>${tr("Next")} ${ICON.right}</small><span>${esc(next.title)}</span></a>` : ""}
    </nav>
  </div>
  <aside class="toc"><p>${tr("On this page")}</p><a data-to="preview">${tr("Preview")}</a><a data-to="install">${tr("Installation")}</a><a data-to="props">${tr("Props and events")}</a>
    ${c.notes.length ? `<a data-to="differs">${tr("Where NSH differs")}</a>` : ""}</aside>
  </div>`;
}
