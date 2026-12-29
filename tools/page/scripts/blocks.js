const copyBlock = (b, className = "") =>
  `<button class="btn sm ${className}" data-copy-file="${b.id}.rs" title="Copy its Rust, one file to paste into an app">${ICON.copy} Copy code</button>`;

function blockCard(b) {
  return `<div class="card"><a class="shot" href="${link(b.id)}" aria-label="${esc(b.title)}, live">${shots(b, "lazy")}</a>
    <div class="meta"><div><a href="${link(b.id)}"><b>${esc(b.title)}</b></a>${copyBlock(b)}</div><p>${esc(b.description)}</p></div></div>`;
}

function blocksPage() {
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="./">Docs</a>${ICON.right}<span>Blocks</span></div>
    <h1>Blocks</h1>
    <p class="lead">shadcn/ui's blocks, built with these components: whole windows to copy into an app. Open one to use it live;
      its code is one Rust file.</p>
    <div class="actions"><a class="btn sm" href="${REPO}/tree/main/examples/blocks">${ICON.github} Source</a>
      <a class="btn sm" href="https://ui.shadcn.com/blocks">shadcn/ui's blocks ${ICON.external}</a></div>
    <div class="grid blocks">${BLOCKS.map(blockCard).join("")}</div>
  </div></div>`;
}

function blockPage(b) {
  const file = `src/${b.module}.rs`;
  const code = `<div id="block-code" data-for="${b.id}"><p class="prose">Loading the code…</p></div>`;
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="blocks/">Blocks</a>${ICON.right}<span>${esc(b.title)}</span></div>
    <h1>${esc(b.title)}</h1>
    <p class="lead">${esc(b.description)}</p>
    <div class="actions">
      ${copyBlock(b, "primary")}
      <a class="btn sm" href="${b.source}">${ICON.github} Source</a>
      <a class="btn sm" href="https://ui.shadcn.com/view/new-york-v4/${b.shadcn}">shadcn/ui's ${b.shadcn} ${ICON.external}</a>
    </div>
    ${tabbedPanels({ preview: ["Preview", livePreview(b)], code: ["Code", code] })}
    <h2 id="use">Use it</h2>
    <div class="prose">
      <p>Copy the code into <code>${file}</code>, or fetch it there, and add the crates it uses:</p>
      ${codeblock(`curl -fsSL ${new URL(`${b.id}.rs`, document.baseURI)} -o ${file}\ncargo add ${b.crates.join(" ")}`, { lang: "sh" })}
      <p>Then draw it as the content of a window:</p>
      ${codeblock(`mod ${b.module};\n\nview().flex_1().child(${b.module}::page())`)}
    </div>
    ${starAsk()}
    ${pager(b)}
  </div></div>`;
}
