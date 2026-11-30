<script lang="ts">
  import { onMount } from "svelte";
  import BandeParoles from "./lib/composants/BandeParoles.svelte";
  import { paroles } from "./lib/paroles.svelte";
  import { bibliotheque } from "./lib/bibliotheque.svelte";
  import BarreHaut from "./lib/composants/BarreHaut.svelte";
  import BarreLaterale from "./lib/composants/BarreLaterale.svelte";
  import BarreLecture from "./lib/composants/BarreLecture.svelte";
  import MenuContextuel from "./lib/composants/MenuContextuel.svelte";
  import PanneauFile from "./lib/composants/PanneauFile.svelte";
  import Toasts from "./lib/composants/Toasts.svelte";
  import Ambiance from "./lib/composants/Ambiance.svelte";
  import DialogueAleatoire from "./lib/composants/DialogueAleatoire.svelte";
  import Confirmation from "./lib/composants/Confirmation.svelte";
  import Paroles from "./lib/vues/Paroles.svelte";
  import { accentDepuis } from "./lib/couleurs";
  import { ecouterSpectre } from "./lib/spectre";
  import { lecteur } from "./lib/lecteur.svelte";
  import { nav, vueCourante } from "./lib/navigation.svelte";
  import { gererClavier } from "./lib/raccourcis";
  import { ui } from "./lib/ui.svelte";
  import Accueil from "./lib/vues/Accueil.svelte";
  import Album from "./lib/vues/Album.svelte";
  import Albums from "./lib/vues/Albums.svelte";
  import Artiste from "./lib/vues/Artiste.svelte";
  import Artistes from "./lib/vues/Artistes.svelte";
  import Bienvenue from "./lib/vues/Bienvenue.svelte";
  import Favoris from "./lib/vues/Favoris.svelte";
  import Immersif from "./lib/vues/Immersif.svelte";
  import Playlist from "./lib/vues/Playlist.svelte";
  import Recherche from "./lib/vues/Recherche.svelte";
  import Reglages from "./lib/vues/Reglages.svelte";
  import Titres from "./lib/vues/Titres.svelte";

  let defilement = $state<HTMLElement>();
  let opacite = $state(0);
  const vue = $derived(vueCourante());
  const vide = $derived(bibliotheque.chargee && bibliotheque.pistes.length === 0 && vue.type !== "reglages");

  // La couleur de la page suit la pochette mise en avant.
  const couleur = $derived.by(() => {
    if (vue.type === "album") return bibliotheque.albumParCle.get(vue.cle)?.couleur;
    if (vue.type === "artiste") return bibliotheque.artistes.find((a) => a.nom === vue.nom)?.couleur;
    if (vue.type === "playlist") {
      const pl = bibliotheque.playlists.find((p) => p.id === vue.id);
      return pl ? bibliotheque.pistesDe(pl.pistes).find((p) => p.couleur)?.couleur : null;
    }
    if (vue.type === "favoris") return "#5038d8";
    if (vue.type === "accueil") return lecteur.piste?.couleur;
    return null;
  });

  const pleinCadre = $derived(vue.type === "immersif" || vue.type === "paroles");

  // Les paroles suivent le titre en cours, quelle que soit la page.
  $effect(() => {
    paroles.charger(lecteur.pisteId);
  });
  const bande = $derived(ui.bandeParoles && lecteur.piste != null && vue.type !== "paroles");

  // Toute l'interface prend la teinte de la pochette en cours.
  $effect(() => {
    document.documentElement.style.setProperty("--accent", accentDepuis(lecteur.piste?.couleur));
  });

  // Remonte en haut à chaque changement de page.
  $effect(() => {
    void nav.index;
    void nav.pile.length;
    defilement?.scrollTo({ top: 0 });
  });

  function defiler() {
    opacite = Math.min(1, (defilement?.scrollTop ?? 0) / 240);
  }

  onMount(async () => {
    await bibliotheque.initialiser();
    await lecteur.initialiser();
    await ecouterSpectre();
  });
</script>

