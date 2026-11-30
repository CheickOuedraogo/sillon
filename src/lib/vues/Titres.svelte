<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import { comparer, dureeLongue, pluriel } from "../outils";
  import type { Piste } from "../types";

  type Tri = "album" | "titre" | "artiste" | "ajout" | "duree" | "ecoutes" | "note";
  let tri = $state<Tri>("album");

  const tris: Record<Tri, [string, (a: Piste, b: Piste) => number]> = {
    album: ["Album", () => 0],
    titre: ["Titre", (a, b) => comparer(a.titre, b.titre)],
    artiste: ["Artiste", (a, b) => comparer(a.artiste, b.artiste) || comparer(a.album, b.album)],
    ajout: ["Date d'ajout", (a, b) => b.ajouteLe - a.ajouteLe],
    duree: ["Durée", (a, b) => b.duree - a.duree],
    ecoutes: ["Les plus écoutés", (a, b) => b.lectures - a.lectures],
    note: ["Les mieux notés", (a, b) => b.note - a.note],
  };

  const pistes = $derived(tri === "album" ? bibliotheque.pistes : [...bibliotheque.pistes].sort(tris[tri][1]));
  const total = $derived(bibliotheque.pistes.reduce((s, p) => s + p.duree, 0));
</script>

<div class="entete">
  <h1>Tous les titres</h1>
  <p>{pluriel(pistes.length, "titre")} · {dureeLongue(total)}</p>
</div>
<Actions {pistes} source="Tous les titres">
  <label class="tri">
    Trier par
    <select bind:value={tri}>
      {#each Object.entries(tris) as [cle, [libelle]] (cle)}<option value={cle}>{libelle}</option>{/each}
    </select>
  </label>
</Actions>
<ListePistes {pistes} source="Tous les titres" ajoute />

<style>
  .entete {
    padding: 8px 24px 0;
  }
  h1 {
    font-size: 48px;
    font-weight: 900;
    letter-spacing: -0.04em;
  }
  p {
    color: var(--texte-doux);
    margin-top: 4px;
  }
  .tri {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 14px;
    color: var(--texte-doux);
  }
  select {
    background: #24242c;
    color: var(--texte);
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 6px;
    padding: 6px 10px;
    font: inherit;
  }
</style>
