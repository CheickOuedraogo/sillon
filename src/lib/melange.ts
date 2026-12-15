// Mélange « intelligent » : pondéré par les goûts, sans répétitions d'artiste,
// ou album par album. Fonctions pures, le hasard et l'heure sont injectables.
import { cleAlbum, normaliser, ordreAlbum } from "./outils";
import type { Piste } from "./types";

export interface OptionsMelange {
  /** Les titres bien notés ou likés sortent plus tôt, les mal notés plus tard. */
  ponderer: boolean;
  /** Évite deux titres de suite du même artiste ou du même album. */
  espacer: boolean;
  /** Mélange les albums, mais joue chaque album dans l'ordre. */
  parAlbums: boolean;
}

export const OPTIONS_PAR_DEFAUT: OptionsMelange = { ponderer: true, espacer: true, parAlbums: false };

export type QuelsTitres = "tous" | "likes" | "jamais" | "ecoutes";

export interface Criteres {
  min: number;
  max: number;
  quoi: QuelsTitres;
  /** Genre exigé, ou chaîne vide. */
  genre: string;
  /** Écarte les titres écoutés ces dernières 24 heures. */
  ecarterRecents: boolean;
}

export interface Limite {
  /** Nombre de titres, 0 = sans limite. */
  titres: number;
  /** Durée totale en minutes, 0 = sans limite. */
  minutes: number;
}

const JOUR = 86_400;
/** Poids selon la note ; 0 (sans note) vaut une note moyenne. */
const POIDS_NOTE = [1, 0.3, 0.55, 1, 1.7, 2.6];

export function poids(p: Piste, maintenant = Date.now() / 1000): number {
  let w = POIDS_NOTE[p.note] ?? 1;
  if (p.favori) w *= 1.4;
  // Un titre entendu il y a quelques heures peut attendre un peu.
  if (p.derniereLecture != null && maintenant - p.derniereLecture < JOUR / 4) w *= 0.5;
  return w;
}

/**
 * Ordre pondéré (Efraimidis-Spirakis) : chaque élément tire une clé, les
 * plus lourds ont plus de chances de passer devant. Poids égaux : simple mélange.
 */
export function ordrePondere<T>(elements: readonly T[], w: (e: T) => number, hasard = Math.random): T[] {
  return elements
    .map((e) => ({ e, cle: -Math.log(1 - hasard()) / Math.max(w(e), 1e-6) }))
    .sort((a, b) => a.cle - b.cle)
    .map((x) => x.e);
}

/**
 * Remonte, dans une petite fenêtre, le premier élément qui ne ressemble pas
 * au précédent. L'ordre global est presque conservé.
 */
export function espacer<T>(elements: readonly T[], semblables: (a: T, b: T) => boolean, avant?: T, fenetre = 40): T[] {
  const reste = [...elements];
  const resultat: T[] = [];
  let precedent = avant;
  while (reste.length) {
    let k = 0;
    if (precedent !== undefined) {
      const trouve = reste.slice(0, fenetre).findIndex((e) => !semblables(e, precedent!));
      if (trouve > 0) k = trouve;
    }
    precedent = reste.splice(k, 1)[0];
    resultat.push(precedent);
  }
  return resultat;
}

const memeArtiste = (a: Piste, b: Piste) =>
  normaliser(a.artiste) === normaliser(b.artiste) || cleAlbum(a) === cleAlbum(b);

/**
 * Mélange des pistes. `premier`, s'il est donné, ouvre la liste et ne doit pas
 * figurer dans `pistes` ; en mode album, la suite de son album le suit.
 */
export function melangerPistes(
  pistes: readonly Piste[],
  options: OptionsMelange,
  premier: Piste | null = null,
  hasard = Math.random,
  maintenant = Date.now() / 1000,
): Piste[] {
  const w = (p: Piste) => (options.ponderer ? poids(p, maintenant) : 1);

  if (options.parAlbums) {
    const groupes = new Map<string, Piste[]>();
    for (const p of pistes) {
      const cle = cleAlbum(p);
      groupes.set(cle, [...(groupes.get(cle) ?? []), p]);
    }
    let tete: Piste[] = [];
    if (premier) {
      // La fin de l'album du premier titre vient juste après lui.
      const sien = (groupes.get(cleAlbum(premier)) ?? []).sort(ordreAlbum);
      tete = sien.filter((p) => ordreAlbum(p, premier) > 0);
      const debut = sien.filter((p) => ordreAlbum(p, premier) <= 0);
      if (debut.length) groupes.set(cleAlbum(premier), debut);
      else groupes.delete(cleAlbum(premier));
    }
    const albums = [...groupes.values()].map((g) => g.sort(ordreAlbum));
    const moyenne = (g: Piste[]) => g.reduce((s, p) => s + w(p), 0) / g.length;
    let ordre = ordrePondere(albums, moyenne, hasard);
    if (options.espacer) {
      const derniere = tete.at(-1) ?? premier ?? undefined;
      ordre = espacer(ordre, (a, b) => memeArtiste(a[0], b[0]), derniere ? [derniere] : undefined);
    }
    return [...(premier ? [premier] : []), ...tete, ...ordre.flat()];
  }

  let ordre = ordrePondere(pistes, w, hasard);
  if (options.espacer) ordre = espacer(ordre, memeArtiste, premier ?? undefined);
  return premier ? [premier, ...ordre] : ordre;
}

/** Les titres qui répondent aux critères du tirage. */
export function selectionner(pistes: readonly Piste[], c: Criteres, maintenant = Date.now() / 1000): Piste[] {
  const genre = normaliser(c.genre);
  return pistes.filter(
    (p) =>
      p.note >= c.min &&
      p.note <= c.max &&
      (c.quoi !== "likes" || p.favori) &&
      (c.quoi !== "jamais" || p.lectures === 0) &&
      (c.quoi !== "ecoutes" || p.lectures > 0) &&
      (!genre || (p.genre ?? "").split(/[;,/]/).some((g) => normaliser(g) === genre)) &&
      !(c.ecarterRecents && p.derniereLecture != null && maintenant - p.derniereLecture < JOUR),
  );
}

/** Coupe une liste au nombre de titres ou à la durée voulus. */
export function limiter(pistes: readonly Piste[], limite: Limite): Piste[] {
  let resultat = limite.titres > 0 ? pistes.slice(0, limite.titres) : [...pistes];
  if (limite.minutes > 0) {
    const budget = limite.minutes * 60;
    let total = 0;
    resultat = resultat.filter((p) => {
      // Un titre trop long est sauté plutôt que de clore la liste.
      if (total + p.duree > budget && total > 0) return false;
      total += p.duree;
      return true;
    });
  }
  return resultat;
}

/** Tire une playlist : sélection, mélange, puis longueur voulue. */
export function tirerPlaylist(
  pistes: readonly Piste[],
  criteres: Criteres,
  limite: Limite,
  options: OptionsMelange,
  hasard = Math.random,
): Piste[] {
  return limiter(melangerPistes(selectionner(pistes, criteres), options, null, hasard), limite);
}
