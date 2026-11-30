<script lang="ts">
  import { lecteur } from "../lecteur.svelte";
  import { aller } from "../navigation.svelte";
  import type { Artiste } from "../types";
  import BoutonLecture from "./BoutonLecture.svelte";
  import Pochette from "./Pochette.svelte";

  let { artiste }: { artiste: Artiste } = $props();
  const ouvrir = () => aller({ type: "artiste", nom: artiste.nom });
</script>

<div class="carte" role="button" tabindex="0" onclick={ouvrir} onkeydown={(e) => e.key === "Enter" && ouvrir()}>
  <div class="image">
    <Pochette chemin={artiste.pochette} couleur={artiste.couleur} rond alt={artiste.nom} />
    <div class="surbouton">
      <BoutonLecture taille={48} onclick={() => lecteur.lireListe(artiste.pistes, 0, `Artiste · ${artiste.nom}`)} />
    </div>
  </div>
  <div class="titre">{artiste.nom}</div>
  <div class="sous-titre">Artiste</div>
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
    right: 4px;
    bottom: 4px;
    opacity: 0;
    transform: translateY(8px);
    transition: opacity 0.2s, transform 0.2s;
  }
  .carte:hover .surbouton {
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
  }

  .carte {
    border-radius: 16px;
    transition: background 0.25s, transform 0.25s;
  }
  .carte:hover {
    transform: translateY(-5px);
  }
  .image :global(.pochette) {
    transition: box-shadow 0.3s;
  }
  .carte:hover .image :global(.pochette) {
    box-shadow: 0 0 0 3px var(--accent), 0 18px 36px rgb(0 0 0 / 0.5);
  }
</style>
