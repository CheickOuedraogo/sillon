<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import EnTeteVue from "../composants/EnTeteVue.svelte";
  import Icone from "../composants/Icone.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import Mosaique from "../composants/Mosaique.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { ouvrirMenu } from "../menu.svelte";
  import { exporterPlaylist } from "../dossiers";
  import { confirmer } from "../paroles.svelte";
  import { aller, retour } from "../navigation.svelte";
  import { dureeLongue, pluriel } from "../outils";

  let { id }: { id: number } = $props();
  let filtre = $state("");
  const playlist = $derived(bibliotheque.playlists.find((p) => p.id === id));
  const pistes = $derived(playlist ? bibliotheque.pistesDe(playlist.pistes) : []);
  const duree = $derived(pistes.reduce((s, p) => s + p.duree, 0));
  const couleur = $derived(pistes.find((p) => p.couleur)?.couleur ?? "#4f4f6e");

  function options(e: MouseEvent) {
    if (!playlist) return;
    ouvrirMenu(e, [
      { libelle: "Ajouter à la file d'attente", icone: "file", action: () => lecteur.ajouterALaFile(pistes) },
      { libelle: "Exporter en M3U", icone: "exporter", action: () => exporterPlaylist(playlist.nom, pistes) },
      { separateur: true },
      {
        libelle: "Supprimer la playlist",
        icone: "poubelle",
        danger: true,
        action: async () => {
          if (!(await confirmer(`Supprimer « ${playlist.nom} » ? Les titres restent dans ta bibliothèque.`))) return;
          await bibliotheque.supprimerPlaylist(playlist.id);
          retour();
        },
      },
    ]);
  }
</script>

{#if playlist}
  <EnTeteVue type="Playlist" titre={playlist.nom} {couleur} onrenommer={(nom) => bibliotheque.renommerPlaylist(playlist.id, nom)}>
    {#snippet image()}<div class="mosaique"><Mosaique {pistes} /></div>{/snippet}
    {#snippet details()}<span>{pluriel(pistes.length, "titre")}{pistes.length ? `, ${dureeLongue(duree)}` : ""}</span>{/snippet}
  </EnTeteVue>
  <Actions {pistes} source="Playlist · {playlist.nom}" {couleur} bind:filtre>
    <button class="action" aria-label="Plus d'options" onclick={options}><Icone nom="plus3" taille={28} /></button>
  </Actions>
  {#if pistes.length}
    <ListePistes {pistes} source="Playlist · {playlist.nom}" playlistId={playlist.id} {filtre} />
    <p class="astuce">Glisse les titres pour les réordonner, Suppr pour les retirer. Double-clic sur le nom pour renommer.</p>
  {:else}
    <div class="vide">
      <h2>Cette playlist est vide</h2>
      <p>Fais un clic droit sur un titre, ou glisse-le sur la playlist dans la barre latérale.</p>
      <button class="bouton" onclick={() => aller({ type: "titres" })}>Parcourir les titres</button>
    </div>
  {/if}
{:else}
  <p class="astuce">Cette playlist n'existe plus.</p>
{/if}

<style>
  .mosaique {
    aspect-ratio: 1;
    border-radius: 6px;
    overflow: hidden;
  }
  .astuce {
    padding: 24px;
    color: var(--texte-doux);
    font-size: 13px;
  }
  .vide {
    padding: 24px;
  }
  .vide h2 {
    font-size: 24px;
    margin-bottom: 8px;
  }
  .vide p {
    color: var(--texte-doux);
    margin-bottom: 24px;
  }
</style>
