// Réglages de l'utilisateur : son, enchaînement, couleur. Persistés localement.
import { api } from "./api";
import { accentDepuis, ACCENT_DEFAUT } from "./couleurs";

const CLE = "sillon:reglages";

export const FREQUENCES = ["31", "62", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];
export const GAIN_MAX = 12;
export const FONDU_MAX = 12;

export const PRESELECTIONS: Record<string, number[]> = {
  Neutre: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  Basses: [6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
  Aigus: [0, 0, 0, 0, 0, 1, 2, 4, 5, 6],
  Voix: [-3, -2, -1, 1, 3, 4, 4, 2, 0, -1],
  Rock: [4, 3, 2, 0, -1, -1, 1, 3, 4, 4],
  "Hip-hop": [5, 5, 3, 1, -1, -1, 1, 0, 2, 3],
  Électro: [5, 4, 1, 0, -2, 1, 0, 2, 4, 5],
  Acoustique: [3, 3, 2, 0, 1, 1, 2, 3, 2, 1],
  "Petit volume": [5, 4, 2, 0, -1, -1, 0, 2, 4, 5],
};

export const ACCENTS = ["#ff7a45", "#ff5d8f", "#b18cff", "#5aa9ff", "#2fd3c0", "#6fdc7a", "#ffc247"];

interface Valeurs {
  egaliseurActif: boolean;
  gains: number[];
  fondu: number;
  normaliser: boolean;
  /** À la fin de la file, continue avec des titres proches. */
  lectureContinue: boolean;
  /** Aléatoire : favorise les titres bien notés ou likés. */
  melangePondere: boolean;
  /** Aléatoire : évite deux titres de suite du même artiste ou album. */
  melangeEspace: boolean;
  /** Aléatoire : mélange les albums, joués chacun dans l'ordre. */
  melangeAlbums: boolean;
  /** « pochette » ou une couleur fixe. */
  accent: string;
}

const defaut: Valeurs = {
  egaliseurActif: false,
  gains: [...PRESELECTIONS.Neutre],
  fondu: 0,
  normaliser: false,
  lectureContinue: false,
  melangePondere: true,
  melangeEspace: true,
  melangeAlbums: false,
  accent: "pochette",
};

function lire(): Valeurs {
  try {
    const v = { ...defaut, ...JSON.parse(localStorage.getItem(CLE) ?? "{}") };
    if (!Array.isArray(v.gains) || v.gains.length !== FREQUENCES.length) v.gains = [...defaut.gains];
    return v;
  } catch {
    return { ...defaut };
  }
}

export const reglages = $state(lire());

$effect.root(() => {
  $effect(() => localStorage.setItem(CLE, JSON.stringify(reglages)));
  // Le moteur applique les réglages aussitôt, même en cours de lecture.
  $effect(() => {
    api
      .reglerSon({
        egaliseur: reglages.egaliseurActif ? [...reglages.gains] : null,
        fondu: reglages.fondu,
        normaliser: reglages.normaliser,
      })
      .catch((e) => console.error(e));
  });
});

/** Nom de la présélection correspondant aux gains actuels, sinon `null`. */
export function preselectionActuelle(): string | null {
  const trouvee = Object.entries(PRESELECTIONS).find(([, g]) => g.every((x, i) => x === reglages.gains[i]));
  return trouvee?.[0] ?? null;
}

export function accentChoisi(couleurPochette: string | null | undefined): string {
  if (reglages.accent === "pochette") return accentDepuis(couleurPochette);
  return /^#[0-9a-f]{6}$/i.test(reglages.accent) ? reglages.accent : ACCENT_DEFAUT;
}
