<script lang="ts">
  // Lecture aléatoire par étoiles, ou génération d'une playlist au hasard.
  import { choixAleatoire as choix } from "../aleatoire.svelte";
  import { bibliotheque } from "../bibliotheque.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { selectionner, tirerPlaylist, type QuelsTitres } from "../melange";
  import { aller } from "../navigation.svelte";
  import { comparer, genresDe, nomLibre, pluriel } from "../outils";
  import { reglages } from "../reglages.svelte";
  import Icone from "./Icone.svelte";
  import Interrupteur from "./Interrupteur.svelte";
  import { untrack } from "svelte";
  import { fade, scale, slide } from "svelte/transition";
  import { duree } from "../animations";

  const retenus = $derived(selectionner(choix.pistes, choix.criteres));
  const valeurs = [0, 1, 2, 3, 4, 5];
  const tailles = [10, 20, 30, 50];
  const durees: [number, string][] = [
    [30, "30 min"],
    [60, "1 h"],
    [120, "2 h"],
  ];
  const categories: [QuelsTitres, string][] = [
    ["tous", "Tous"],
    ["likes", "Likés"],
    ["jamais", "Jamais écoutés"],
    ["ecoutes", "Déjà écoutés"],
  ];
  const titre = $derived(choix.playlist ? "Playlist aléatoire" : "Aléatoire par étoiles");
  const nom = (n: number) => (n === 0 ? "Sans note" : "★".repeat(n));

  // Genres présents dans la liste, les plus fréquents d'abord.
  const genres = $derived.by(() => {
    const compte = new Map<string, number>();
    for (const p of choix.pistes) for (const g of genresDe(p)) compte.set(g, (compte.get(g) ?? 0) + 1);
    return [...compte].sort((a, b) => b[1] - a[1] || comparer(a[0], b[0])).map(([g]) => g);
  });

  const resume = $derived.by(() => {
    if (!retenus.length) return "Aucun titre ne correspond";
    if (!choix.playlist) return pluriel(retenus.length, "titre");
    if (choix.minutes) return `Environ ${durees.find(([m]) => m === choix.minutes)?.[1]}, parmi ${pluriel(retenus.length, "titre")}`;
    return pluriel(choix.taille ? Math.min(choix.taille, retenus.length) : retenus.length, "titre");
  });

  let options = $state(false);
  $effect(() => {
    // À chaque ouverture, la section suit les filtres retenus.
    if (choix.ouvert) options = untrack(() => choix.filtresAvances);
  });

  // Les deux bornes restent toujours cohérentes.
  function regler(borne: "min" | "max", n: number) {
    choix[borne] = n;
    if (choix.min > choix.max) choix[borne === "min" ? "max" : "min"] = n;
  }

  function longueur(titres: number, minutes: number) {
    choix.taille = titres;
    choix.minutes = minutes;
  }

  const optionsMelange = () => ({
    ponderer: reglages.melangePondere,
    espacer: reglages.melangeEspace,
    parAlbums: reglages.melangeAlbums,
  });

  async function creer() {
    const pistes = tirerPlaylist(choix.pistes, choix.criteres, { titres: choix.taille, minutes: choix.minutes }, optionsMelange());
    const nom = nomLibre("Mix aléatoire", bibliotheque.playlists.map((p) => p.nom));
    const pl = await bibliotheque.creerPlaylist(nom, pistes.map((p) => p.id));
    if (!pl) return;
    aller({ type: "playlist", id: pl.id });
    await lecteur.lireListe(pistes, 0, `Playlist · ${pl.nom}`);
  }

  function lancer() {
    choix.ouvert = false;
    choix.retenir();
    if (choix.playlist) return void creer();
    const precisions = [`notes ${choix.min} à ${choix.max}`, choix.genre].filter(Boolean).join(" · ");
    lecteur.lireAleatoire(retenus, `${choix.source} · ${precisions}`);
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
          <span>Longueur</span>
          <div class="choix">
            {#each tailles as n (n)}
              <button class="puce" class:actif={!choix.minutes && choix.taille === n} onclick={() => longueur(n, 0)}>{n}</button>
            {/each}
            {#each durees as [m, libelle] (m)}
              <button class="puce" class:actif={choix.minutes === m} onclick={() => longueur(0, m)}>{libelle}</button>
            {/each}
            <button class="puce" class:actif={!choix.minutes && !choix.taille} onclick={() => longueur(0, 0)}>Tous</button>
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
      <button class="deplier" aria-expanded={options} onclick={() => (options = !options)}>
        <span class="chevron" class:ouvert={options}><Icone nom="haut" taille={14} /></span>
        Plus d'options
        {#if !options && choix.filtresAvances}<span class="pastille">filtres actifs</span>{/if}
      </button>
      {#if options}
        <div class="options" transition:slide={{ duration: duree(180) }}>
          <div class="borne">
            <span>Titres</span>
            <div class="choix">
              {#each categories as [cle, libelle] (cle)}
                <button class="puce" class:actif={choix.quoi === cle} onclick={() => (choix.quoi = cle)}>{libelle}</button>
              {/each}
            </div>
          </div>
          {#if genres.length > 1}
            <label class="borne">
              <span>Genre</span>
              <select bind:value={choix.genre}>
                <option value="">Tous les genres</option>
                {#each genres as g (g)}<option value={g}>{g}</option>{/each}
              </select>
            </label>
          {/if}
          <Interrupteur
            libelle="Écarter les titres écoutés aujourd'hui"
            detail="Laisse de côté ce que tu as entendu ces dernières 24 heures."
            bind:actif={choix.ecarterRecents}
          />
          <h3>Ordre de lecture</h3>
          <Interrupteur
            libelle="Favoriser les mieux notés"
            detail="Les titres bien notés ou likés passent plus souvent devant, les mal notés plus tard."
            bind:actif={reglages.melangePondere}
          />
          <Interrupteur
            libelle="Varier les artistes"
            detail="Évite deux titres de suite du même artiste ou du même album."
            bind:actif={reglages.melangeEspace}
          />
          <Interrupteur
            libelle="Album par album"
            detail="Mélange les albums, mais écoute chacun dans l'ordre."
            bind:actif={reglages.melangeAlbums}
          />
        </div>
      {/if}
      <div class="pied">
        <span>{resume}</span>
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
    max-height: 90vh;
    overflow-y: auto;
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
  .deplier {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
    font-size: 13px;
    font-weight: 700;
    color: var(--texte-doux);
  }
  .deplier:hover {
    color: var(--texte);
  }
  .chevron {
    display: grid;
    transform: rotate(180deg);
    transition: transform 0.2s;
  }
  .chevron.ouvert {
    transform: none;
  }
  .pastille {
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--accent);
    color: #111;
    font-size: 11px;
  }
  .options {
    display: flex;
    flex-direction: column;
    gap: 14px;
    margin-top: 14px;
    padding: 16px;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.04);
  }
  .options .borne {
    margin-bottom: 0;
  }
  h3 {
    margin-top: 4px;
    font-size: 13px;
    font-weight: 700;
    color: var(--texte-doux);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  select {
    width: 100%;
    background: #24242c;
    color: var(--texte);
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 6px;
    padding: 6px 10px;
    font: inherit;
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
