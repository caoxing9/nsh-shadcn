const DATA = __DATA__;
const ARTICLES = __ARTICLES__;
const GUIDES = ARTICLES.filter((a) => a.section === "guides");
const POSTS = ARTICLES.filter((a) => a.section === "blog");
const BLOCKS = __BLOCKS__;
const FAMILIES = __FAMILIES__;
const REPO = "__REPO__";
const DEMOS = {
  components: { page: "demo/index.html", storage: "__PREFIX__", key: "page" },
  blocks: { page: "blocks-demo/index.html", storage: "__BLOCKS_PREFIX__", key: "block" },
};
const ICON = __ICONS_JSON__;
const TITLES = {
  intro: __TITLE_INTRO__,
  components: __TITLE_COMPONENTS__,
  blocks: __TITLE_BLOCKS__,
  compare: __TITLE_COMPARE__,
  blog: __TITLE_BLOG__,
  component: (c) => `${c.title}: shadcn/ui ${c.title} in Rust for native apps · nsh-shadcn`,
  block: (b) => `${b.title}: a shadcn/ui block in Rust for native apps · nsh-shadcn`,
};
const $ = (s, el = document) => el.querySelector(s);
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
const inline = (s) => esc(String(s).replace(/\[`([^`]+)`\](?:\([^)]*\))?/g, "`$1`")).replace(/`([^`]+)`/g, "<code>$1</code>");
const isBlock = (c) => BLOCKS.includes(c);
const state = { route: null, live: null, tab: "preview", filter: "All" };
const isDark = () => document.documentElement.classList.contains("dark");
