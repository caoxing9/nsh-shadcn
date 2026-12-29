const DATA = __DATA__;
const SHARED = LANG === "en" ? "" : "../";
const GUIDES = ARTICLES.filter((a) => a.section === "guides");
const POSTS = ARTICLES.filter((a) => a.section === "blog");
const BLOCKS = __BLOCKS__.map((b) => ({ ...b, title: tr(b.title) }));
const FAMILIES = __FAMILIES__;
const REPO = "__REPO__";
const DEMOS = {
  components: { page: "demo/index.html", storage: "__PREFIX__", key: "page" },
  blocks: { page: "blocks-demo/index.html", storage: "__BLOCKS_PREFIX__", key: "block" },
};
const ICON = __ICONS_JSON__;
function tr(text, values = {}) {
  const english = text.replace(/\s+/g, " ").trim();
  return (STRINGS[english] ?? english).replace(/\{(\w+)\}/g, (whole, name) => values[name] ?? whole);
}
const readableDate = (iso) => new Intl.DateTimeFormat(LANG, { dateStyle: "long", timeZone: "UTC" }).format(new Date(iso));
const TITLES = {
  intro: tr("nsh-shadcn: shadcn/ui for native Rust apps, on desktop and mobile"),
  components: tr("Components: every shadcn/ui component in Rust · nsh-shadcn"),
  blocks: tr("Blocks: shadcn/ui's dashboard, login and sidebar blocks in Rust · nsh-shadcn"),
  compare: tr("nsh-shadcn compared with shadcn/ui: every component side by side"),
  blog: tr("Blog: native UI in Rust, and how the libraries compare · nsh-shadcn"),
  component: (c) => tr("{title}: shadcn/ui {title} in Rust for native apps · nsh-shadcn", { title: c.title }),
  block: (b) => tr("{title}: a shadcn/ui block in Rust for native apps · nsh-shadcn", { title: b.title }),
};
const $ = (s, el = document) => el.querySelector(s);
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const inline = (s) => esc(String(s).replace(/\[`([^`]+)`\](?:\([^)]*\))?/g, "`$1`")).replace(/`([^`]+)`/g, "<code>$1</code>");
const isBlock = (c) => BLOCKS.includes(c);
const state = { route: null, live: null, tab: "preview", filter: "All" };
const isDark = () => document.documentElement.classList.contains("dark");
