// Dérive de la couleur d'une pochette un accent toujours lisible sur fond sombre.

export const ACCENT_DEFAUT = "#ff7a45";

export function accentDepuis(hex: string | null | undefined): string {
  const m = hex?.match(/^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i);
  if (!m) return ACCENT_DEFAUT;
  const [r, v, b] = m.slice(1).map((c) => parseInt(c, 16) / 255);
  const max = Math.max(r, v, b);
  const min = Math.min(r, v, b);
  const delta = max - min;
  // Pochette quasi grise : on garde la couleur de la marque.
  if (delta < 0.08) return ACCENT_DEFAUT;
  const teinte =
    max === r ? ((v - b) / delta + 6) % 6 : max === v ? (b - r) / delta + 2 : (r - v) / delta + 4;
  // Luminosité et saturation fixées pour rester lisible avec un texte sombre.
  return `hsl(${Math.round(teinte * 60)} 88% 67%)`;
}
