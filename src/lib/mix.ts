// Présentation des listes composées automatiquement (voir `composerMix`).
import type { NomIcone } from "./composants/Icone.svelte";
import type { IdMix } from "./types";

export const MIX: Record<IdMix, { nom: string; detail: string; icone: NomIcone; couleurs: [string, string]; vide: string }> = {
  adores: {
    nom: "Tes préférés",
    detail: "Likés ou notés 4 étoiles",
    icone: "etoile",
    couleurs: ["#e0417c", "#5b1d6e"],
    vide: "Like des titres ou donne-leur 4 étoiles pour les retrouver ici.",
  },
  boucle: {
    nom: "En boucle",
    detail: "Ce que tu écoutes le plus",
    icone: "repetition",
    couleurs: ["#f08a3c", "#7a1f2b"],
    vide: "Les titres écoutés plusieurs fois apparaîtront ici.",
  },
  nouveautes: {
    nom: "Nouveautés",
    detail: "Ajoutées récemment",
    icone: "plus",
    couleurs: ["#2fb98a", "#0f3f52"],
    vide: "Rien de neuf ces 60 derniers jours.",
  },
  oublies: {
    nom: "Oubliés",
    detail: "Délaissés depuis un mois",
    icone: "horloge",
    couleurs: ["#6d6bf0", "#241a55"],
    vide: "Aucun titre aimé n'a été délaissé plus d'un mois.",
  },
  decouverte: {
    nom: "À découvrir",
    detail: "Encore jamais écoutés",
    icone: "recherche",
    couleurs: ["#2f9fe0", "#12305e"],
    vide: "Tu as déjà tout écouté. Bravo !",
  },
};
