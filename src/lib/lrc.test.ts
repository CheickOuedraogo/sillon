import { describe, expect, it } from "vitest";
import { accentDepuis, ACCENT_DEFAUT } from "./couleurs";
import { analyserLrc, ligneActive } from "./lrc";

describe("LRC", () => {
  const lignes = analyserLrc("[ar:X]\n[00:20.50][01:00]Refrain\n[00:10,00] Début\n[00:30.00]");

  it("trie les lignes et gère les horodatages multiples", () => {
    expect(lignes.map((l) => [l.temps, l.texte])).toEqual([
      [10, "Début"], [20.5, "Refrain"], [30, ""], [60, "Refrain"],
    ]);
  });

  it("trouve la ligne en cours", () => {
    expect(ligneActive(lignes, 0)).toBe(-1);
    expect(ligneActive(lignes, 10)).toBe(0);
    expect(ligneActive(lignes, 29.9)).toBe(1);
    expect(ligneActive(lignes, 999)).toBe(3);
    expect(ligneActive([], 5)).toBe(-1);
  });
});

describe("accent", () => {
  it("éclaircit la teinte de la pochette", () => {
    expect(accentDepuis("#2d6c8c")).toBe("hsl(200 88% 67%)");
  });
  it("garde l'accent par défaut pour le gris ou l'absence de couleur", () => {
    expect(accentDepuis("#777777")).toBe(ACCENT_DEFAUT);
    expect(accentDepuis(null)).toBe(ACCENT_DEFAUT);
  });
});
