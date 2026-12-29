const STARS_KEY = "docs:stars";
const STARS_FRESH_MS = 10 * 60 * 1000;

function savedStars() {
  try {
    return JSON.parse(localStorage.getItem(STARS_KEY));
  } catch {
    return null;
  }
}

function showStars(count) {
  const compact = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 }).format(count);
  const badge = $("#star-count");
  badge.textContent = compact;
  badge.hidden = false;
  badge.parentElement.setAttribute("aria-label", `Star nsh-shadcn on GitHub, ${count} ${count === 1 ? "star" : "stars"}`);
}

async function refreshStars() {
  const response = await fetch(REPO.replace("https://github.com/", "https://api.github.com/repos/"));
  if (!response.ok) return;
  const { stargazers_count: count } = await response.json();
  if (!Number.isInteger(count)) return;
  showStars(count);
  localStorage.setItem(STARS_KEY, JSON.stringify({ count, at: Date.now() }));
}

const stars = savedStars();
if (Number.isInteger(stars?.count)) showStars(stars.count);
if (!(Date.now() - stars?.at < STARS_FRESH_MS)) refreshStars().catch(() => {});
