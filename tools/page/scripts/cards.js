function shots(c, loading) {
  return c.thumb
    ? `<img class="light" src="thumbs/${c.id}-light.webp" alt="" loading="${loading}" decoding="async"><img class="dark-img" src="thumbs/${c.id}-dark.webp" alt="" loading="${loading}" decoding="async">`
    : "";
}
function card(c) {
  return `<a class="card" href="${link(c.id)}"><div class="shot">${shots(c, "lazy")}</div>
    <div class="meta"><div><b>${esc(c.title)}</b><small>${esc(c.family)}</small></div><p>${esc(c.description)}</p></div></a>`;
}
