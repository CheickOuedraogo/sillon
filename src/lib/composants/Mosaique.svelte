<script lang="ts">
  // Pochette d'une playlist : la première pochette, ou une mosaïque de quatre albums différents.
  import type { Piste } from "../types";
  import Icone from "./Icone.svelte";
  import Pochette from "./Pochette.svelte";

  let { pistes }: { pistes: Piste[] } = $props();

  const images = $derived.by(() => {
    const vues = new Set<string>();
    const resultat: Piste[] = [];
    for (const p of pistes) {
      if (p.pochette && !vues.has(p.pochette)) {
        vues.add(p.pochette);
        resultat.push(p);
        if (resultat.length === 4) break;
      }
    }
    return resultat;
  });
</script>

<div class="mosaique" class:quatre={images.length === 4}>
  {#if images.length === 0}
    <div class="vide"><Icone nom="note" taille={20} /></div>
  {:else if images.length < 4}
    <Pochette chemin={images[0].pochette} couleur={images[0].couleur} />
  {:else}
    {#each images as p (p.id)}
      <Pochette chemin={p.pochette} couleur={p.couleur} />
    {/each}
  {/if}
</div>

<style>
  .mosaique {
    width: 100%;
    height: 100%;
    --rayon-pochette: 0;
  }
  .mosaique :global(.pochette) {
    box-shadow: none;
  }
  .quatre {
    display: grid;
    grid-template-columns: 1fr 1fr;
  }
  .quatre :global(.pochette) {
    width: 100% !important;
    height: 100% !important;
  }
  .vide {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    background: #2a2a34;
    color: var(--texte-doux);
  }
</style>
