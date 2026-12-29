const demoOf = (c) => isBlock(c) ? DEMOS.blocks : DEMOS.components;

function rememberInDemo(c) {
  const demo = demoOf(c), scheme = isDark() ? "dark" : "light";
  const page = c.name ?? c.id, src = `${SHARED}${demo.page}?${page}-${scheme}`;
  localStorage.setItem(demo.storage + demo.key, page);
  localStorage.setItem(demo.storage + "scheme", scheme);
  $("#popout").href = src;
  return { page, scheme, src };
}

function loadDemo(c) {
  localStorage.setItem(demoOf(c).storage + "bare", "1");
  const { src } = rememberInDemo(c);
  const frame = $("#demo"), loading = $("#loading");
  loading.classList.remove("done");
  frame.onload = () => whenStarted(frame, () => loading.classList.add("done"));
  frame.contentWindow.location.replace(new URL(src, document.baseURI));
}

function whenStarted(frame, done) {
  const status = frame.contentDocument?.getElementById("status");
  if (!status) return done();
  const check = () => {
    if (!status.hidden && !status.classList.contains("failed")) return;
    watch.disconnect();
    frame.contentWindow.requestAnimationFrame(() => frame.contentWindow.requestAnimationFrame(done));
  };
  const watch = new MutationObserver(check);
  watch.observe(status, { attributes: true });
  check();
}

function showInDemo(c) {
  const { page, scheme } = rememberInDemo(c);
  $("#demo").contentWindow.postMessage({ type: "nsh-shadcn:show", page, scheme }, location.origin);
}

async function loadProps(id) {
  const res = await fetch(`${SHARED}components/${id}/props.html`).catch(() => null);
  const box = $(`#props[data-for="${id}"]`), html = res?.ok ? await res.text() : "";
  if (!box) return;
  if (html) box.innerHTML = `<h2>${tr("Props and events")}</h2><p>${tr("In Rust a prop is a setter in snake_case (<code>.default_value(..)</code>); it takes a value, or a closure or signal that follows state.")}</p><div lang="en">${html}</div>`;
  else $('.toc [data-to="props"]')?.remove();
}

async function loadBlockCode(b) {
  const res = await fetch(`${SHARED}${b.id}.rs`).catch(() => null);
  const code = res?.ok ? await res.text() : "";
  const box = $(`#block-code[data-for="${b.id}"]`);
  if (!box) return;
  box.innerHTML = code ? codeblock(code, { label: `src/${b.module}.rs` })
    : `<p class="prose">${tr(`The code did not load. <a href="{source}">Read its source</a>.`, { source: b.source })}</p>`;
}

function showLive(c) {
  const page = $("#live"), next = document.createElement("template");
  const sameDemo = state.live && demoOf(state.live) === demoOf(c);
  state.live = c;
  next.innerHTML = isBlock(c) ? blockPage(c) : componentPage(c);
  if (isBlock(c)) loadBlockCode(c);
  else loadProps(c.id);
  if (!sameDemo) {
    page.replaceChildren(next.content);
    loadDemo(c);
    return;
  }
  const content = $(".content", page), kept = $("#panel-preview", page);
  const fresh = $(".content", next.content), at = $("#panel-preview", fresh);
  for (const el of Array.from(content.children)) if (el !== kept) el.remove();
  while (fresh.firstElementChild !== at) kept.before(fresh.firstElementChild);
  at.remove();
  content.append(...fresh.children);
  $(".toc", page)?.replaceWith($(".toc", next.content));
  kept.hidden = false;
  $(".loading", page).replaceChildren(...$(".loading", at).children);
  showInDemo(c);
}

function render() {
  const at = routeFromLocation();
  const c = [...DATA, ...BLOCKS].find((d) => d.id === at);
  const route = c ? c.id : at;
  const changed = route !== state.route;
  state.route = route;
  if (changed && c) state.tab = "preview";
  renderSidebar();
  pointLanguagesAt(route);
  const main = $("#main");
  if (!$("#view")) main.innerHTML = '<div id="view"></div><div id="live"></div>';
  $("#view").hidden = !!c;
  $("#live").hidden = !c;
  if (route === "intro") {
    $("#view").innerHTML = introPage();
    document.title = TITLES.intro;
  } else if (route === "components") {
    $("#view").innerHTML = componentsPage();
    document.title = TITLES.components;
  } else if (route === "blocks") {
    $("#view").innerHTML = blocksPage();
    document.title = TITLES.blocks;
  } else if (route === "compare") {
    if (changed) $("#view").innerHTML = comparePage();
    document.title = TITLES.compare;
  } else if (route === "blog") {
    $("#view").innerHTML = blogPage();
    document.title = TITLES.blog;
  } else if (!c) {
    if (changed) showArticle(ARTICLES.find((a) => a.id === route));
  } else {
    $("#view").innerHTML = "";
    document.title = isBlock(c) ? TITLES.block(c) : TITLES.component(c);
    if (changed) showLive(c);
  }
  if (changed) window.scrollTo(0, 0);
  wakeMascotsInView();
  document.body.classList.remove("nav-open");
  if (innerWidth >= 1024) $("#sidebar a.active")?.scrollIntoView({ block: "nearest" });
}
