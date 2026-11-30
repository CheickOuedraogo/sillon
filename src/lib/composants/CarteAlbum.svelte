<script lang="ts">
  import { lecteur } from "../lecteur.svelte";
  import { menuPistes, ouvrirMenu } from "../menu.svelte";
  import { aller } from "../navigation.svelte";
  import type { Album } from "../types";
  import BoutonLecture from "./BoutonLecture.svelte";
  import Pochette from "./Pochette.svelte";
  import Vinyle from "./Vinyle.svelte";

  let { album, sousTitre }: { album: Album; sousTitre?: string } = $props();

  const actif = $derived(lecteur.source === `Album · ${album.titre}` && lecteur.enLecture);

  function lire() {
    if (lecteur.source === `Album · ${album.titre}` && lecteur.pisteId != null) lecteur.basculer();
    else lecteur.lireListe(album.pistes, 0, `Album · ${album.titre}`);
  }
</script>

<div
  class="carte"
  class:actif
  style:--teinte={album.couleur ?? "#4a4a66"}
  role="button"
  tabindex="0"
  onclick={() => aller({ type: "album", cle: album.cle })}
  onkeydown={(e) => e.key === "Enter" && aller({ type: "album", cle: album.cle })}
  oncontextmenu={(e) => ouvrirMenu(e, menuPistes(album.pistes))}
>
  <div class="image">
    <div class="disque"><Vinyle pochette={album.pochette} tourne={actif} /></div>
    <div class="couverture"><Pochette chemin={album.pochette} couleur={album.couleur} alt={album.titre} /></div>
    <div class="surbouton" class:visible={actif}>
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
  .surbouton {
    position: absolute;
    right: 8px;
    bottom: 8px;
    opacity: 0;
    transform: translateY(8px);
    transition: opacity 0.2s, transform 0.2s;
  }
  .carte:hover .surbouton,
  .surbouton.visible {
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

  .carte {
    border-radius: 16px;
    border: 1px solid transparent;
    transition: background 0.25s, transform 0.25s, box-shadow 0.25s, border-color 0.25s;
  }
  .carte:hover,
  .carte:focus-visible,
  .carte.actif {
    background: linear-gradient(160deg, color-mix(in srgb, var(--teinte) 38%, transparent), rgb(255 255 255 / 0.04));
    border-color: var(--bord);
    box-shadow: 0 18px 36px color-mix(in srgb, var(--teinte) 35%, transparent);
    transform: translateY(-5px);
  }
  .couverture {
    position: relative;
    --rayon-pochette: 10px;
  }
  .disque {
    position: absolute;
    width: 90%;
    top: 5%;
    right: 5%;
    transition: transform 0.45s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .carte:hover .disque,
  .carte.actif .disque {
    transform: translateX(15%);
  }
  .surbouton {
    z-index: 1;
  }
</style>
