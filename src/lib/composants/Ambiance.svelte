<script lang="ts">
  // Fond d'ambiance : halos colorés et pochette floutée, en fondu à chaque titre.
  import { fade } from "svelte/transition";
  import { urlPochette } from "../api";

  let { pochette, couleur }: { pochette: string | null; couleur: string | null } = $props();
  const url = $derived(urlPochette(pochette));
</script>

<div class="ambiance" aria-hidden="true">
  {#key url ?? couleur}
    <div class="couche" transition:fade={{ duration: 900 }}>
      {#if url}<img class="image" crossorigin="anonymous" src={url} alt="" />{/if}
      <div class="halos" style:--teinte={couleur ?? "#6a3df0"}></div>
    </div>
  {/key}
</div>

<style>
  .ambiance {
    position: fixed;
    inset: 0;
    z-index: -1;
    overflow: hidden;
    background: #08080c;
  }
  .couche,
  .halos {
    position: absolute;
    inset: 0;
  }
  /* Flouter une petite image puis l'agrandir coûte bien moins cher qu'un flou plein écran. */
  .image {
    position: absolute;
    top: 0;
    left: 0;
    width: 12.5%;
    height: 12.5%;
    object-fit: cover;
    filter: blur(12px) saturate(1.8);
    transform: scale(10) translate(45%, 45%);
    opacity: 0.45;
  }
  .halos {
    background:
      radial-gradient(60% 50% at 12% 0%, color-mix(in srgb, var(--teinte) 55%, transparent), transparent 70%),
      radial-gradient(50% 60% at 100% 25%, color-mix(in srgb, var(--accent) 26%, transparent), transparent 70%),
      radial-gradient(70% 60% at 55% 115%, color-mix(in srgb, var(--teinte) 50%, transparent), transparent 70%);
  }
</style>
