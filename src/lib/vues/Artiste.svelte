<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import CarteAlbum from "../composants/CarteAlbum.svelte";
  import EnTeteVue from "../composants/EnTeteVue.svelte";
  import Grille from "../composants/Grille.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import Pochette from "../composants/Pochette.svelte";
  import { normaliser, pluriel } from "../outils";

  let { nom }: { nom: string } = $props();
  let tout = $state(false);

  const artiste = $derived(bibliotheque.artistes.find((a) => normaliser(a.nom) === normaliser(nom)));
  const populaires = $derived(
    artiste ? [...artiste.pistes].sort((a, b) => b.lectures - a.lectures || (b.favori ? 1 : 0) - (a.favori ? 1 : 0)) : [],
  );
  const apparitions = $derived(
    artiste
      ? bibliotheque.albums.filter(
          (a) => normaliser(a.artiste) !== normaliser(artiste.nom) && a.pistes.some((p) => normaliser(p.artiste) === normaliser(artiste.nom)),
        )
      : [],
  );
  const ecoutes = $derived(artiste?.pistes.reduce((s, p) => s + p.lectures, 0) ?? 0);
</script>

{#if artiste}
  <EnTeteVue type="Artiste" titre={artiste.nom} couleur={artiste.couleur} rond>
    {#snippet image()}<Pochette chemin={artiste.pochette} couleur={artiste.couleur} rond alt={artiste.nom} />{/snippet}
    {#snippet details()}
      <span>{pluriel(artiste.pistes.length, "titre")} · {pluriel(artiste.albums.length, "album")} · {pluriel(ecoutes, "écoute")}</span>
    {/snippet}
  </EnTeteVue>
  <Actions pistes={populaires} source="Artiste · {artiste.nom}" couleur={artiste.couleur} />
  <h2>Populaires</h2>
  <ListePistes pistes={tout ? populaires : populaires.slice(0, 5)} source="Artiste · {artiste.nom}" />
  {#if populaires.length > 5}
    <button class="voir" onclick={() => (tout = !tout)}>{tout ? "Afficher moins" : "Voir plus"}</button>
  {/if}
  <div class="grilles">
    {#if artiste.albums.length}
      <Grille titre="Discographie">
        {#each artiste.albums as a (a.cle)}<CarteAlbum album={a} sousTitre={a.annee ? `${a.annee} · Album` : "Album"} />{/each}
      </Grille>
    {/if}
    {#if apparitions.length}
      <Grille titre="Apparaît sur">
        {#each apparitions as a (a.cle)}<CarteAlbum album={a} />{/each}
      </Grille>
    {/if}
  </div>
{:else}
  <p class="introuvable">Cet artiste n'existe plus dans ta bibliothèque.</p>
{/if}

<style>
  h2 {
    font-size: 24px;
    font-weight: 800;
    padding: 0 24px 16px;
  }
  .voir {
    margin: 12px 24px;
    color: var(--texte-doux);
    font-weight: 700;
    font-size: 14px;
  }
  .voir:hover {
    color: var(--texte);
  }
  .grilles {
    padding: 32px 12px 24px;
  }
  .introuvable {
    padding: 40px 24px;
    color: var(--texte-doux);
  }
</style>
