// Préférences d'affichage persistées localement.
const CLE = "sillon:ui";

function lire(): { panneauFile: boolean; bandeParoles: boolean } {
  try {
    return { panneauFile: true, bandeParoles: true, ...JSON.parse(localStorage.getItem(CLE) ?? "{}") };
  } catch {
    return { panneauFile: true, bandeParoles: true };
  }
}

export const ui = $state(lire());

/** Fenêtres ouvertes, jamais restaurées au lancement. */
export const dialogues = $state({ son: false, aide: false });

$effect.root(() => {
  $effect(() => {
    localStorage.setItem(CLE, JSON.stringify({ panneauFile: ui.panneauFile, bandeParoles: ui.bandeParoles }));
  });
});
