const copyBlock = (b, className = "") =>
  `<button class="btn sm ${className}" data-copy-file="${SHARED}${b.id}.rs">${ICON.copy} ${tr("Copy code")}</button>`;

function blockCard(b) {
  return `<div class="card"><a class="shot" href="${link(b.id)}" aria-label="${esc(b.title)}">${shots(b, "lazy")}</a>
    <div class="meta"><div><a href="${link(b.id)}"><b>${esc(b.title)}</b></a>${copyBlock(b)}</div><p>${esc(tr(b.description))}</p></div></div>`;
}

function blocksPage() {
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="./">${tr("Docs")}</a>${ICON.right}<span>${tr("Blocks")}</span></div>
    <h1>${tr("Blocks")}</h1>
    <p class="lead">${tr(`shadcn/ui's blocks, built with these components: whole windows to copy into an app. Open one to use it live;
      its code is one Rust file.`)}</p>
    <div class="actions"><a class="btn sm" href="${REPO}/tree/main/examples/blocks">${ICON.github} ${tr("Source")}</a>
      <a class="btn sm" href="https://ui.shadcn.com/blocks">${tr("shadcn/ui's blocks")} ${ICON.external}</a></div>
    <div class="grid blocks">${BLOCKS.map(blockCard).join("")}</div>
  </div></div>`;
}

function blockPage(b) {
  const file = `src/${b.module}.rs`;
  const code = `<div id="block-code" data-for="${b.id}"><p class="prose">${tr("Loading the code…")}</p></div>`;
  return `<div class="page wide"><div class="content">
    <div class="crumbs"><a href="blocks/">${tr("Blocks")}</a>${ICON.right}<span>${esc(b.title)}</span></div>
    <h1>${esc(b.title)}</h1>
    <p class="lead">${esc(tr(b.description))}</p>
    <div class="actions">
      ${copyBlock(b, "primary")}
      <a class="btn sm" href="${b.source}">${ICON.github} ${tr("Source")}</a>
      <a class="btn sm" href="https://ui.shadcn.com/view/new-york-v4/${b.shadcn}">${tr("shadcn/ui's {name}", { name: b.shadcn })} ${ICON.external}</a>
    </div>
    ${tabbedPanels({ preview: [tr("Preview"), livePreview(b)], code: [tr("Code"), code] })}
    <h2 id="use">${tr("Use it")}</h2>
    <div class="prose">
      <p>${tr("Copy the code into <code>{file}</code>, or fetch it there, and add the crates it uses:", { file })}</p>
      ${codeblock(`curl -fsSL ${new URL(`${SHARED}${b.id}.rs`, document.baseURI)} -o ${file}\ncargo add ${b.crates.join(" ")}`, { lang: "sh" })}
      <p>${tr("Then draw it as the content of a window:")}</p>
      ${codeblock(`mod ${b.module};\n\nview().flex_1().child(${b.module}::page())`)}
    </div>
    ${starAsk()}
    ${pager(b)}
  </div></div>`;
}
