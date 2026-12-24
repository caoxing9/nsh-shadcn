// The gallery's page on the web (nsh.json `web.host`). The docs site
// (tools/preview.py) embeds the gallery in an iframe and shows another
// component by posting it `{ type: "nsh-shadcn:show", page, scheme }`: the
// app, already running, turns to that page (`on_host_event("show", ..)` in
// src/lib.rs) instead of the iframe loading again.
export function createHost(player) {
  // `nsh test` runs this module headless too, where there is no window.
  if (typeof window !== "undefined") {
    window.addEventListener("message", (e) => {
      if (e.origin !== location.origin || e.data?.type !== "nsh-shadcn:show") return;
      const { page, scheme } = e.data;
      player.hostEvent("show", { page: String(page), scheme: String(scheme) });
    });
  }
  return {
    call(name) {
      throw new Error(`no host function ${name}`);
    },
  };
}
