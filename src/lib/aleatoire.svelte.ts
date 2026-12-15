// Ouverture et réglages de la lecture aléatoire par étoiles et du générateur de playlist.
import type { Criteres, QuelsTitres } from "./melange";
import type { Piste } from "./types";

const CLE = "sillon:notes";

interface Retenu {
  min: number;
  max: number;
  quoi: QuelsTitres;
  ecarterRecents: boolean;
}

const DEFAUT: Retenu = { min: 3, max: 5, quoi: "tous", ecarterRecents: false };

function retenu(): Retenu {
  try {
    return { ...DEFAUT, ...JSON.parse(localStorage.getItem(CLE) ?? "{}") };
  } catch {
    return { ...DEFAUT };
  }
}

class ChoixAleatoire {
  ouvert = $state(false);
  pistes = $state<Piste[]>([]);
  source = $state("");
  min = $state(retenu().min);
  max = $state(retenu().max);
  quoi = $state<QuelsTitres>(retenu().quoi);
  genre = $state("");
  ecarterRecents = $state(retenu().ecarterRecents);
  /** Vrai : on génère une playlist au lieu de lancer une simple lecture. */
  playlist = $state(false);
  /** Nombre de titres de la playlist générée (0 = tous). */
  taille = $state(20);
  /** Durée visée en minutes ; remplace le nombre de titres quand elle est choisie. */
  minutes = $state(0);

  criteres = $derived<Criteres>({
    min: this.min,
    max: this.max,
    quoi: this.quoi,
    genre: this.genre,
    ecarterRecents: this.ecarterRecents,
  });

  /** Des filtres sortent de l'ordinaire : on ouvre « Plus d'options » d'emblée. */
  filtresAvances = $derived(this.quoi !== "tous" || this.genre !== "" || this.ecarterRecents);

  #preparer(pistes: Piste[], source: string, playlist: boolean) {
    const r = retenu();
    this.quoi = r.quoi;
    this.ecarterRecents = r.ecarterRecents;
    this.genre = "";
    this.playlist = playlist;
    this.pistes = pistes;
    this.source = source;
    this.ouvert = true;
  }

  ouvrir(pistes: Piste[], source: string) {
    ({ min: this.min, max: this.max } = retenu());
    this.#preparer(pistes, source, false);
  }

  /** Toutes les notes par défaut : une bibliothèque neuve n'en a aucune. */
  generer(pistes: Piste[]) {
    this.min = 0;
    this.max = 5;
    this.#preparer(pistes, "Tirée au hasard dans toute ta bibliothèque", true);
  }

  retenir() {
    const r: Retenu = { min: this.min, max: this.max, quoi: this.quoi, ecarterRecents: this.ecarterRecents };
    // Le générateur part de toutes les notes : on ne retient pas ses bornes.
    if (this.playlist) Object.assign(r, { min: retenu().min, max: retenu().max });
    localStorage.setItem(CLE, JSON.stringify(r));
  }
}

export const choixAleatoire = new ChoixAleatoire();
