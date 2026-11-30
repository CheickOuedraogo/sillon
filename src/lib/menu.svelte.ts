// Menu contextuel global (clic droit ou bouton « … »).
import type { NomIcone } from "./composants/Icone.svelte";
import { bibliotheque } from "./bibliotheque.svelte";
import { lecteur } from "./lecteur.svelte";
import { aller } from "./navigation.svelte";
import { cleAlbum } from "./outils";
import type { Piste } from "./types";

export interface ElementMenu {
  libelle?: string;
  icone?: NomIcone;
  action?: () => void;
  sousMenu?: ElementMenu[];
  separateur?: boolean;
  danger?: boolean;
}

export const menu = $state<{ ouvert: boolean; x: number; y: number; elements: ElementMenu[] }>({
  ouvert: false,
  x: 0,
  y: 0,
  elements: [],
});

export function ouvrirMenu(e: MouseEvent, elements: ElementMenu[]) {
  e.preventDefault();
  e.stopPropagation();
  menu.x = e.clientX;
  menu.y = e.clientY;
  menu.elements = elements;
  menu.ouvert = true;
}

export function fermerMenu() {
  menu.ouvert = false;
}

/** Actions communes à une sélection de pistes. */
export function menuPistes(
  pistes: Piste[],
  options: { playlistId?: number; position?: number; indexFile?: number } = {},
): ElementMenu[] {
  const unique = pistes.length === 1 ? pistes[0] : null;
  const elements: ElementMenu[] = [
    { libelle: "Lire", icone: "lecture", action: () => lecteur.lireListe(pistes, 0) },
    { libelle: "Lire ensuite", icone: "prise", action: () => lecteur.lireEnsuite(pistes) },
    { libelle: "Ajouter à la file d'attente", icone: "file", action: () => lecteur.ajouterALaFile(pistes) },
    { separateur: true },
    {
      libelle: "Ajouter à une playlist",
      icone: "plus",
      sousMenu: [
        {
          libelle: "Nouvelle playlist",
          icone: "plus",
          action: async () => {
            const pl = await bibliotheque.creerPlaylist(undefined, pistes.map((p) => p.id));
            if (pl) aller({ type: "playlist", id: pl.id });
          },
        },
        ...(bibliotheque.playlists.length ? [{ separateur: true }] : []),
        ...bibliotheque.playlists.map((pl) => ({
          libelle: pl.nom,
          action: () => bibliotheque.ajouterAPlaylist(pl.id, pistes.map((p) => p.id)),
        })),
      ],
    },
  ];
  elements.push({
    libelle: "Noter",
    icone: "etoile",
    sousMenu: [5, 4, 3, 2, 1, 0].map((n) => ({
      libelle: n ? "★".repeat(n) : "Retirer la note",
      action: () => bibliotheque.noter(pistes.map((p) => p.id), n),
    })),
  });
  if (unique) {
    elements.push({
      libelle: unique.favori ? "Retirer des titres likés" : "Ajouter aux titres likés",
      icone: unique.favori ? "coeur" : "coeurVide",
      action: () => bibliotheque.basculerFavori(unique.id),
    });
  }
  if (options.playlistId != null && options.position != null) {
    elements.push({
      libelle: "Retirer de cette playlist",
      icone: "poubelle",
      danger: true,
      action: () => bibliotheque.retirerDePlaylist(options.playlistId!, options.position!),
    });
  }
  if (options.indexFile != null) {
    elements.push({
      libelle: "Retirer de la file d'attente",
      icone: "fermer",
      action: () => lecteur.retirerDeLaFile(options.indexFile!),
    });
  }
  if (unique) {
    elements.push(
      { separateur: true },
      { libelle: "Aller à l'album", icone: "album", action: () => aller({ type: "album", cle: cleAlbum(unique) }) },
      { libelle: "Aller à l'artiste", icone: "micro", action: () => aller({ type: "artiste", nom: unique.artiste }) },
    );
  }
  return elements;
}
