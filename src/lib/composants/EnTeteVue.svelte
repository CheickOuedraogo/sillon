<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    type,
    titre,
    couleur = null,
    image,
    details,
    rond = false,
    onrenommer,
  }: {
    type: string;
    titre: string;
    couleur?: string | null;
    image: Snippet;
    details?: Snippet;
    rond?: boolean;
    onrenommer?: (nom: string) => void;
  } = $props();

  let edition = $state(false);
  let saisie = $state("");

  function commencer() {
    if (!onrenommer) return;
    saisie = titre;
    edition = true;
  }

  function valider() {
    edition = false;
    if (saisie.trim() && saisie.trim() !== titre) onrenommer?.(saisie.trim());
  }

  const taillePolice = $derived(titre.length > 40 ? 36 : titre.length > 20 ? 56 : 80);
</script>

<header class="entete" style:--teinte={couleur ?? "#535370"}>
  <div class="image" class:rond>{@render image()}</div>
  <div class="textes">
    <span class="type">{type}</span>
    {#if edition}
      <!-- svelte-ignore a11y_autofocus -->
      <input
        class="champ"
        bind:value={saisie}
        autofocus
        onblur={valider}
        onkeydown={(e) => {
          if (e.key === "Enter") valider();
          if (e.key === "Escape") edition = false;
        }}
      />
    {:else}
      <h1 style:font-size="{taillePolice}px" class:editable={!!onrenommer} ondblclick={commencer} title={onrenommer ? "Double-clic pour renommer" : undefined}>
        {titre}
      </h1>
    {/if}
    {#if details}<div class="details">{@render details()}</div>{/if}
  </div>
</header>

<style>
  .entete {
    display: flex;
    align-items: flex-end;
    gap: 24px;
    margin-top: -64px;
    padding: 88px 24px 24px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--teinte) 85%, #000) 0%, color-mix(in srgb, var(--teinte) 45%, #000) 100%);
    min-height: 340px;
  }
  .image {
    width: 232px;
    flex-shrink: 0;
    box-shadow: 0 8px 40px rgb(0 0 0 / 0.5);
    border-radius: 6px;
    --rayon-pochette: 6px;
  }
  .image.rond {
    border-radius: 50%;
  }
  .textes {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  .type {
    font-size: 14px;
    font-weight: 600;
  }
  h1 {
    font-weight: 900;
    letter-spacing: -0.04em;
    line-height: 1;
    margin: 4px 0 12px;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  h1.editable {
    cursor: text;
  }
  .champ {
    font: inherit;
    font-size: 48px;
    font-weight: 900;
    letter-spacing: -0.04em;
    background: rgb(0 0 0 / 0.3);
    border: 1px solid rgb(255 255 255 / 0.3);
    border-radius: 6px;
    color: var(--texte);
    padding: 4px 12px;
    outline: none;
  }
  .details {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
    font-size: 14px;
    color: rgb(255 255 255 / 0.8);
  }
  @media (max-width: 1000px) {
    .image {
      width: 160px;
    }
  }
</style>
