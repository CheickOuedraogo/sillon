<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import CarteAlbum from "../composants/CarteAlbum.svelte";
  import EnTeteVue from "../composants/EnTeteVue.svelte";
  import Grille from "../composants/Grille.svelte";
  import Icone from "../composants/Icone.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import Pochette from "../composants/Pochette.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { menuPistes, ouvrirMenu } from "../menu.svelte";
  import { aller } from "../navigation.svelte";
  import { dureeLongue, normaliser, pluriel } from "../outils";

  let { cle }: { cle: string } = $props();
  const album = $derived(bibliotheque.albumParCle.get(cle));
  const autres = $derived(
    album ? bibliotheque.albums.filter((a) => a.cle !== cle && normaliser(a.artiste) === normaliser(album.artiste)) : [],
  );
  const plusieursDisques = $derived(album ? new Set(album.pistes.map((p) => p.disque ?? 1)).size > 1 : false);
</script>

{#if album}
  <EnTeteVue type="Album" titre={album.titre} couleur={album.couleur}>
    {#snippet image()}<Pochette chemin={album.pochette} couleur={album.couleur} alt={album.titre} />{/snippet}
    {#snippet details()}
      <button class="lien" onclick={() => aller({ type: "artiste", nom: album.artiste })}><strong>{album.artiste}</strong></button>
      {#if album.annee}<span>• {album.annee}</span>{/if}
      <span>• {pluriel(album.pistes.length, "titre")}, {dureeLongue(album.duree)}</span>
    {/snippet}
  </EnTeteVue>
  <Actions pistes={album.pistes} source="Album · {album.titre}" couleur={album.couleur}>
    <button class="action" aria-label="Ajouter à la file d'attente" title="Ajouter à la file d'attente" onclick={() => lecteur.ajouterALaFile(album.pistes)}>
      <Icone nom="file" taille={26} />
    </button>
    <button class="action" aria-label="Plus d'options" onclick={(e) => ouvrirMenu(e, menuPistes(album.pistes))}>
      <Icone nom="plus3" taille={28} />
    </button>
  </Actions>
  <ListePistes pistes={album.pistes} source="Album · {album.titre}" pochettes={false} album={false} numerosPiste={!plusieursDisques} />
  {#if autres.length}
    <div class="autres">
      <Grille titre="Plus de {album.artiste}" tout={{ type: "artiste", nom: album.artiste }} ligneUnique>
        {#each autres as a (a.cle)}<CarteAlbum album={a} sousTitre={a.annee ? String(a.annee) : "Album"} />{/each}
      </Grille>
    </div>
  {/if}
{:else}
  <p class="introuvable">Cet album n'existe plus dans ta bibliothèque.</p>
{/if}

<style>
  .lien:hover {
    text-decoration: underline;
  }
  .autres {
    padding: 40px 12px 24px;
  }
  .introuvable {
    padding: 40px 24px;
    color: var(--texte-doux);
  }
</style>
