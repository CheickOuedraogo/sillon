// Fines enveloppes typées autour des commandes Rust (voir src-tauri/src/commandes.rs).
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Bilan, Candidat, Ecoute, EtatLecteur, Modifications, Paroles, Piste, Playlist, Progression, ReglagesSon,
} from "./types";

export const api = {
  listerPistes: () => invoke<Piste[]>("lister_pistes"),
  listerDossiers: () => invoke<string[]>("lister_dossiers"),
  ajouterDossier: (chemin: string) => invoke<void>("ajouter_dossier", { chemin }),
  retirerDossier: (chemin: string) => invoke<void>("retirer_dossier", { chemin }),
  scanner: () => invoke<boolean>("scanner_bibliotheque"),
  noter: (ids: number[], note: number) => invoke<void>("noter", { ids, note }),
  basculerFavori: (id: number) => invoke<boolean>("basculer_favori", { id }),

  compterLecture: (id: number) => invoke<void>("compter_lecture", { id }),
  listerEcoutes: (depuis: number) => invoke<Ecoute[]>("lister_ecoutes", { depuis }),
  modifierEtiquettes: (id: number, modifications: Modifications) =>
    invoke<Piste>("modifier_etiquettes", { id, modifications }),
  afficherDansDossier: (id: number) => invoke<void>("afficher_dans_dossier", { id }),

  listerPlaylists: () => invoke<Playlist[]>("lister_playlists"),
  creerPlaylist: (nom: string) => invoke<Playlist>("creer_playlist", { nom }),
  renommerPlaylist: (id: number, nom: string) => invoke<void>("renommer_playlist", { id, nom }),
  supprimerPlaylist: (id: number) => invoke<void>("supprimer_playlist", { id }),
  definirPistesPlaylist: (id: number, pistes: number[]) =>
    invoke<void>("definir_pistes_playlist", { id, pistes }),
  exporterPlaylist: (pistes: number[], destination: string) =>
    invoke<void>("exporter_playlist", { pistes, destination }),
  importerPlaylist: (chemin: string) =>
    invoke<{ playlist: Playlist; introuvables: number }>("importer_playlist", { chemin }),

  lire: (id: number, position = 0, demarrer = true) => invoke<void>("lire", { id, position, demarrer }),
  pause: () => invoke<void>("pause"),
  reprendre: () => invoke<void>("reprendre"),
  chercher: (secondes: number) => invoke<void>("chercher", { secondes }),
  reglerVolume: (volume: number) => invoke<void>("regler_volume", { volume }),
  reglerSon: (reglages: ReglagesSon) => invoke<void>("regler_son", { reglages }),
  arreter: () => invoke<void>("arreter"),
  ffmpegDisponible: () => invoke<boolean>("ffmpeg_disponible"),
  etatLecteur: () => invoke<EtatLecteur>("etat_lecteur"),

  parolesLocales: (id: number) => invoke<Paroles | null>("paroles_locales", { id }),
  chercherParoles: (id: number, titre: string, artiste: string) =>
    invoke<Candidat[]>("chercher_paroles", { id, titre, artiste }),
  enregistrerParoles: (id: number, synchronisees: string | null, texte: string | null, source: string) =>
    invoke<void>("enregistrer_paroles", { id, synchronisees, texte, source }),
  supprimerParoles: (id: number) => invoke<void>("supprimer_paroles", { id }),
  decalerParoles: (id: number, decalage: number) => invoke<void>("decaler_paroles", { id, decalage }),
  exporterParoles: (id: number, ecraser: boolean) => invoke<string>("exporter_paroles", { id, ecraser }),
  integrerParoles: (id: number) => invoke<void>("integrer_paroles", { id }),
};

export const evenements = {
  etat: (f: (e: EtatLecteur) => void): Promise<UnlistenFn> =>
    listen<EtatLecteur>("lecteur:etat", (e) => f(e.payload)),
  spectre: (f: (niveaux: number[]) => void) => listen<number[]>("lecteur:spectre", (e) => f(e.payload)),
  fin: (f: (id: number) => void) => listen<number>("lecteur:fin", (e) => f(e.payload)),
  erreurLecture: (f: (m: string) => void) => listen<string>("lecteur:erreur", (e) => f(e.payload)),
  media: (f: (action: string) => void) => listen<string>("media:commande", (e) => f(e.payload)),
  progression: (f: (p: Progression) => void) =>
    listen<Progression>("bibliotheque:progression", (e) => f(e.payload)),
  scanTermine: (f: (b: Bilan) => void) => listen<Bilan>("bibliotheque:terminee", (e) => f(e.payload)),
  scanErreur: (f: (m: string) => void) => listen<string>("bibliotheque:erreur", (e) => f(e.payload)),
};

export function urlPochette(chemin: string | null): string | null {
  return chemin ? convertFileSrc(chemin) : null;
}
