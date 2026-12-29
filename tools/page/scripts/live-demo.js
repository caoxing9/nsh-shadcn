function loadDemo(id) {
  const scheme = isDark() ? "dark" : "light";
  localStorage.setItem(PREFIX + "page", id);
  localStorage.setItem(PREFIX + "bare", "1");
  localStorage.setItem(PREFIX + "scheme", scheme);
  const frame = $("#demo"), loading = $("#loading");
  const src = `${SHARED}demo/index.html?${id}-${scheme}`;
  $("#popout").href = src;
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

function showInDemo(id) {
  const scheme = isDark() ? "dark" : "light";
  localStorage.setItem(PREFIX + "page", id);
  localStorage.setItem(PREFIX + "scheme", scheme);
  $("#popout").href = `${SHARED}demo/index.html?${id}-${scheme}`;
  $("#demo").contentWindow.postMessage({ type: "nsh-shadcn:show", page: id, scheme }, location.origin);
}

async function loadProps(id) {
  const res = await fetch(`${SHARED}components/${id}/props.html`).catch(() => null);
  const box = $(`#props[data-for="${id}"]`), html = res?.ok ? await res.text() : "";
  if (!box) return;
  if (html) box.innerHTML = `<h2>${tr("Props and events")}</h2><p>${tr("In Rust a prop is a setter in snake_case (<code>.default_value(..)</code>); it takes a value, or a closure or signal that follows state.")}</p><div lang="en">${html}</div>`;
  else $('.toc [data-to="props"]')?.remove();
}

function showComponent(c) {
  loadProps(c.id);
  const page = $("#component"), next = document.createElement("template");
  next.innerHTML = componentPage(c);
  if (!page.firstElementChild) {
    page.append(next.content);
    loadDemo(c.id);
    return;
  }
  const content = $(".content", page), kept = $("#panel-preview", page);
  const fresh = $(".content", next.content), at = $("#panel-preview", fresh);
  for (const el of Array.from(content.children)) if (el !== kept) el.remove();
  while (fresh.firstElementChild !== at) kept.before(fresh.firstElementChild);
  at.remove();
  content.append(...fresh.children);
  $(".toc", page).replaceWith($(".toc", next.content));
  kept.hidden = false;
  $(".loading", page).replaceChildren(...$(".loading", at).children);
  showInDemo(c.id);
}

function render() {
  const at = routeFromLocation();
  const c = DATA.find((d) => d.id === at);
  const route = c ? c.id : at;
  const changed = route !== state.route;
  state.route = route;
  if (changed && c) state.tab = "preview";
  renderSidebar();
  pointLanguagesAt(route);
  const main = $("#main");
  if (!$("#view")) main.innerHTML = '<div id="view"></div><div id="component"></div>';
  $("#view").hidden = !!c;
  $("#component").hidden = !c;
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
    document.title = TITLES.component(c);
    if (changed) showComponent(c);
  }
  if (changed) window.scrollTo(0, 0);
  wakeMascotsInView();
  document.body.classList.remove("nav-open");
  if (innerWidth >= 1024) $("#sidebar a.active")?.scrollIntoView({ block: "nearest" });
}
