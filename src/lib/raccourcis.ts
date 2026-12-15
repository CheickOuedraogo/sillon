// Raccourcis clavier globaux.
import { bibliotheque } from "./bibliotheque.svelte";
import { lecteur } from "./lecteur.svelte";
import { aller, avancer, basculerVue, retour, vueCourante } from "./navigation.svelte";
import { dialogues, ui } from "./ui.svelte";

export const raccourcis: [string, string][] = [
  ["Espace", "Lecture / pause"],
  ["Ctrl + →", "Titre suivant"],
  ["Ctrl + ←", "Titre précédent"],
  ["→", "Avancer de 5 s"],
  ["←", "Reculer de 5 s"],
  ["↑", "Monter le volume"],
  ["↓", "Baisser le volume"],
  ["M", "Couper le son"],
  ["S", "Lecture aléatoire"],
  ["R", "Mode de répétition"],
  ["L", "Liker le titre en cours"],
  ["Q", "Afficher la file d'attente"],
  ["F", "Affichage immersif"],
  ["P", "Paroles"],
  ["B", "Bande de paroles"],
  ["E", "Égaliseur et son"],
  ["Ctrl + K", "Rechercher"],
  ["Ctrl + F", "Filtrer la liste affichée"],
  ["Alt + ←", "Page précédente"],
  ["Alt + →", "Page suivante"],
  ["?", "Afficher cette aide"],
];

/** Valables lorsqu'un titre d'une liste est sélectionné. */
export const raccourcisListe: [string, string][] = [
  ["Entrée", "Lire le titre"],
  ["↑ / ↓", "Titre précédent / suivant"],
  ["Maj + ↑ / ↓", "Étendre la sélection"],
  ["Ctrl + A", "Tout sélectionner"],
  ["Suppr", "Retirer de la playlist"],
];

function dansUnChamp(e: KeyboardEvent) {
  const cible = e.target as HTMLElement | null;
  return !!cible && (cible.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(cible.tagName));
}

export function gererClavier(e: KeyboardEvent) {
  const ctrl = e.ctrlKey || e.metaKey;

  if (ctrl && e.key === "f") {
    const filtre = document.querySelector<HTMLInputElement>("input[data-filtre]");
    if (filtre) {
      e.preventDefault();
      return filtre.select();
    }
  }
  if (ctrl && (e.key === "k" || e.key === "f")) {
    e.preventDefault();
    aller({ type: "recherche" });
    // Déjà sur la page : la vue ne change pas, il faut redonner le focus au champ.
    document.querySelector<HTMLInputElement>('input[type="search"]')?.select();
    return;
  }
  if (e.altKey && e.key === "ArrowLeft") return void (e.preventDefault(), retour());
  if (e.altKey && e.key === "ArrowRight") return void (e.preventDefault(), avancer());
  if (e.key === "Escape" && ["immersif", "paroles"].includes(vueCourante().type)) return void retour();
  if (dansUnChamp(e) || e.altKey) return;
  // Laisse les éléments focalisables (lignes, curseurs) gérer leurs propres touches.
  const role = (e.target as HTMLElement | null)?.getAttribute?.("role");
  if (role === "slider" && e.key.startsWith("Arrow")) return;

  const actions: Record<string, () => unknown> = ctrl
    ? { ArrowRight: () => lecteur.suivant(), ArrowLeft: () => lecteur.precedent() }
    : {
        " ": () => lecteur.basculer(),
        ArrowRight: () => lecteur.avancerDe(5),
        ArrowLeft: () => lecteur.avancerDe(-5),
        ArrowUp: () => lecteur.reglerVolume(lecteur.volume + 0.05),
        ArrowDown: () => lecteur.reglerVolume(lecteur.volume - 0.05),
        m: () => lecteur.basculerMuet(),
        s: () => lecteur.basculerAleatoire(),
        r: () => lecteur.basculerRepetition(),
        l: () => lecteur.pisteId != null && bibliotheque.basculerFavori(lecteur.pisteId),
        q: () => (ui.panneauFile = !ui.panneauFile),
        f: () => basculerVue("immersif"),
        p: () => basculerVue("paroles"),
        e: () => (dialogues.son = !dialogues.son),
        "?": () => (dialogues.aide = !dialogues.aide),
        b: () => (ui.bandeParoles = !ui.bandeParoles),
      };
  const action = actions[e.key.length === 1 ? e.key.toLowerCase() : e.key];
  if (action) {
    // Sur une ligne de titre, Espace ne doit pas faire défiler la page.
    e.preventDefault();
    action();
  }
}
