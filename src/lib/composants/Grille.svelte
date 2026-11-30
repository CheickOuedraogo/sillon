<script lang="ts">
  import type { Snippet } from "svelte";
  import { aller } from "../navigation.svelte";
  import type { Vue } from "../types";

  let {
    titre,
    tout,
    ligneUnique = false,
    children,
  }: { titre?: string; tout?: Vue; ligneUnique?: boolean; children: Snippet } = $props();
</script>

<section>
  {#if titre}
    <header>
      <h2>{titre}</h2>
      {#if tout}<button class="tout" onclick={() => aller(tout)}>Tout afficher</button>{/if}
    </header>
  {/if}
  <div class="grille" class:ligne-unique={ligneUnique}>
    {@render children()}
  </div>
</section>

<style>
  section {
    margin-bottom: 32px;
  }
  header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    padding: 0 12px;
    margin-bottom: 8px;
  }
  h2 {
    font-size: 24px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .tout {
    color: var(--texte-doux);
    font-size: 14px;
    font-weight: 700;
  }
  .tout:hover {
    color: var(--texte);
    text-decoration: underline;
  }
  .grille {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
  }
  .ligne-unique {
    grid-auto-rows: 0;
    grid-template-rows: auto;
    overflow: hidden;
  }
</style>
