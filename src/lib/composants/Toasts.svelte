<script lang="ts">
  import { flip } from "svelte/animate";
  import { fly } from "svelte/transition";
  import { notifications, retirer } from "../notifications.svelte";
</script>

<div class="toasts" aria-live="polite">
  {#each notifications.liste as n (n.id)}
    <div class="toast" class:erreur={n.type === "erreur"} animate:flip={{ duration: 200 }} transition:fly={{ y: 16, duration: 200 }}>
      {n.texte}
      {#if n.action}
        <button onclick={() => (n.action?.faire(), retirer(n.id))}>{n.action.libelle}</button>
      {/if}
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    left: 50%;
    bottom: 164px;
    transform: translateX(-50%);
    z-index: 200;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    pointer-events: none;
  }
  .toast {
    padding: 10px 18px;
    border-radius: 8px;
    background: #f2f2f2;
    color: #111;
    font-size: 14px;
    font-weight: 600;
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.4);
    max-width: 560px;
    text-align: center;
  }
  button {
    margin-left: 12px;
    padding: 2px 4px;
    font-weight: 800;
    text-decoration: underline;
    pointer-events: auto;
  }
  .toast.erreur {
    background: #e5484d;
    color: #fff;
  }
</style>
