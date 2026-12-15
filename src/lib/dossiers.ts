// Actions qui passent par une fenêtre de choix de fichier du système.
import { open, save } from "@tauri-apps/plugin-dialog";
import { api } from "./api";
import { bibliotheque } from "./bibliotheque.svelte";
import { aller } from "./navigation.svelte";
import { erreur, notifier } from "./notifications.svelte";
import { pluriel } from "./outils";
import type { Piste } from "./types";

export async function choisirDossier() {
  const chemin = await open({ directory: true, multiple: false, title: "Choisir un dossier de musique" });
  if (typeof chemin === "string") await bibliotheque.ajouterDossier(chemin);
}

export async function importerPlaylist() {
  try {
    const chemin = await open({
      multiple: false,
      title: "Importer une playlist",
      filters: [{ name: "Playlists M3U", extensions: ["m3u", "m3u8"] }],
    });
    if (typeof chemin !== "string") return;
    const { playlist, introuvables } = await api.importerPlaylist(chemin);
    bibliotheque.playlists.push(playlist);
    aller({ type: "playlist", id: playlist.id });
    notifier(
      `${pluriel(playlist.pistes.length, "titre importé", "titres importés")}` +
        (introuvables ? `, ${pluriel(introuvables, "introuvable")} dans ta bibliothèque` : ""),
      "info",
      5000,
    );
  } catch (e) {
    erreur(e);
  }
}

export async function exporterPlaylist(nom: string, pistes: Piste[]) {
  try {
    const destination = await save({
      title: "Exporter la playlist",
      defaultPath: `${nom.replace(/[\\/:*?"<>|]/g, "-")}.m3u8`,
      filters: [{ name: "Playlist M3U", extensions: ["m3u8", "m3u"] }],
    });
    if (!destination) return;
    await api.exporterPlaylist(pistes.map((p) => p.id), destination);
    notifier(`Playlist exportée : ${destination}`, "info", 5000);
  } catch (e) {
    erreur(e);
  }
}
