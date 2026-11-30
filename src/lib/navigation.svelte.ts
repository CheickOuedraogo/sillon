import type { Vue } from "./types";

// Historique simple façon navigateur : précédent / suivant.
export const nav = $state({
  pile: [{ type: "accueil" }] as Vue[],
  index: 0,
  recherche: "",
});

export function vueCourante(): Vue {
  return nav.pile[nav.index];
}

export function aller(vue: Vue) {
  const courante = vueCourante();
  if (JSON.stringify(courante) === JSON.stringify(vue)) return;
  nav.pile = [...nav.pile.slice(0, nav.index + 1), vue];
  nav.index = nav.pile.length - 1;
}

export function retour() {
  if (nav.index > 0) nav.index--;
}

export function avancer() {
  if (nav.index < nav.pile.length - 1) nav.index++;
}
