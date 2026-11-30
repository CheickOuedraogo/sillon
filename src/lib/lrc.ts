// Analyse du format LRC et recherche de la ligne en cours.

export interface Ligne {
  temps: number;
  texte: string;
}

const BALISE = /^\[(\d+):([0-5]?\d(?:[.,]\d+)?)\]/;

export function analyserLrc(contenu: string): Ligne[] {
  const lignes: Ligne[] = [];
  for (const brute of contenu.split(/\r?\n/)) {
    let reste = brute.trim();
    const temps: number[] = [];
    let m: RegExpMatchArray | null;
    while ((m = reste.match(BALISE))) {
      temps.push(Number(m[1]) * 60 + Number(m[2].replace(",", ".")));
      reste = reste.slice(m[0].length).trimStart();
    }
    for (const t of temps) lignes.push({ temps: t, texte: reste.trim() });
  }
  return lignes.sort((a, b) => a.temps - b.temps);
}

/** Indice de la dernière ligne commencée à l'instant `position`, ou -1. */
export function ligneActive(lignes: Ligne[], position: number): number {
  let bas = 0;
  let haut = lignes.length - 1;
  let resultat = -1;
  while (bas <= haut) {
    const milieu = (bas + haut) >> 1;
    if (lignes[milieu].temps <= position) {
      resultat = milieu;
      bas = milieu + 1;
    } else {
      haut = milieu - 1;
    }
  }
  return resultat;
}
