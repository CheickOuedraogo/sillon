<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import CarteArtiste from "../composants/CarteArtiste.svelte";
  import Grille from "../composants/Grille.svelte";
  import { pluriel } from "../outils";

  let tous = $state(false);
  // Par défaut, seuls les artistes qui ont au moins un album à leur nom.
  const artistes = $derived(tous ? bibliotheque.artistes : bibliotheque.artistes.filter((a) => a.albums.length));
</script>

<div class="page">
  <div class="entete">
    <div>
      <h1>Artistes</h1>
      <p>{pluriel(artistes.length, "artiste")}</p>
    </div>
    <label><input type="checkbox" bind:checked={tous} /> Inclure les artistes invités</label>
  </div>
  <Grille>
    {#each artistes as a (a.nom)}<CarteArtiste artiste={a} />{/each}
  </Grille>
</div>

<style>
  .page {
    padding: 8px 12px 32px;
  }
  .entete {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    padding: 0 12px 16px;
  }
  h1 {
    font-size: 48px;
    font-weight: 900;
    letter-spacing: -0.04em;
  }
  p,
  label {
    color: var(--texte-doux);
    font-size: 14px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }
  input {
    accent-color: var(--accent);
  }
</style>
