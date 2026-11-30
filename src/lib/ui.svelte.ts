// Préférences d'affichage persistées localement.
const CLE = "sillon:ui";

function lire(): { panneauFile: boolean } {
  try {
    return { panneauFile: true, ...JSON.parse(localStorage.getItem(CLE) ?? "{}") };
  } catch {
    return { panneauFile: true };
  }
}

export const ui = $state(lire());

$effect.root(() => {
  $effect(() => {
    localStorage.setItem(CLE, JSON.stringify({ panneauFile: ui.panneauFile }));
  });
});
