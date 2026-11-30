<script lang="ts">
  import { lecteur } from "../lecteur.svelte";
  import { menuPistes, ouvrirMenu } from "../menu.svelte";
  import { aller } from "../navigation.svelte";
  import type { Album } from "../types";
  import BoutonLecture from "./BoutonLecture.svelte";
  import Pochette from "./Pochette.svelte";

  let { album, sousTitre }: { album: Album; sousTitre?: string } = $props();

  const actif = $derived(lecteur.source === `Album · ${album.titre}` && lecteur.enLecture);

  function lire() {
    if (lecteur.source === `Album · ${album.titre}` && lecteur.pisteId != null) lecteur.basculer();
    else lecteur.lireListe(album.pistes, 0, `Album · ${album.titre}`);
  }
</script>

<div
  class="carte"
  role="button"
  tabindex="0"
  onclick={() => aller({ type: "album", cle: album.cle })}
  onkeydown={(e) => e.key === "Enter" && aller({ type: "album", cle: album.cle })}
  oncontextmenu={(e) => ouvrirMenu(e, menuPistes(album.pistes))}
>
  <div class="image">
    <Pochette chemin={album.pochette} couleur={album.couleur} alt={album.titre} />
    <div class="bouton" class:visible={actif}>
      <BoutonLecture enLecture={actif} taille={48} onclick={lire} />
    </div>
  </div>
  <div class="titre">{album.titre}</div>
  <div class="sous-titre">{sousTitre ?? `${album.annee ? `${album.annee} · ` : ""}${album.artiste}`}</div>
</div>

<style>
  .carte {
    padding: 12px;
    border-radius: 8px;
    cursor: pointer;
    transition: background 0.2s;
    min-width: 0;
  }
  .carte:hover,
  .carte:focus-visible {
    background: rgb(255 255 255 / 0.07);
    outline: none;
  }
  .image {
    position: relative;
    margin-bottom: 12px;
  }
  .bouton {
    position: absolute;
    right: 8px;
    bottom: 8px;
    opacity: 0;
    transform: translateY(8px);
    transition: opacity 0.2s, transform 0.2s;
  }
  .carte:hover .bouton,
  .bouton.visible {
    opacity: 1;
    transform: none;
  }
  .titre {
    font-weight: 700;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sous-titre {
    margin-top: 4px;
    color: var(--texte-doux);
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }
</style>
