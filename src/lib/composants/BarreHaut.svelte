<script lang="ts">
  import { avancer, nav, retour, vueCourante, aller } from "../navigation.svelte";
  import Icone from "./Icone.svelte";

  let { opacite = 0, couleur = "#1a1a22" }: { opacite?: number; couleur?: string } = $props();
  let champ = $state<HTMLInputElement>();
  const recherche = $derived(vueCourante().type === "recherche");

  $effect(() => {
    if (recherche) champ?.focus();
  });
</script>

<div class="barre" style:--fond-barre={couleur} style:--opacite={opacite}>
  <div class="fleches">
    <button aria-label="Précédent" disabled={nav.index === 0} onclick={retour}><Icone nom="gauche" /></button>
    <button aria-label="Suivant" disabled={nav.index >= nav.pile.length - 1} onclick={avancer}><Icone nom="droite" /></button>
  </div>
  {#if recherche}
    <label class="recherche">
      <Icone nom="recherche" />
      <input
        bind:this={champ}
        bind:value={nav.recherche}
        type="search"
        placeholder="Que veux-tu écouter ?"
        spellcheck="false"
        autocomplete="off"
      />
      {#if nav.recherche}
        <button aria-label="Effacer" onclick={() => ((nav.recherche = ""), champ?.focus())}><Icone nom="fermer" taille={18} /></button>
      {/if}
    </label>
  {:else}
    <button class="raccourci" onclick={() => aller({ type: "recherche" })}>
      <Icone nom="recherche" taille={18} />
      Rechercher
      <kbd>Ctrl K</kbd>
    </button>
  {/if}
</div>

<style>
  .barre {
    position: sticky;
    top: 0;
    z-index: 5;
    height: 64px;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 0 24px;
    background: color-mix(in srgb, var(--fond-barre) calc(var(--opacite) * 100%), transparent);
    transition: background 0.2s;
  }
  .fleches {
    display: flex;
    gap: 8px;
  }
  .fleches button {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    background: rgb(0 0 0 / 0.55);
  }
  .fleches button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .recherche {
    display: flex;
    align-items: center;
    gap: 10px;
    width: min(420px, 100%);
    height: 44px;
    padding: 0 14px;
    border-radius: 999px;
    background: #24242c;
    color: var(--texte-doux);
    border: 2px solid transparent;
  }
  .recherche:focus-within {
    border-color: var(--texte);
    color: var(--texte);
  }
  input {
    flex: 1;
    min-width: 0;
    background: none;
    border: none;
    outline: none;
    color: var(--texte);
    font: inherit;
    font-size: 15px;
  }
  input::-webkit-search-cancel-button {
    display: none;
  }
  .raccourci {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 14px;
    border-radius: 999px;
    background: rgb(0 0 0 / 0.45);
    color: var(--texte-doux);
    font-size: 14px;
  }
  .raccourci:hover {
    color: var(--texte);
  }
  kbd {
    font: inherit;
    font-size: 11px;
    padding: 2px 6px;
    border-radius: 4px;
    background: rgb(255 255 255 / 0.1);
  }
</style>
