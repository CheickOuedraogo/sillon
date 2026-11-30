// Ouverture et réglages de la lecture aléatoire par étoiles et du générateur de playlist.
import type { Piste } from "./types";

const CLE = "sillon:notes";

function bornes(): { min: number; max: number } {
  try {
    return { min: 3, max: 5, ...JSON.parse(localStorage.getItem(CLE) ?? "{}") };
  } catch {
    return { min: 3, max: 5 };
  }
}

class ChoixAleatoire {
  ouvert = $state(false);
  pistes = $state<Piste[]>([]);
  source = $state("");
  min = $state(bornes().min);
  max = $state(bornes().max);
  /** Vrai : on génère une playlist au lieu de lancer une simple lecture. */
  playlist = $state(false);
  /** Nombre de titres de la playlist générée (0 = tous). */
  taille = $state(20);

  ouvrir(pistes: Piste[], source: string) {
    this.playlist = false;
    ({ min: this.min, max: this.max } = bornes());
    this.pistes = pistes;
    this.source = source;
    this.ouvert = true;
  }

  /** Toutes les notes par défaut : une bibliothèque neuve n'en a aucune. */
  generer(pistes: Piste[]) {
    this.playlist = true;
    this.min = 0;
    this.max = 5;
    this.pistes = pistes;
    this.source = "Tirée au hasard dans toute ta bibliothèque";
    this.ouvert = true;
  }

  retenir() {
    localStorage.setItem(CLE, JSON.stringify({ min: this.min, max: this.max }));
  }
}

export const choixAleatoire = new ChoixAleatoire();
