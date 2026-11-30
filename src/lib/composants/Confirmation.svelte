<script lang="ts">
  import { confirmation } from "../paroles.svelte";
  import { fade, scale } from "svelte/transition";
  import { duree } from "../animations";
</script>

{#if confirmation.message}
  <div class="voile" transition:fade={{ duration: duree(160) }}>
    <div class="boite" transition:scale={{ start: 0.94, duration: duree(220) }} role="alertdialog" aria-modal="true">
      <p>{confirmation.message}</p>
      <div class="boutons">
        <button class="bouton secondaire" onclick={() => confirmation.repondre(false)}>Annuler</button>
        <button class="bouton" onclick={() => confirmation.repondre(true)}>Confirmer</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 150;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 0.6);
  }
  .boite {
    width: min(440px, 90vw);
    padding: 24px;
    border-radius: 16px;
    background: #20202a;
    border: 1px solid var(--bord);
    box-shadow: var(--ombre);
  }
  p {
    white-space: pre-line;
    line-height: 1.5;
    margin-bottom: 20px;
  }
  .boutons {
    display: flex;
    justify-content: flex-end;
    gap: 12px;
  }
</style>
