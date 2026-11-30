<script lang="ts">
  // Rangée d'actions sous un en-tête : lecture, aléatoire, etc.
  import type { Snippet } from "svelte";
  import { choixAleatoire } from "../aleatoire.svelte";
  import { lecteur } from "../lecteur.svelte";
  import type { Piste } from "../types";
  import BoutonLecture from "./BoutonLecture.svelte";
  import Icone from "./Icone.svelte";

  let { pistes, source, couleur = null, children }: { pistes: Piste[]; source: string; couleur?: string | null; children?: Snippet } = $props();

  const actif = $derived(lecteur.source === source && lecteur.pisteId != null);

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
  {@render children?.()}
</div>

<style>
  .actions {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 24px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--teinte) 25%, transparent), transparent 232px);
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
