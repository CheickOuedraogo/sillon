<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import EnTeteVue from "../composants/EnTeteVue.svelte";
  import Icone from "../composants/Icone.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import { MIX } from "../mix";
  import { composerMix, dureeLongue, nomLibre, pluriel } from "../outils";
  import { notifier } from "../notifications.svelte";
  import type { IdMix } from "../types";

  let { id }: { id: IdMix } = $props();
  let filtre = $state("");
  const mix = $derived(MIX[id]);
  const pistes = $derived(composerMix(id, bibliotheque.pistes));
  const source = $derived(`Mix · ${mix.nom}`);
  const duree = $derived(pistes.reduce((s, p) => s + p.duree, 0));

  async function enregistrer() {
    const nom = nomLibre(mix.nom, bibliotheque.playlists.map((p) => p.nom));
    const pl = await bibliotheque.creerPlaylist(nom, pistes.map((p) => p.id));
    if (pl) notifier(`Playlist « ${pl.nom} » créée`);
  }
</script>

<EnTeteVue type="Mix automatique" titre={mix.nom} couleur={mix.couleurs[0]}>
  {#snippet image()}
    <div class="vignette" style:background="linear-gradient(135deg, {mix.couleurs[0]}, {mix.couleurs[1]})"><Icone nom={mix.icone} taille={88} /></div>
  {/snippet}
  {#snippet details()}
    <span>{mix.detail}{pistes.length ? ` · ${pluriel(pistes.length, "titre")}, ${dureeLongue(duree)}` : ""}</span>
  {/snippet}
</EnTeteVue>
{#if pistes.length}
  <Actions {pistes} {source} couleur={mix.couleurs[0]} bind:filtre>
    <button class="action" aria-label="Enregistrer comme playlist" title="Enregistrer comme playlist" onclick={enregistrer}>
      <Icone nom="plus" taille={28} />
    </button>
  </Actions>
  <ListePistes {pistes} {source} {filtre} />
{:else}
  <p class="vide">{mix.vide}</p>
{/if}

<style>
  .vignette {
    aspect-ratio: 1;
    display: grid;
    place-items: center;
    border-radius: 6px;
  }
  .vide {
    padding: 40px 24px;
    color: var(--texte-doux);
  }
</style>
