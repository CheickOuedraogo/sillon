<script lang="ts">
  // Lecture aléatoire par étoiles, ou génération d'une playlist au hasard.
  import { choixAleatoire as choix } from "../aleatoire.svelte";
  import { bibliotheque } from "../bibliotheque.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { aller } from "../navigation.svelte";
  import { filtrerParNote, nomLibre, pluriel, tirerPlaylist } from "../outils";
  import Icone from "./Icone.svelte";
  import { fade, scale } from "svelte/transition";
  import { duree } from "../animations";

  const retenus = $derived(filtrerParNote(choix.pistes, choix.min, choix.max));
  const valeurs = [0, 1, 2, 3, 4, 5];
  const tailles = [10, 20, 30, 50, 0];
  const titre = $derived(choix.playlist ? "Playlist aléatoire" : "Aléatoire par étoiles");
  const nombre = $derived(choix.playlist && choix.taille ? Math.min(choix.taille, retenus.length) : retenus.length);
  const nom = (n: number) => (n === 0 ? "Sans note" : "★".repeat(n));

  // Les deux bornes restent toujours cohérentes.
  function regler(borne: "min" | "max", n: number) {
    choix[borne] = n;
    if (choix.min > choix.max) choix[borne === "min" ? "max" : "min"] = n;
  }

  async function creer() {
    const pistes = tirerPlaylist(choix.pistes, choix.taille, choix.min, choix.max);
    const nom = nomLibre("Mix aléatoire", bibliotheque.playlists.map((p) => p.nom));
    const pl = await bibliotheque.creerPlaylist(nom, pistes.map((p) => p.id));
    if (!pl) return;
    aller({ type: "playlist", id: pl.id });
    await lecteur.lireListe(pistes, 0, `Playlist · ${pl.nom}`);
  }

  function lancer() {
    choix.ouvert = false;
    if (choix.playlist) return void creer();
    choix.retenir();
    lecteur.lireAleatoire(retenus, `${choix.source} · notes ${choix.min} à ${choix.max}`);
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && (choix.ouvert = false)} />

{#if choix.ouvert}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="voile" transition:fade={{ duration: duree(160) }} onclick={(e) => e.target === e.currentTarget && (choix.ouvert = false)}>
    <div class="boite" transition:scale={{ start: 0.94, duration: duree(220) }} role="dialog" aria-modal="true" aria-label={titre}>
      <h2>{titre}</h2>
      <p>{choix.source}</p>
      {#if choix.playlist}
        <div class="borne">
          <span>Nombre de titres</span>
          <div class="choix">
            {#each tailles as n (n)}
              <button class="puce" class:actif={choix.taille === n} onclick={() => (choix.taille = n)}>
                {n || "Tous"}
              </button>
            {/each}
          </div>
        </div>
      {/if}
      {#each [["min", "Minimum"], ["max", "Maximum"]] as const as [borne, libelle] (borne)}
        <div class="borne">
          <span>{libelle}</span>
          <div class="choix">
            {#each valeurs as n (n)}
              <button class="puce" class:actif={choix[borne] === n} onclick={() => regler(borne, n)}>
                {nom(n)}
              </button>
            {/each}
          </div>
        </div>
      {/each}
      <div class="pied">
        <span>{nombre ? pluriel(nombre, "titre") : "Aucun titre dans cette plage"}</span>
        <button class="puce" onclick={() => (choix.ouvert = false)}>Annuler</button>
        <button class="bouton accent" disabled={!retenus.length} onclick={lancer}>
          <Icone nom="aleatoire" taille={18} /> {choix.playlist ? "Créer et écouter" : "Lancer"}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 140;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 0.6);
  }
  .boite {
    width: min(560px, 92vw);
    padding: 24px;
    border-radius: 18px;
    background: #1d1d27;
    border: 1px solid var(--bord);
    box-shadow: var(--ombre);
  }
  h2 {
    font-size: 22px;
    font-weight: 800;
  }
  p {
    color: var(--texte-doux);
    margin: 4px 0 18px;
  }
  .borne {
    margin-bottom: 14px;
  }
  .borne > span {
    display: block;
    margin-bottom: 8px;
    font-size: 13px;
    font-weight: 700;
  }
  .choix {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .puce.actif {
    background: var(--accent);
    color: #111;
  }
  .pied {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 20px;
  }
  .pied > span {
    flex: 1;
    color: var(--texte-doux);
    font-size: 14px;
  }
</style>
