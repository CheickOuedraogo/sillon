import { describe, expect, it } from "vitest";
import { espacer, limiter, melangerPistes, ordrePondere, poids, selectionner, tirerPlaylist, type Criteres } from "./melange";
import type { Piste } from "./types";

function piste(partiel: Partial<Piste>): Piste {
  return {
    id: 1, chemin: "/a.flac", titre: "Titre", artiste: "Artiste", album: "Album", artisteAlbum: "Artiste",
    annee: null, numero: null, disque: null, genre: null, duree: 180, pochette: null, couleur: null,
    ajouteLe: 0, favori: false, lectures: 0, derniereLecture: null, note: 0, ...partiel,
  };
}

/** Générateur déterministe, pour des tests reproductibles. */
function graine(n: number) {
  return () => ((n = (n * 1103515245 + 12345) % 2 ** 31) / 2 ** 31);
}

const tous: Criteres = { min: 0, max: 5, quoi: "tous", genre: "", ecarterRecents: false };
const sans = { ponderer: false, espacer: false, parAlbums: false };

describe("poids", () => {
  it("favorise les bonnes notes et les likés, freine les écoutes récentes", () => {
    expect(poids(piste({ note: 5 }))).toBeGreaterThan(poids(piste({ note: 3 })));
    expect(poids(piste({ note: 1 }))).toBeLessThan(poids(piste({ note: 0 })));
    expect(poids(piste({ favori: true }))).toBeGreaterThan(poids(piste({})));
    expect(poids(piste({ derniereLecture: 1000 }), 2000)).toBeLessThan(poids(piste({}), 2000));
  });
});

describe("ordrePondere", () => {
  it("met plus souvent devant les éléments lourds", () => {
    const hasard = graine(7);
    let devant = 0;
    for (let i = 0; i < 2000; i++) if (ordrePondere(["leger", "lourd"], (e) => (e === "lourd" ? 3 : 1), hasard)[0] === "lourd") devant++;
    // Probabilité théorique : 3 / 4.
    expect(devant / 2000).toBeGreaterThan(0.7);
    expect(devant / 2000).toBeLessThan(0.8);
  });
});

describe("espacer", () => {
  it("sépare les semblables quand c'est possible", () => {
    expect(espacer(["a", "a", "a", "b", "b", "c"], (x, y) => x === y)).toEqual(["a", "b", "a", "b", "a", "c"]);
  });
  it("tient compte de l'élément qui précède", () => {
    expect(espacer(["a", "b"], (x, y) => x === y, "a")).toEqual(["b", "a"]);
  });
});

describe("melangerPistes", () => {
  const bib = [1, 2, 3, 4, 5, 6].map((id) => piste({ id, artiste: id % 2 ? "A" : "B", album: id % 2 ? "X" : "Y" }));

  it("garde tous les titres, le premier en tête", () => {
    const ordre = melangerPistes(bib.slice(1), sans, bib[0], graine(3));
    expect(ordre[0].id).toBe(1);
    expect(ordre.map((p) => p.id).sort()).toEqual([1, 2, 3, 4, 5, 6]);
  });

  it("alterne les artistes", () => {
    const ordre = melangerPistes(bib, { ...sans, espacer: true }, null, graine(5));
    for (let i = 1; i < ordre.length; i++) expect(ordre[i].artiste).not.toBe(ordre[i - 1].artiste);
  });

  it("joue chaque album dans l'ordre, en commençant par la suite du premier", () => {
    const album = (nom: string, n: number) =>
      Array.from({ length: n }, (_, i) => piste({ id: nom.charCodeAt(0) * 10 + i, album: nom, numero: i + 1 }));
    const x = album("X", 4);
    const y = album("Y", 3);
    const ordre = melangerPistes([...x.filter((p) => p !== x[1]), ...y], { ...sans, parAlbums: true }, x[1], graine(9));
    expect(ordre.slice(0, 3).map((p) => p.numero)).toEqual([2, 3, 4]);
    const reste = ordre.slice(3);
    const ys = reste.filter((p) => p.album === "Y").map((p) => p.numero);
    expect(ys).toEqual([1, 2, 3]);
    expect(reste).toHaveLength(4);
  });
});

describe("selectionner", () => {
  const bib = [
    piste({ id: 1, note: 5, favori: true, lectures: 3, genre: "Rock; Pop" }),
    piste({ id: 2, note: 2, lectures: 0, genre: "Jazz" }),
    piste({ id: 3, note: 0, lectures: 1, derniereLecture: 9_000 }),
  ];
  const ids = (c: Partial<Criteres>) => selectionner(bib, { ...tous, ...c }, 10_000).map((p) => p.id);

  it("applique notes, catégorie, genre et écoutes récentes", () => {
    expect(ids({ min: 3 })).toEqual([1]);
    expect(ids({ quoi: "likes" })).toEqual([1]);
    expect(ids({ quoi: "jamais" })).toEqual([2]);
    expect(ids({ quoi: "ecoutes" })).toEqual([1, 3]);
    expect(ids({ genre: "pop" })).toEqual([1]);
    expect(ids({ ecarterRecents: true })).toEqual([1, 2]);
  });
});

describe("limiter et tirerPlaylist", () => {
  const bib = [1, 2, 3, 4, 5, 6].map((note) => piste({ id: note, note: note % 6, duree: 600 }));

  it("coupe au nombre de titres ou à la durée", () => {
    expect(limiter(bib, { titres: 2, minutes: 0 })).toHaveLength(2);
    expect(limiter(bib, { titres: 0, minutes: 30 })).toHaveLength(3);
    expect(limiter(bib, { titres: 0, minutes: 0 })).toHaveLength(6);
  });

  it("tire sans doublon dans la plage de notes", () => {
    const tirage = tirerPlaylist(bib, { ...tous, min: 2 }, { titres: 3, minutes: 0 }, { ...sans, ponderer: true }, graine(1));
    expect(new Set(tirage.map((p) => p.id)).size).toBe(3);
    expect(tirage.every((p) => p.note >= 2)).toBe(true);
  });
});
