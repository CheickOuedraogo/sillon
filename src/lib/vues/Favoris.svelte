<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import EnTeteVue from "../composants/EnTeteVue.svelte";
  import Icone from "../composants/Icone.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import { dureeLongue, pluriel } from "../outils";

  let filtre = $state("");
  const pistes = $derived(bibliotheque.favoris);
  const duree = $derived(pistes.reduce((s, p) => s + p.duree, 0));
</script>

<EnTeteVue type="Playlist" titre="Titres likés" couleur="#5038d8">
  {#snippet image()}<div class="coeur"><Icone nom="coeur" taille={80} /></div>{/snippet}
  {#snippet details()}<span>{pluriel(pistes.length, "titre")}{pistes.length ? `, ${dureeLongue(duree)}` : ""}</span>{/snippet}
</EnTeteVue>
<Actions {pistes} source="Titres likés" couleur="#5038d8" bind:filtre />
{#if pistes.length}
  <ListePistes {pistes} source="Titres likés" ajoute {filtre} />
{:else}
  <div class="vide">
    <h2>Les titres que tu aimes apparaîtront ici</h2>
    <p>Clique sur le cœur à côté d'un titre pour l'enregistrer.</p>
  </div>
{/if}

<style>
  .coeur {
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    border-radius: 6px;
    background: linear-gradient(135deg, #4b2bd6, #9b8cf0);
  }
  .vide {
    padding: 24px;
    text-align: center;
  }
  .vide h2 {
    font-size: 24px;
    margin-bottom: 8px;
  }
  .vide p {
    color: var(--texte-doux);
  }
</style>
