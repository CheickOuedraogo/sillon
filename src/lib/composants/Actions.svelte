<script lang="ts">
  // Rangée d'actions sous un en-tête : lecture, aléatoire, etc.
  import type { Snippet } from "svelte";
  import { choixAleatoire } from "../aleatoire.svelte";
  import { lecteur } from "../lecteur.svelte";
  import type { Piste } from "../types";
  import BoutonLecture from "./BoutonLecture.svelte";
  import Icone from "./Icone.svelte";

  let {
    pistes,
    source,
    couleur = null,
    filtre = $bindable(),
    children,
  }: {
    pistes: Piste[];
    source: string;
    couleur?: string | null;
    /** Lié à une chaîne, affiche un champ pour filtrer la liste. */
    filtre?: string;
    children?: Snippet;
  } = $props();

  const actif = $derived(lecteur.source === source && lecteur.pisteId != null);
  const melangee = $derived(actif && lecteur.aleatoire);

  function lire() {
    if (actif) lecteur.basculer();
    else lecteur.lireListe(pistes, 0, source);
  }
</script>

<div class="actions" style:--teinte={couleur ?? "#535370"}>
  <BoutonLecture enLecture={actif && lecteur.enLecture} onclick={lire} />
  <button class="action" aria-label="Lecture aléatoire" title="Lecture aléatoire" onclick={() => lecteur.lireAleatoire(pistes, source)}>
    <Icone nom="aleatoire" taille={28} />
  </button>
  <button class="action" aria-label="Aléatoire par étoiles" title="Aléatoire par étoiles" onclick={() => choixAleatoire.ouvrir(pistes, source)}>
    <Icone nom="etoileDe" taille={28} />
  </button>
  {#if melangee}
    <button class="action" aria-label="Enregistrer ce mélange" title="Enregistrer ce mélange en playlist" onclick={() => lecteur.enregistrerLeMelange()}>
      <Icone nom="plus" taille={26} />
    </button>
  {/if}
  {@render children?.()}
  {#if filtre !== undefined}
    <label class="filtre" class:rempli={filtre}>
      <Icone nom="recherche" taille={16} />
      <input
        data-filtre
        bind:value={filtre}
        placeholder="Filtrer"
        aria-label="Filtrer la liste"
        title="Filtrer la liste (Ctrl+F)"
        spellcheck="false"
        onkeydown={(e) => {
          if (e.key !== "Escape") return;
          filtre = "";
          e.currentTarget.blur();
        }}
      />
      {#if filtre}<button aria-label="Effacer le filtre" onclick={() => (filtre = "")}><Icone nom="fermer" taille={14} /></button>{/if}
    </label>
  {/if}
</div>

<style>
  .actions {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 24px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--teinte) 25%, transparent), transparent 232px);
  }
  .filtre {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 150px;
    height: 36px;
    margin-left: auto;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid transparent;
    color: var(--texte-doux);
    transition: width 0.25s, background 0.2s, border-color 0.2s;
  }
  .filtre:hover,
  .filtre:focus-within,
  .filtre.rempli {
    background: rgb(255 255 255 / 0.08);
    border-color: var(--bord);
  }
  .filtre:focus-within,
  .filtre.rempli {
    width: 240px;
    color: var(--texte);
  }
  .filtre input {
    flex: 1;
    min-width: 0;
    background: none;
    border: none;
    outline: none;
    color: var(--texte);
    font: inherit;
    font-size: 14px;
  }
  .filtre button {
    display: grid;
  }
  .actions :global(.action) {
    display: grid;
    place-items: center;
    color: var(--texte-doux);
    transition: color 0.15s, transform 0.15s;
  }
  .actions :global(.action:hover) {
    color: var(--texte);
    transform: scale(1.05);
  }
</style>
