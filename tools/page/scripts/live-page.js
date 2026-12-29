function livePreview(c) {
  return `<div class="preview">
    <div class="preview-bar"><span class="live-dot"></span><span>${tr("Live on NSH's web runtime")}</span><span class="spacer"></span>
      <button class="icon-btn" id="reload" aria-label="${tr("Reload the preview")}" title="${tr("Reload")}">${ICON.refresh}</button>
      <a class="icon-btn" id="popout" href="${SHARED}${demoOf(c).page}" target="_blank" rel="noopener" aria-label="${tr("Open in a new tab")}" title="${tr("Open in a new tab")}">${ICON.external}</a></div>
    <div class="stage${isBlock(c) ? " window" : ""}"><iframe id="demo" title="${tr("The live component")}"></iframe>
      <div class="loading" id="loading">${shots(c, "eager")}<p><span class="spinner"></span>${tr("Starting NSH…")}</p></div></div>
  </div>`;
}

function tabbedPanels(panels) {
  const tabs = Object.entries(panels);
  return `<div class="tabs" role="tablist" id="preview">${tabs.map(([id, [label]]) =>
    `<button class="tab" role="tab" data-tab="${id}" aria-selected="${state.tab === id}">${label}</button>`).join("")}</div>
    ${tabs.map(([id, [, content]]) => `<div class="panel" id="panel-${id}" ${state.tab === id ? "" : "hidden"}>${content}</div>`).join("")}`;
}

function neighbors(id) {
  const list = [DATA, BLOCKS].find((pages) => pages.some((page) => page.id === id)) ?? [];
  const i = list.findIndex((page) => page.id === id);
  return { prev: list[i - 1], next: list[i + 1] };
}

function pager(c) {
  const { prev, next } = neighbors(c.id);
  return `<nav class="pager">
    ${prev ? `<a href="${link(prev.id)}"><small>${ICON.left} ${tr("Previous")}</small><span>${esc(prev.title)}</span></a>` : ""}
    ${next ? `<a class="next" href="${link(next.id)}"><small>${tr("Next")} ${ICON.right}</small><span>${esc(next.title)}</span></a>` : ""}
  </nav>`;
}
