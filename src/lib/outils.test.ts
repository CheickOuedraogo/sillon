import { describe, expect, it } from "vitest";
import { nomLibre, tirerPlaylist, contient, correspond, duree, filtrerParNote, melanger, motsRecherche, normaliser, regrouperAlbums, regrouperArtistes } from "./outils";
import type { Piste } from "./types";

function piste(partiel: Partial<Piste>): Piste {
  return {
    id: 1, chemin: "/a.flac", titre: "Titre", artiste: "Artiste", album: "Album", artisteAlbum: "Artiste",
    annee: null, numero: null, disque: null, genre: null, duree: 100, pochette: null, couleur: null,
    ajouteLe: 0, favori: false, lectures: 0, derniereLecture: null, note: 0, ...partiel,
  };
}

describe("duree", () => {
  it("formate minutes et heures", () => {
    expect(duree(0)).toBe("0:00");
    expect(duree(65.9)).toBe("1:05");
    expect(duree(3725)).toBe("1:02:05");
    expect(duree(NaN)).toBe("0:00");
  });
});

describe("recherche", () => {
  it("ignore accents et casse", () => {
    expect(normaliser("  Éléphant ")).toBe("elephant");
    const p = piste({ titre: "Je te promets", artiste: "Johnny Hallyday" });
    expect(correspond(p, motsRecherche("johnny PROMETS"))).toBe(true);
    expect(correspond(p, motsRecherche("johnny rock"))).toBe(false);
  });
});

describe("regroupement", () => {
  const pistes = [
    piste({ id: 1, album: "B", numero: 2, duree: 10 }),
    piste({ id: 2, album: "B", numero: 1, duree: 20, pochette: "/p.jpg" }),
    piste({ id: 3, album: "A", artiste: "Invité", artisteAlbum: "Artiste" }),
  ];

  it("regroupe par album et trie les pistes", () => {
    const albums = regrouperAlbums(pistes);
    expect(albums.map((a) => a.titre)).toEqual(["A", "B"]);
    expect(albums[1].pistes.map((p) => p.id)).toEqual([2, 1]);
    expect(albums[1].duree).toBe(30);
    expect(albums[1].pochette).toBe("/p.jpg");
  });

  it("rattache les albums à l'artiste de l'album", () => {
    const artistes = regrouperArtistes(pistes, regrouperAlbums(pistes));
    const principal = artistes.find((a) => a.nom === "Artiste")!;
    expect(principal.albums).toHaveLength(2);
    expect(artistes.find((a) => a.nom === "Invité")!.pistes).toHaveLength(1);
  });
});

describe("melanger", () => {
  it("conserve les éléments", () => {
    const source = [1, 2, 3, 4, 5];
    const resultat = melanger(source);
    expect([...resultat].sort()).toEqual(source);
    expect(source).toEqual([1, 2, 3, 4, 5]);
  });
});

describe("playlist aléatoire", () => {
  const pistes = [0, 1, 2, 3, 4, 5].map((note) => ({ id: note, note }) as Parameters<typeof tirerPlaylist>[0][number]);

  it("respecte la taille et la plage de notes, sans doublon", () => {
    const tirage = tirerPlaylist(pistes, 3, 2, 5);
    expect(new Set(tirage.map((p) => p.id)).size).toBe(3);
    expect(tirage.every((p) => p.note >= 2)).toBe(true);
    expect(tirerPlaylist(pistes, 0, 0, 5)).toHaveLength(6);
  });

  it("numérote les noms déjà pris", () => {
    expect(nomLibre("Mix", [])).toBe("Mix");
    expect(nomLibre("Mix", ["Mix", "Mix 2"])).toBe("Mix 3");
  });
});

describe("contient", () => {
  it("ignore les apostrophes et les points", () => {
    for (const requete of ["jokair", "jok'air", "jok’air"]) {
      expect(contient("Jok'Air", motsRecherche(requete))).toBe(true);
    }
    expect(contient("W.L.G", motsRecherche("wlg"))).toBe(true);
  });
});

describe("filtrerParNote", () => {
  it("garde les notes de la plage, bornes comprises", () => {
    const pistes = [0, 1, 3, 5].map((note, id) => piste({ id, note }));
    expect(filtrerParNote(pistes, 3, 5).map((p) => p.note)).toEqual([3, 5]);
    expect(filtrerParNote(pistes, 0, 0).map((p) => p.note)).toEqual([0]);
    expect(filtrerParNote(pistes, 4, 4)).toEqual([]);
  });
});
