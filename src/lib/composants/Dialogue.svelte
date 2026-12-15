<script lang="ts">
  // Fenêtre modale commune : voile, titre, fermeture par Échap ou clic à côté.
  import type { Snippet } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { duree } from "../animations";
  import Icone from "./Icone.svelte";

  let {
    titre,
    sousTitre,
    largeur = 560,
    fermer,
    children,
    pied,
  }: { titre: string; sousTitre?: string; largeur?: number; fermer: () => void; children: Snippet; pied?: Snippet } = $props();

  let boite = $state<HTMLDivElement>();

  $effect(() => {
    const avant = document.activeElement as HTMLElement | null;
    // Un champ `autofocus` de la fenêtre garde la main.
    if (!boite?.contains(avant)) boite?.focus();
    return () => avant?.isConnected && avant.focus({ preventScroll: true });
  });

  function clavier(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      fermer();
    } else if (e.key === "Tab" && boite) {
      // Le focus tourne à l'intérieur de la fenêtre.
      const cibles = [...boite.querySelectorAll<HTMLElement>("button:not(:disabled), input, select, [tabindex='0']")];
      const bord = e.shiftKey ? cibles[0] : cibles.at(-1);
      const dehors = !boite.contains(document.activeElement);
      if (cibles.length && (document.activeElement === bord || dehors || (e.shiftKey && document.activeElement === boite))) {
        e.preventDefault();
        (e.shiftKey ? cibles.at(-1) : cibles[0])?.focus();
      }
    }
  }
</script>

<svelte:window onkeydowncapture={clavier} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="voile" transition:fade={{ duration: duree(160) }} onpointerdown={(e) => e.target === e.currentTarget && fermer()}>
  <div
    bind:this={boite}
    class="boite"
    style:max-width="{largeur}px"
    transition:scale={{ start: 0.95, duration: duree(220) }}
    role="dialog"
    aria-modal="true"
    aria-label={titre}
    tabindex="-1"
  >
    <header>
      <div>
        <h2>{titre}</h2>
        {#if sousTitre}<p>{sousTitre}</p>{/if}
      </div>
      <button class="fermer" aria-label="Fermer" onclick={fermer}><Icone nom="fermer" taille={18} /></button>
    </header>
    <div class="corps">{@render children()}</div>
    {#if pied}<footer>{@render pied()}</footer>{/if}
  </div>
</div>

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 140;
    display: grid;
    place-items: center;
    padding: 24px;
    background: rgb(0 0 0 / 0.6);
  }
  .boite {
    display: flex;
    flex-direction: column;
    width: 100%;
    max-height: calc(100vh - 48px);
    border-radius: 18px;
    background: #1d1d27;
    border: 1px solid var(--bord);
    box-shadow: var(--ombre);
    outline: none;
  }
  header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    padding: 22px 24px 14px;
  }
  header div {
    min-width: 0;
  }
  h2 {
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  p {
    margin-top: 4px;
    color: var(--texte-doux);
    font-size: 14px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .fermer {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    color: var(--texte-doux);
  }
  .fermer:hover {
    background: rgb(255 255 255 / 0.08);
    color: var(--texte);
  }
  .corps {
    overflow-y: auto;
    padding: 4px 24px 24px;
  }
  footer {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 12px;
    padding: 16px 24px;
    border-top: 1px solid rgb(255 255 255 / 0.07);
  }
</style>
