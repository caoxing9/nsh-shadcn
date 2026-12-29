const STAR_CLICKED = "docs:star-clicked";
const SPARK_ANGLES = [-160, -125, -90, -55, -20];

function starMascot() {
  return `<span class="mascot" aria-hidden="true"><svg viewBox="0 0 64 64">
    <path class="mascot-body" d="M32 8 40.8 21.9 56.7 26 46.3 38.6 47.3 55 32 49 16.7 55 17.7 38.6 7.3 26 23.2 21.9Z"/>
    <g class="mascot-cheeks"><ellipse cx="19.5" cy="37" rx="3" ry="1.9"/><ellipse cx="44.5" cy="37" rx="3" ry="1.9"/></g>
    <g class="mascot-gaze"><g class="mascot-eyes"><ellipse cx="25" cy="31" rx="2.9" ry="3.7"/><ellipse cx="39" cy="31" rx="2.9" ry="3.7"/>
      <circle class="mascot-glint" cx="26" cy="29.6" r="1.1"/><circle class="mascot-glint" cx="40" cy="29.6" r="1.1"/></g></g>
    <path class="mascot-lids" d="M21.5 31q3.5 3 7 0M35.5 31q3.5 3 7 0"/>
    <path class="mascot-smile" d="M28.5 37.5q3.5 3.5 7 0"/>
    <path class="mascot-grin" d="M27 37h10q-.6 7-5 7t-5-7Z"/>
  </svg>${SPARK_ANGLES.map((angle) => `<i class="spark" style="--angle:${angle}deg"></i>`).join("")}</span>`;
}

function starButton() {
  return `<span class="star-cta">${starMascot()}<a class="btn lg" href="${REPO}" data-star>${ICON.star} ${tr("Star on GitHub")}</a></span>`;
}

function starAsk() {
  if (localStorage.getItem(STAR_CLICKED)) return "";
  return `<aside class="star-ask asleep" aria-label="${tr("Star nsh-shadcn on GitHub")}">${starMascot()}<span class="snore" aria-hidden="true"><i>z</i><i>z</i><i>z</i></span>
    <div><b>${tr("Did this page help?")}</b><p>${tr("A star on GitHub helps other people find nsh-shadcn.")}</p></div>
    <a class="btn" href="${REPO}" data-star>${ICON.star} ${tr("Star on GitHub")}</a></aside>`;
}

const headerStar = $(".star-buddy");
headerStar.insertAdjacentHTML("afterbegin", starMascot());
headerStar.classList.toggle("thankful", !!localStorage.getItem(STAR_CLICKED));

const wakeInView = new IntersectionObserver((entries) => {
  for (const { isIntersecting, target } of entries) {
    if (!isIntersecting) continue;
    wakeInView.unobserve(target);
    setTimeout(() => target.classList.remove("asleep"), 1100);
  }
}, { threshold: 0.8 });

function wakeMascotsInView() {
  wakeInView.disconnect();
  for (const ask of document.querySelectorAll(".star-ask.asleep")) wakeInView.observe(ask);
}

function lookAt(x, y) {
  for (const mascot of document.querySelectorAll(".mascot")) {
    const box = mascot.getBoundingClientRect();
    const dx = x - (box.left + box.width / 2), dy = y - (box.top + box.height / 2);
    const far = Math.max(Math.hypot(dx, dy), 120);
    mascot.style.setProperty("--look-x", `${(dx / far) * 2.6}px`);
    mascot.style.setProperty("--look-y", `${(dy / far) * 2}px`);
  }
}

let gazeFrame = 0;
if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
  document.addEventListener("pointermove", (e) => {
    cancelAnimationFrame(gazeFrame);
    gazeFrame = requestAnimationFrame(() => lookAt(e.clientX, e.clientY));
  }, { passive: true });
}

document.addEventListener("click", (e) => {
  if (!e.target.closest("[data-star]")) return;
  localStorage.setItem(STAR_CLICKED, "1");
  headerStar.classList.add("thankful");
});
