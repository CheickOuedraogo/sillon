<script lang="ts">
  import { urlPochette } from "../api";
  import Icone from "./Icone.svelte";

  let {
    chemin,
    taille = "100%",
    rond = false,
    couleur = null,
    alt = "",
  }: { chemin: string | null; taille?: string; rond?: boolean; couleur?: string | null; alt?: string } = $props();

  let erreur = $state(false);
  let url = $derived(erreur ? null : urlPochette(chemin));
</script>

<div
  class="pochette"
  class:rond
  style:width={taille}
  style:height={taille}
  style:--teinte={couleur ?? "#3a3a48"}
>
  {#if url}
    <img src={url} {alt} loading="lazy" decoding="async" draggable="false" onerror={() => (erreur = true)} />
  {:else}
    <Icone nom={rond ? "micro" : "note"} taille={28} />
  {/if}
</div>

<style>
  .pochette {
    flex-shrink: 0;
    aspect-ratio: 1;
    border-radius: var(--rayon-pochette, 6px);
    overflow: hidden;
    display: grid;
    place-items: center;
    color: rgb(255 255 255 / 0.55);
    background: linear-gradient(135deg, var(--teinte), color-mix(in srgb, var(--teinte) 35%, #111));
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.35);
  }
  .rond {
    border-radius: 50%;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
</style>
