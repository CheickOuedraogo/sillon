<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import CarteAlbum from "../composants/CarteAlbum.svelte";
  import Grille from "../composants/Grille.svelte";
  import { comparer, pluriel } from "../outils";

  let tri = $state<"titre" | "artiste" | "annee" | "ajout">("titre");
  const albums = $derived(
    tri === "titre"
      ? bibliotheque.albums
      : [...bibliotheque.albums].sort((a, b) =>
          tri === "artiste" ? comparer(a.artiste, b.artiste) || (a.annee ?? 0) - (b.annee ?? 0)
          : tri === "annee" ? (b.annee ?? 0) - (a.annee ?? 0)
          : b.ajouteLe - a.ajouteLe,
        ),
  );
</script>

<div class="page">
  <div class="entete">
    <div>
      <h1>Albums</h1>
      <p>{pluriel(albums.length, "album")}</p>
    </div>
    <div class="tris">
      {#each [["titre", "A-Z"], ["artiste", "Artiste"], ["annee", "Année"], ["ajout", "Récents"]] as [cle, libelle] (cle)}
        <button class:actif={tri === cle} onclick={() => (tri = cle as typeof tri)}>{libelle}</button>
      {/each}
    </div>
  </div>
  <Grille>
    {#each albums as a (a.cle)}<CarteAlbum album={a} />{/each}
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
    gap: 16px;
    padding: 0 12px 16px;
  }
  h1 {
    font-size: 48px;
    font-weight: 900;
    letter-spacing: -0.04em;
  }
  p {
    color: var(--texte-doux);
  }
  .tris {
    display: flex;
    gap: 8px;
  }
  .tris button {
    padding: 6px 14px;
    border-radius: 999px;
    background: rgb(255 255 255 / 0.08);
    font-size: 13px;
  }
  .tris button.actif {
    background: var(--texte);
    color: #111;
  }
</style>
