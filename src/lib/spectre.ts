// Derniers niveaux reçus du moteur. Volontairement hors réactivité Svelte :
// ils changent 25 fois par seconde et ne sont lus que par les canvas.
import { evenements } from "./api";

export const spectre = { niveaux: [] as number[] };

export function ecouterSpectre() {
  return evenements.spectre((n) => (spectre.niveaux = n));
}
