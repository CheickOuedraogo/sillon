export interface Piste {
  id: number;
  chemin: string;
  titre: string;
  artiste: string;
  album: string;
  artisteAlbum: string;
  annee: number | null;
  numero: number | null;
  disque: number | null;
  genre: string | null;
  duree: number;
  pochette: string | null;
  couleur: string | null;
  ajouteLe: number;
  favori: boolean;
  lectures: number;
  derniereLecture: number | null;
  note: number;
}

export interface Album {
  cle: string;
  titre: string;
  artiste: string;
  annee: number | null;
  pochette: string | null;
  couleur: string | null;
  pistes: Piste[];
  duree: number;
  ajouteLe: number;
}

export interface Artiste {
  nom: string;
  pistes: Piste[];
  albums: Album[];
  pochette: string | null;
  couleur: string | null;
}

export interface Playlist {
  id: number;
  nom: string;
  creeLe: number;
  pistes: number[];
}

export interface EtatLecteur {
  pisteId: number | null;
  position: number;
  duree: number;
  enLecture: boolean;
}

export interface Progression {
  traites: number;
  total: number;
  termine: boolean;
}

export interface Bilan {
  ajoutees: number;
  misesAJour: number;
  supprimees: number;
  erreurs: number;
  indisponibles: number;
}

export interface Ecoute {
  pisteId: number;
  date: number;
}

/** Champs absents : inchangés. Texte vide ou zéro : effacé. */
export interface Modifications {
  titre?: string;
  artiste?: string;
  album?: string;
  artisteAlbum?: string;
  genre?: string;
  annee?: number;
  numero?: number;
  disque?: number;
}

export interface ReglagesSon {
  egaliseur: number[] | null;
  fondu: number;
  normaliser: boolean;
}

export type CleTri = "titre" | "artiste" | "album" | "ajout" | "note" | "duree" | "ecoutes";
export interface Tri {
  cle: CleTri;
  inverse: boolean;
}

export type IdMix = "adores" | "boucle" | "nouveautes" | "oublies" | "decouverte";

export type Repetition = "non" | "tout" | "une";

export type Vue =
  | { type: "accueil" }
  | { type: "recherche" }
  | { type: "titres" }
  | { type: "albums" }
  | { type: "album"; cle: string }
  | { type: "artistes" }
  | { type: "artiste"; nom: string }
  | { type: "playlist"; id: number }
  | { type: "favoris" }
  | { type: "genre"; nom: string }
  | { type: "mix"; id: IdMix }
  | { type: "ecoutes" }
  | { type: "reglages" }
  | { type: "immersif" }
  | { type: "paroles" };

export interface Paroles {
  synchronisees: string | null;
  texte: string | null;
  origine: "enregistrees" | "fichier-lrc" | "integrees";
  source: string | null;
  decalage: number;
}

export interface Candidat {
  source: string;
  titre: string;
  artiste: string;
  album: string | null;
  duree: number | null;
  instrumental: boolean;
  synchronisees: string | null;
  texte: string | null;
  score: number;
  ecart: number | null;
  derniereLigne: number | null;
}
