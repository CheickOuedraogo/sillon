// Petites animations déclenchées par un geste (jamais au simple affichage).

const reduit = () => window.matchMedia("(prefers-reduced-motion: reduce)").matches;

/** `use:rebond` : l'icône cliquée « bat » une fois. */
export function rebond(noeud: HTMLElement) {
  function animer(e: Event) {
    if (reduit()) return;
    const cible = (e.target as Element).closest("button")?.querySelector("svg") ?? noeud.querySelector("svg");
    cible?.animate(
      [{ transform: "scale(1)" }, { transform: "scale(1.45)" }, { transform: "scale(0.88)" }, { transform: "scale(1)" }],
      { duration: 420, easing: "cubic-bezier(0.2, 0.8, 0.2, 1)" },
    );
  }
  noeud.addEventListener("click", animer, true);
  return { destroy: () => noeud.removeEventListener("click", animer, true) };
}

/** Durée d'une transition Svelte, nulle si le système demande moins de mouvement. */
export const duree = (ms: number) => (reduit() ? 0 : ms);
