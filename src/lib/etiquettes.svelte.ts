// Ouverture de l'éditeur de métadonnées.
import type { Piste } from "./types";

export const edition = $state<{ pistes: Piste[] }>({ pistes: [] });

export function modifierInfos(pistes: Piste[]) {
  edition.pistes = pistes;
}