<svelte:window onkeydown={gererClavier} />
<svelte:document oncontextmenu={(e) => e.preventDefault()} />

<Ambiance pochette={lecteur.piste?.pochette ?? null} couleur={lecteur.piste?.couleur ?? null} />

<div class="app" class:sans-panneau={!ui.panneauFile}>
  <BarreLaterale />

  <main style:--couleur-page={couleur ?? "#2a2a3a"}>
    <div class="defilement" bind:this={defilement} onscroll={defiler}>
      {#if !pleinCadre}
        <BarreHaut {opacite} couleur={couleur ? `color-mix(in srgb, ${couleur} 55%, #000)` : "#16161c"} />
      {/if}
      <div class="fond" class:degrade={vue.type === "accueil"}></div>
      <div class="vue">
        {#key JSON.stringify(vue)}
          <div class="entree">
            {#if !bibliotheque.chargee}
              <div class="chargement"></div>
            {:else if vide}
              <Bienvenue />
            {:else if vue.type === "accueil"}
              <Accueil />
            {:else if vue.type === "recherche"}
              <Recherche />
            {:else if vue.type === "titres"}
              <Titres />
            {:else if vue.type === "albums"}
              <Albums />
            {:else if vue.type === "album"}
              {#key vue.cle}<Album cle={vue.cle} />{/key}
            {:else if vue.type === "artistes"}
              <Artistes />
            {:else if vue.type === "artiste"}
              {#key vue.nom}<Artiste nom={vue.nom} />{/key}
            {:else if vue.type === "playlist"}
              {#key vue.id}<Playlist id={vue.id} />{/key}
            {:else if vue.type === "favoris"}
              <Favoris />
            {:else if vue.type === "reglages"}
              <Reglages />
            {/if}
          </div>
        {/key}
      </div>
    </div>
    {#if vue.type === "immersif"}<Immersif />{:else if vue.type === "paroles"}<Paroles />{/if}
  </main>

  {#if ui.panneauFile}<PanneauFile />{/if}

  <div class="lecture">
    {#if bande}<BandeParoles />{/if}
    <BarreLecture />
  </div>
</div>

<MenuContextuel />
<Confirmation />
<DialogueAleatoire />
<Toasts />

<style>
  .app {
    display: grid;
    grid-template-columns: 300px minmax(0, 1fr) 320px;
    grid-template-rows: minmax(0, 1fr) auto;
    gap: 10px;
    height: 100vh;
    padding: 10px;
  }
  .app.sans-panneau {
    grid-template-columns: 300px minmax(0, 1fr);
  }
  main {
    position: relative;
    min-width: 0;
    border-radius: var(--rayon);
    background: var(--fond-vue);
    border: 1px solid var(--bord);
    box-shadow: var(--relief);
    overflow: hidden;
  }
  .defilement {
    position: relative;
    height: 100%;
    overflow-y: auto;
    overflow-x: hidden;
  }
  .fond {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 0;
    pointer-events: none;
  }
  .fond.degrade {
    height: 340px;
    background: linear-gradient(180deg, color-mix(in srgb, var(--couleur-page) 45%, transparent), transparent);
    transition: background 0.8s;
  }
  .vue {
    position: relative;
    min-height: calc(100% - 64px);
  }
  .chargement {
    height: 50vh;
  }
  .lecture {
    grid-column: 1 / -1;
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }
  /* Pas de transformation résiduelle : elle casserait les en-têtes collants. */
  .entree {
    animation: entree 0.32s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  @keyframes entree {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }
  @media (max-width: 1200px) {
    .app {
      grid-template-columns: 240px minmax(0, 1fr) 280px;
    }
    .app.sans-panneau {
      grid-template-columns: 240px minmax(0, 1fr);
    }
  }
  /* Fenêtre réduite : la colonne de gauche se limite aux icônes. */
  @media (max-width: 1100px) {
    .app {
      grid-template-columns: 84px minmax(0, 1fr) 260px;
    }
    .app.sans-panneau {
      grid-template-columns: 84px minmax(0, 1fr);
    }
  }
</style>
