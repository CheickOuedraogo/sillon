// Fonctions pures : formatage, regroupement de la bibliothèque, recherche, mélange.
import type { Album, Artiste, Ecoute, IdMix, Piste, Tri } from "./types";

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

/** Chaque mot doit apparaître dans le texte, avec ou sans apostrophes et points. */
export function contient(texte: string, mots: string[]): boolean {
  const simple = normaliser(texte).replace(/’/g, "'");
  const colle = simple.replace(/['.]/g, "");
  return mots.every((m) => simple.includes(m) || colle.includes(m));
}

/** Chaque mot de la requête doit apparaître dans le titre, l'artiste ou l'album. */
export function correspond(p: Piste, mots: string[]): boolean {
  return contient(`${p.titre} ${p.artiste} ${p.album} ${p.artisteAlbum} ${p.genre ?? ""}`, mots);
}

export function motsRecherche(requete: string): string[] {
  return normaliser(requete).replace(/’/g, "'").split(/\s+/).filter(Boolean);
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

/**
 * Range des lignes dans l'ordre d'une file de lecture. Un titre présent deux
 * fois prend deux places ; ceux absents de la file restent à la fin, dans
 * leur ordre.
 */
export function selonLaFile<T extends { p: Piste }>(lignes: T[], file: readonly number[]): T[] {
  const places = new Map<number, number[]>();
  file.forEach((id, i) => {
    const liste = places.get(id);
    if (liste) liste.push(i);
    else places.set(id, [i]);
  });
  return lignes
    .map((l, k) => ({ l, k, rang: places.get(l.p.id)?.shift() ?? Number.MAX_SAFE_INTEGER }))
    .sort((a, b) => a.rang - b.rang || a.k - b.k)
    .map((x) => x.l);
}

/** Les genres d'un titre : « Rock; Pop/Folk » en contient trois. */
export function genresDe(p: Pick<Piste, "genre">): string[] {
  return (p.genre ?? "").split(/[;,/]/).map((s) => s.trim()).filter(Boolean);
}

const comparaisons: Record<Tri["cle"], (a: Piste, b: Piste) => number> = {
  titre: (a, b) => comparer(a.titre, b.titre),
  artiste: (a, b) => comparer(a.artiste, b.artiste) || comparer(a.album, b.album) || ordreAlbum(a, b),
  album: (a, b) => comparer(a.album, b.album) || ordreAlbum(a, b),
  ajout: (a, b) => a.ajouteLe - b.ajouteLe,
  note: (a, b) => a.note - b.note,
  duree: (a, b) => a.duree - b.duree,
  ecoutes: (a, b) => a.lectures - b.lectures,
};

/** Textes de A à Z d'abord, valeurs (note, date, durée…) de la plus grande à la plus petite. */
export function triParDefaut(cle: Tri["cle"]): Tri {
  return { cle, inverse: !["titre", "artiste", "album"].includes(cle) };
}

/** Clic sur une colonne : tri par défaut, puis inversé, puis ordre d'origine. */
export function triSuivant(actuel: Tri | null, cle: Tri["cle"]): Tri | null {
  const defaut = triParDefaut(cle);
  if (actuel?.cle !== cle) return defaut;
  return actuel.inverse === defaut.inverse ? { cle, inverse: !defaut.inverse } : null;
}

/** Filtre puis trie, en gardant la position d'origine de chaque titre. */
export function organiser(pistes: Piste[], filtre: string, tri: Tri | null): { p: Piste; origine: number }[] {
  let lignes = pistes.map((p, origine) => ({ p, origine }));
  const mots = motsRecherche(filtre);
  if (mots.length) lignes = lignes.filter(({ p }) => correspond(p, mots));
  if (tri) {
    const comparaison = comparaisons[tri.cle];
    const sens = tri.inverse ? -1 : 1;
    lignes.sort((a, b) => sens * comparaison(a.p, b.p) || a.origine - b.origine);
  }
  return lignes;
}

const JOUR = 86_400;

/** Listes composées automatiquement d'après les habitudes d'écoute. */
export function composerMix(id: IdMix, pistes: Piste[], maintenant = Date.now() / 1000): Piste[] {
  const filtrees = {
    adores: () =>
      pistes
        .filter((p) => p.favori || p.note >= 4)
        .sort((a, b) => b.note - a.note || Number(b.favori) - Number(a.favori) || b.lectures - a.lectures),
    boucle: () => pistes.filter((p) => p.lectures > 1).sort((a, b) => b.lectures - a.lectures),
    nouveautes: () =>
      pistes.filter((p) => maintenant - p.ajouteLe < 60 * JOUR).sort((a, b) => b.ajouteLe - a.ajouteLe),
    oublies: () =>
      pistes
        .filter(
          (p) =>
            (p.lectures > 1 || p.favori || p.note >= 4) &&
            p.derniereLecture != null &&
            maintenant - p.derniereLecture > 30 * JOUR,
        )
        .sort((a, b) => a.derniereLecture! - b.derniereLecture!),
    decouverte: () => pistes.filter((p) => p.lectures === 0).sort((a, b) => b.ajouteLe - a.ajouteLe),
  }[id]();
  return filtrees.slice(0, 100);
}

/**
 * Titres proches de `graine` : même artiste, même genre, même époque, avec un
 * léger avantage à ceux que l'on aime et une part de hasard.
 */
export function radio(graine: Piste, pistes: Piste[], taille = 30, exclus = new Set<number>(), aleatoire = Math.random): Piste[] {
  const genres = new Set(genresDe(graine).map(normaliser));
  const artiste = normaliser(graine.artiste);
  const artisteAlbum = normaliser(graine.artisteAlbum);
  const candidats = pistes
    .filter((p) => p.id !== graine.id && !exclus.has(p.id))
    .map((p) => {
      let score = aleatoire() * 3;
      if (normaliser(p.artiste) === artiste || normaliser(p.artisteAlbum) === artisteAlbum) score += 2.5;
      if (genresDe(p).some((g) => genres.has(normaliser(g)))) score += 3;
      if (graine.annee && p.annee && Math.abs(graine.annee - p.annee) <= 5) score += 1;
      if (p.favori) score += 0.7;
      // Une note basse écarte le titre, une note haute le favorise.
      if (p.note) score += (p.note - 3) * 0.6;
      return { p, score };
    })
    .sort((a, b) => b.score - a.score);

  // Pas plus de deux titres d'affilée du même artiste, tant qu'il y a le choix.
  const choisies: Piste[] = [];
  while (choisies.length < taille && candidats.length) {
    const [x, y] = choisies.slice(-2).map((p) => normaliser(p.artiste));
    const varie = y != null && x === y ? candidats.findIndex((c) => normaliser(c.p.artiste) !== x) : 0;
    choisies.push(candidats.splice(Math.max(0, varie), 1)[0].p);
  }
  return choisies;
}

export interface Classement<T> {
  element: T;
  ecoutes: number;
  duree: number;
}

/** Regroupe les écoutes selon une clé, de la plus à la moins écoutée. */
export function classer<T>(
  ecoutes: Ecoute[],
  parId: Map<number, Piste>,
  cle: (p: Piste) => string,
  element: (p: Piste) => T,
): Classement<T>[] {
  const groupes = new Map<string, Classement<T>>();
  for (const e of ecoutes) {
    const p = parId.get(e.pisteId);
    if (!p) continue;
    const k = cle(p);
    let g = groupes.get(k);
    if (!g) groupes.set(k, (g = { element: element(p), ecoutes: 0, duree: 0 }));
    g.ecoutes++;
    g.duree += p.duree;
  }
  return [...groupes.values()].sort((a, b) => b.ecoutes - a.ecoutes || b.duree - a.duree);
}

/** Écoutes par jour sur `jours` jours, ou par mois au-delà de deux mois. */
export function activite(ecoutes: Ecoute[], jours: number, maintenant = new Date()): { date: Date; ecoutes: number }[] {
  const parMois = jours > 62;
  const casiers: { date: Date; ecoutes: number }[] = [];
  const nombre = parMois ? Math.min(12, Math.ceil(jours / 30)) : jours;
  for (let i = nombre - 1; i >= 0; i--) {
    const date = parMois
      ? new Date(maintenant.getFullYear(), maintenant.getMonth() - i, 1)
      : new Date(maintenant.getFullYear(), maintenant.getMonth(), maintenant.getDate() - i);
    casiers.push({ date, ecoutes: 0 });
  }
  for (const e of ecoutes) {
    const t = e.date * 1000;
    for (let i = casiers.length - 1; i >= 0; i--) {
      if (t >= casiers[i].date.getTime()) {
        casiers[i].ecoutes++;
        break;
      }
    }
  }
  return casiers;
}

/** « Aujourd'hui », « Hier », sinon la date. */
export function jourRelatif(horodatage: number, maintenant = new Date()): string {
  const minuit = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  const ecart = Math.round((minuit(maintenant) - minuit(new Date(horodatage * 1000))) / (JOUR * 1000));
  if (ecart <= 0) return "Aujourd'hui";
  if (ecart === 1) return "Hier";
  return dateCourte(horodatage);
}

/** Temps d'écoute à partir duquel un titre compte comme écouté : la moitié, 30 s au plus. */
export function seuilEcoute(dureePiste: number): number {
  return dureePiste > 0 ? Math.min(30, dureePiste / 2) : 30;
}

/** « Base », puis « Base 2 », « Base 3 »… selon les noms déjà pris. */
export function nomLibre(base: string, pris: string[]): string {
  let nom = base;
  for (let n = 2; pris.includes(nom); n++) nom = `${base} ${n}`;
  return nom;
}

export function salutation(heure = new Date().getHours()): string {
  if (heure < 5) return "Bonne nuit";
  if (heure < 12) return "Bonjour";
  if (heure < 18) return "Bon après-midi";
  return "Bonsoir";
}
