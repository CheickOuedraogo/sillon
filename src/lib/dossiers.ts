import { open } from "@tauri-apps/plugin-dialog";
import { bibliotheque } from "./bibliotheque.svelte";

export async function choisirDossier() {
  const chemin = await open({ directory: true, multiple: false, title: "Choisir un dossier de musique" });
  if (typeof chemin === "string") await bibliotheque.ajouterDossier(chemin);
}
