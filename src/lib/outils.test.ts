import { describe, expect, it } from "vitest";
import {
  activite, classer, composerMix, contient, correspond, duree, genresDe, jourRelatif, melanger, motsRecherche,
  nomLibre, normaliser, organiser, radio, regrouperAlbums, regrouperArtistes, seuilEcoute, selonLaFile, triSuivant,
} from "./outils";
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

describe("nomLibre", () => {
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

describe("organiser", () => {
  const pistes = [piste({ id: 1, titre: "Zéphyr", note: 2 }), piste({ id: 2, titre: "Écume", note: 5 }), piste({ id: 3, titre: "Brume", note: 2 })];
  const ids = (l: { p: Piste }[]) => l.map((x) => x.p.id);

  it("filtre et trie en gardant la position d'origine", () => {
    expect(ids(organiser(pistes, "", null))).toEqual([1, 2, 3]);
    expect(ids(organiser(pistes, "", { cle: "titre", inverse: false }))).toEqual([3, 2, 1]);
    expect(organiser(pistes, "ecume", null)).toEqual([{ p: pistes[1], origine: 1 }]);
  });

  it("garde l'ordre d'origine à égalité, même inversé", () => {
    expect(ids(organiser(pistes, "", { cle: "note", inverse: true }))).toEqual([2, 1, 3]);
    expect(ids(organiser(pistes, "", { cle: "note", inverse: false }))).toEqual([1, 3, 2]);
  });

  it("revient à l'ordre d'origine au troisième clic", () => {
    const premier = triSuivant(null, "note");
    expect(premier).toEqual({ cle: "note", inverse: true });
    const second = triSuivant(premier, "note");
    expect(second).toEqual({ cle: "note", inverse: false });
    expect(triSuivant(second, "note")).toBeNull();
    expect(triSuivant(second, "titre")).toEqual({ cle: "titre", inverse: false });
  });
});

describe("mix et radio", () => {
  const jour = 86_400;
  const maintenant = 1000 * jour;

  it("compose les mix d'après les habitudes", () => {
    const pistes = [
      piste({ id: 1, favori: true, lectures: 3, derniereLecture: maintenant - 40 * jour }),
      piste({ id: 2, lectures: 8, derniereLecture: maintenant - jour }),
      piste({ id: 3, ajouteLe: maintenant - 2 * jour }),
    ];
    const mix = (id: Parameters<typeof composerMix>[0]) => composerMix(id, pistes, maintenant).map((p) => p.id);
    expect(mix("adores")).toEqual([1]);
    expect(mix("boucle")).toEqual([2, 1]);
    expect(mix("nouveautes")).toEqual([3]);
    expect(mix("oublies")).toEqual([1]);
    expect(mix("decouverte")).toEqual([3]);
  });

  it("sépare les genres", () => {
    expect(genresDe({ genre: "Rock; Pop/Folk," })).toEqual(["Rock", "Pop", "Folk"]);
    expect(genresDe({ genre: null })).toEqual([]);
  });

  it("préfère les titres proches, sans doublon ni titre exclu", () => {
    const pistes = [
      piste({ id: 1, artiste: "A", artisteAlbum: "A", genre: "Rock" }),
      piste({ id: 2, artiste: "B", artisteAlbum: "B", genre: "Jazz" }),
      piste({ id: 3, artiste: "C", artisteAlbum: "C", genre: "Pop; rock" }),
      piste({ id: 4, artiste: "A", artisteAlbum: "A", genre: "Rock" }),
    ];
    expect(radio(pistes[0], pistes, 2, new Set(), () => 0).map((p) => p.id)).toEqual([4, 3]);
    expect(radio(pistes[0], pistes, 9, new Set([4]), () => 0).map((p) => p.id)).toEqual([3, 2]);
  });

  it("évite trois titres d'affilée du même artiste", () => {
    const pistes = [1, 2, 3, 4].map((id) => piste({ id, artiste: "A", artisteAlbum: "A" }));
    pistes.push(piste({ id: 5, artiste: "B", artisteAlbum: "B" }));
    const suite = radio(pistes[0], pistes, 4, new Set(), () => 0).map((p) => p.artiste);
    expect(suite).toEqual(["A", "A", "B", "A"]);
  });
});

describe("écoutes", () => {
  it("compte un titre à partir de la moitié, 30 s au plus", () => {
    expect([seuilEcoute(200), seuilEcoute(20), seuilEcoute(0)]).toEqual([30, 10, 30]);
  });

  it("classe par nombre d'écoutes et ignore les titres disparus", () => {
    const parId = new Map([1, 2].map((id) => [id, piste({ id, artiste: `N${id}` })]));
    const ecoutes = [1, 2, 2, 9].map((pisteId) => ({ pisteId, date: 0 }));
    const resultat = classer(ecoutes, parId, (p) => p.artiste, (p) => p.artiste);
    expect(resultat).toEqual([
      { element: "N2", ecoutes: 2, duree: 200 },
      { element: "N1", ecoutes: 1, duree: 100 },
    ]);
  });

  it("répartit l'activité par jour ou par mois", () => {
    const maintenant = new Date(2026, 2, 15, 12);
    const le = (...d: [number, number, number, number?]) => ({ pisteId: 1, date: new Date(...d).getTime() / 1000 });
    const jours = activite([le(2026, 2, 15, 1), le(2026, 2, 9), le(2026, 2, 8, 23)], 7, maintenant);
    expect(jours.map((j) => j.ecoutes)).toEqual([1, 0, 0, 0, 0, 0, 1]);
    const mois = activite([le(2026, 2, 1), le(2025, 3, 1), le(2025, 2, 31)], 365, maintenant);
    expect(mois).toHaveLength(12);
    expect([mois[0].ecoutes, mois[11].ecoutes]).toEqual([1, 1]);
  });

  it("nomme les jours proches", () => {
    const maintenant = new Date(2026, 2, 15, 0, 30);
    expect(jourRelatif(new Date(2026, 2, 15, 0, 5).getTime() / 1000, maintenant)).toBe("Aujourd'hui");
    expect(jourRelatif(new Date(2026, 2, 14, 23, 50).getTime() / 1000, maintenant)).toBe("Hier");
  });
});

describe("selonLaFile", () => {
  const lignes = [1, 2, 3, 4].map((id, origine) => ({ p: piste({ id }), origine }));
  it("suit l'ordre de la file et garde les absents à la fin", () => {
    expect(selonLaFile(lignes, [3, 1, 4]).map((l) => l.p.id)).toEqual([3, 1, 4, 2]);
  });
  it("conserve la position d'origine de chaque ligne", () => {
    expect(selonLaFile(lignes, [4, 3, 2, 1]).map((l) => l.origine)).toEqual([3, 2, 1, 0]);
  });
  it("place un titre en double à chacune de ses places", () => {
    const doublons = [7, 8, 7].map((id, origine) => ({ p: piste({ id }), origine }));
    expect(selonLaFile(doublons, [7, 8, 7]).map((l) => l.origine)).toEqual([0, 1, 2]);
  });
});
