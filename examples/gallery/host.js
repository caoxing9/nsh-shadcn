export function createHost(player) {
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
