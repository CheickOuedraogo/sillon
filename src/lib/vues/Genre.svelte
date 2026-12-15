<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import EnTeteVue from "../composants/EnTeteVue.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import Mosaique from "../composants/Mosaique.svelte";
  import { dureeLongue, genresDe, normaliser, pluriel } from "../outils";

  let { nom }: { nom: string } = $props();
  let filtre = $state("");
  const pistes = $derived(bibliotheque.pistes.filter((p) => genresDe(p).some((g) => normaliser(g) === normaliser(nom))));
  const couleur = $derived(pistes.find((p) => p.couleur)?.couleur ?? null);
  const duree = $derived(pistes.reduce((s, p) => s + p.duree, 0));
</script>

<EnTeteVue type="Genre" titre={nom} {couleur}>
  {#snippet image()}<div class="mosaique"><Mosaique {pistes} /></div>{/snippet}
  {#snippet details()}<span>{pluriel(pistes.length, "titre")}, {dureeLongue(duree)}</span>{/snippet}
</EnTeteVue>
<Actions {pistes} source="Genre · {nom}" {couleur} bind:filtre />
<ListePistes {pistes} source="Genre · {nom}" {filtre} />

<style>
  .mosaique {
    aspect-ratio: 1;
    border-radius: 6px;
    overflow: hidden;
  }
</style>
