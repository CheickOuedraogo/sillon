// Fonctions pures : formatage, regroupement de la bibliothèque, recherche, mélange.
import type { Album, Artiste, Piste } from "./types";

export function duree(secondes: number): string {
  if (!Number.isFinite(secondes) || secondes < 0) secondes = 0;
  const s = Math.floor(secondes);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const r = String(s % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${r}` : `${m}:${r}`;
}

export function dureeLongue(secondes: number): string {
  const min = Math.round(secondes / 60);
  if (min < 60) return `${min} min`;
  const h = Math.floor(min / 60);
  const m = min % 60;
  return m ? `${h} h ${m} min` : `${h} h`;
}

export function pluriel(n: number, mot: string, motPluriel = `${mot}s`): string {
  return `${n.toLocaleString("fr-FR")} ${n > 1 ? motPluriel : mot}`;
}

const formatDate = new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "short", year: "numeric" });

export function dateCourte(horodatage: number): string {
  return formatDate.format(new Date(horodatage * 1000));
}

/** Minuscules sans accents, pour comparer et chercher. */
export function normaliser(texte: string): string {
  return texte.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase().trim();
}

export function cleAlbum(p: Pick<Piste, "artisteAlbum" | "album">): string {
  return `${normaliser(p.artisteAlbum)}\u0000${normaliser(p.album)}`;
}

const comparateur = new Intl.Collator("fr", { sensitivity: "base", numeric: true });
export const comparer = (a: string, b: string) => comparateur.compare(a, b);

export function ordreAlbum(a: Piste, b: Piste): number {
  return (a.disque ?? 1) - (b.disque ?? 1) || (a.numero ?? 0) - (b.numero ?? 0) || comparer(a.titre, b.titre);
}

export function regrouperAlbums(pistes: Piste[]): Album[] {
  const albums = new Map<string, Album>();
  for (const p of pistes) {
    const cle = cleAlbum(p);
    let a = albums.get(cle);
    if (!a) {
      a = {
        cle,
        titre: p.album,
        artiste: p.artisteAlbum,
        annee: p.annee,
        pochette: p.pochette,
        couleur: p.couleur,
        pistes: [],
        duree: 0,
        ajouteLe: p.ajouteLe,
      };
      albums.set(cle, a);
    }
    a.pistes.push(p);
    a.duree += p.duree;
    a.annee ??= p.annee;
    a.pochette ??= p.pochette;
    a.couleur ??= p.couleur;
    a.ajouteLe = Math.max(a.ajouteLe, p.ajouteLe);
  }
  for (const a of albums.values()) a.pistes.sort(ordreAlbum);
  return [...albums.values()].sort((x, y) => comparer(x.titre, y.titre));
}

export function regrouperArtistes(pistes: Piste[], albums: Album[]): Artiste[] {
  const artistes = new Map<string, Artiste>();
  const obtenir = (nom: string) => {
    const cle = normaliser(nom);
    let a = artistes.get(cle);
    if (!a) {
      a = { nom, pistes: [], albums: [], pochette: null, couleur: null };
      artistes.set(cle, a);
    }
    return a;
  };
  for (const p of pistes) obtenir(p.artiste).pistes.push(p);
  for (const album of albums) {
    const a = obtenir(album.artiste);
    a.albums.push(album);
    a.pochette ??= album.pochette;
    a.couleur ??= album.couleur;
  }
  for (const a of artistes.values()) {
    a.albums.sort((x, y) => (y.annee ?? 0) - (x.annee ?? 0));
    if (!a.pochette) {
      const avecPochette = a.pistes.find((p) => p.pochette);
      a.pochette = avecPochette?.pochette ?? null;
      a.couleur = avecPochette?.couleur ?? null;
    }
  }
  return [...artistes.values()].sort((x, y) => comparer(x.nom, y.nom));
}

/** Chaque mot de la requête doit apparaître dans le titre, l'artiste ou l'album. */
export function correspond(p: Piste, mots: string[]): boolean {
  const texte = normaliser(`${p.titre} ${p.artiste} ${p.album} ${p.artisteAlbum} ${p.genre ?? ""}`);
  return mots.every((m) => texte.includes(m));
}

export function motsRecherche(requete: string): string[] {
  return normaliser(requete).split(/\s+/).filter(Boolean);
}

/** Mélange de Fisher-Yates, sans modifier le tableau d'origine. */
export function melanger<T>(tableau: readonly T[], aleatoire = Math.random): T[] {
  const copie = [...tableau];
  for (let i = copie.length - 1; i > 0; i--) {
    const j = Math.floor(aleatoire() * (i + 1));
    [copie[i], copie[j]] = [copie[j], copie[i]];
  }
  return copie;
}

export function salutation(heure = new Date().getHours()): string {
  if (heure < 5) return "Bonne nuit";
  if (heure < 12) return "Bonjour";
  if (heure < 18) return "Bon après-midi";
  return "Bonsoir";
}
