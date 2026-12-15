<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Actions from "../composants/Actions.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import { dureeLongue, organiser, pluriel, triParDefaut } from "../outils";
  import type { CleTri, Tri } from "../types";

  let tri = $state<Tri | null>(null);
  let filtre = $state("");

  const tris: [CleTri, string][] = [
    ["titre", "Titre"],
    ["artiste", "Artiste"],
    ["album", "Album"],
    ["ajout", "Date d'ajout"],
    ["duree", "Durée"],
    ["ecoutes", "Les plus écoutés"],
    ["note", "Les mieux notés"],
  ];

  const pistes = $derived(bibliotheque.pistes);
  // La lecture depuis l'en-tête suit l'ordre et le filtre affichés.
  const affichees = $derived(organiser(pistes, filtre, tri).map((l) => l.p));
  const total = $derived(bibliotheque.pistes.reduce((s, p) => s + p.duree, 0));
</script>

<div class="entete">
  <h1>Tous les titres</h1>
  <p>{pluriel(pistes.length, "titre")} · {dureeLongue(total)}</p>
</div>
<Actions pistes={affichees} source="Tous les titres" bind:filtre>
  <label class="tri">
    Trier par
    <select
      value={tri?.cle ?? ""}
      onchange={(e) => (tri = e.currentTarget.value ? triParDefaut(e.currentTarget.value as CleTri) : null)}
    >
      <option value="">Rangement par album</option>
      {#each tris as [cle, libelle] (cle)}<option value={cle}>{libelle}</option>{/each}
    </select>
  </label>
</Actions>
<ListePistes {pistes} source="Tous les titres" ajoute {filtre} bind:tri />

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
