<script lang="ts">
  import { choixAleatoire } from "../aleatoire.svelte";
  import { bibliotheque } from "../bibliotheque.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { exporterPlaylist, importerPlaylist } from "../dossiers";
  import { ouvrirMenu } from "../menu.svelte";
  import { confirmer } from "../paroles.svelte";
  import { aller, vueCourante } from "../navigation.svelte";
  import { pluriel } from "../outils";
  import type { Playlist, Vue } from "../types";
  import Egaliseur from "./Egaliseur.svelte";
  import Icone, { type NomIcone } from "./Icone.svelte";
  import Mosaique from "./Mosaique.svelte";

  const vue = $derived(vueCourante());
  let filtre = $state<"tout" | "playlists" | "albums" | "artistes">("tout");
  let depot = $state<number | null>(null);

  const liens: { libelle: string; icone: NomIcone; vue: Vue }[] = [
    { libelle: "Accueil", icone: "accueil", vue: { type: "accueil" } },
    { libelle: "Rechercher", icone: "recherche", vue: { type: "recherche" } },
    { libelle: "Mes écoutes", icone: "statistiques", vue: { type: "ecoutes" } },
  ];

  function actif(v: Vue) {
    return JSON.stringify(v) === JSON.stringify(vue);
  }

  function menuPlaylist(e: MouseEvent, pl: Playlist) {
    ouvrirMenu(e, [
      { libelle: "Lire", icone: "lecture", action: () => lecteur.lireListe(bibliotheque.pistesDe(pl.pistes), 0, `Playlist · ${pl.nom}`) },
      { libelle: "Ajouter à la file d'attente", icone: "file", action: () => lecteur.ajouterALaFile(bibliotheque.pistesDe(pl.pistes)) },
      { libelle: "Exporter en M3U", icone: "exporter", action: () => exporterPlaylist(pl.nom, bibliotheque.pistesDe(pl.pistes)) },
      { separateur: true },
      {
        libelle: "Supprimer",
        icone: "poubelle",
        danger: true,
        action: async () => {
          if (await confirmer(`Supprimer « ${pl.nom} » ? Les titres restent dans ta bibliothèque.`)) bibliotheque.supprimerPlaylist(pl.id);
        },
      },
    ]);
  }

  function menuAjout(e: MouseEvent) {
    ouvrirMenu(e, [
      { libelle: "Nouvelle playlist", icone: "plus", action: nouvelle },
      { libelle: "Playlist aléatoire", icone: "aleatoire", action: () => choixAleatoire.generer(bibliotheque.pistes) },
      { libelle: "Importer une playlist M3U", icone: "importer", action: importerPlaylist },
    ]);
  }

  function survoler(e: DragEvent, id: number) {
    if (!e.dataTransfer?.types.includes("application/x-sillon-pistes")) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = "copy";
    depot = id;
  }

  function deposer(e: DragEvent, id: number) {
    depot = null;
    const donnees = e.dataTransfer?.getData("application/x-sillon-pistes");
    if (!donnees) return;
    e.preventDefault();
    bibliotheque.ajouterAPlaylist(id, JSON.parse(donnees));
  }

  async function nouvelle() {
    const pl = await bibliotheque.creerPlaylist();
    if (pl) aller({ type: "playlist", id: pl.id });
  }
</script>

<aside>
  <nav class="bloc haut">
    <div class="logo">
      <svg width="28" height="28" viewBox="0 0 32 32" aria-hidden="true">
        <circle cx="16" cy="16" r="15" fill="var(--accent)" />
        <circle cx="16" cy="16" r="10.5" fill="none" stroke="#111" stroke-width="1.2" opacity="0.55" />
        <circle cx="16" cy="16" r="7" fill="none" stroke="#111" stroke-width="1.2" opacity="0.55" />
        <circle cx="16" cy="16" r="3" fill="#111" />
      </svg>
      <span>Sillon</span>
    </div>
    {#each liens as l (l.libelle)}
      <button class="lien" title={l.libelle} class:actif={actif(l.vue)} onclick={() => aller(l.vue)}>
        <Icone nom={l.icone} taille={24} />
        <span class="libelle">{l.libelle}</span>
      </button>
    {/each}
  </nav>

  <section class="bloc bibliotheque">
    <header>
      <button class="lien titre" title="Tous les titres" onclick={() => aller({ type: "titres" })}>
        <Icone nom="bibliotheque" taille={24} />
        <span class="libelle">Bibliothèque</span>
      </button>
      <button class="icone" aria-label="Créer ou importer une playlist" title="Créer ou importer une playlist" onclick={menuAjout}>
        <Icone nom="plus" />
      </button>
    </header>

    <div class="filtres">
      {#each [["playlists", "Playlists"], ["albums", "Albums"], ["artistes", "Artistes"]] as [cle, libelle] (cle)}
        <button
          class="pastille"
          class:active={filtre === cle}
          onclick={() => (filtre = filtre === cle ? "tout" : (cle as typeof filtre))}
        >
          {libelle}
        </button>
      {/each}
    </div>

    <div class="elements">
      {#if filtre === "tout" || filtre === "playlists"}
        <button class="element" title="Playlist aléatoire" disabled={!bibliotheque.pistes.length} onclick={() => choixAleatoire.generer(bibliotheque.pistes)}>
          <span class="vignette generer"><Icone nom="aleatoire" taille={20} /></span>
          <span class="textes">
            <span class="nom">Playlist aléatoire</span>
            <span class="detail">Générer et écouter</span>
          </span>
        </button>
        <button class="element" title="Titres likés" class:actif={actif({ type: "favoris" })} onclick={() => aller({ type: "favoris" })}>
          <span class="vignette favoris"><Icone nom="coeur" taille={18} /></span>
          <span class="textes">
            <span class="nom">Titres likés</span>
            <span class="detail">Playlist · {pluriel(bibliotheque.favoris.length, "titre")}</span>
          </span>
        </button>
        {#each bibliotheque.playlists as pl (pl.id)}
          <button
            class="element"
            title={pl.nom}
            class:actif={actif({ type: "playlist", id: pl.id })}
            class:depot={depot === pl.id}
            onclick={() => aller({ type: "playlist", id: pl.id })}
            oncontextmenu={(e) => menuPlaylist(e, pl)}
            ondragover={(e) => survoler(e, pl.id)}
            ondragleave={() => (depot = null)}
            ondrop={(e) => deposer(e, pl.id)}
          >
            <span class="vignette"><Mosaique pistes={bibliotheque.pistesDe(pl.pistes)} /></span>
            <span class="textes">
              <span class="nom" class:joue={lecteur.source === `Playlist · ${pl.nom}`}>{pl.nom}</span>
              <span class="detail">Playlist · {pluriel(pl.pistes.length, "titre")}</span>
            </span>
            {#if lecteur.source === `Playlist · ${pl.nom}` && lecteur.enLecture}<Egaliseur />{/if}
          </button>
        {/each}
      {/if}

      {#if filtre === "albums"}
        {#each bibliotheque.albums as a (a.cle)}
          <button class="element" class:actif={actif({ type: "album", cle: a.cle })} onclick={() => aller({ type: "album", cle: a.cle })}>
            <span class="vignette"><Mosaique pistes={a.pistes.slice(0, 1)} /></span>
            <span class="textes">
              <span class="nom">{a.titre}</span>
              <span class="detail">Album · {a.artiste}</span>
            </span>
          </button>
        {/each}
      {/if}

      {#if filtre === "artistes"}
        {#each bibliotheque.artistes as a (a.nom)}
          <button class="element" class:actif={actif({ type: "artiste", nom: a.nom })} onclick={() => aller({ type: "artiste", nom: a.nom })}>
            <span class="vignette ronde"><Mosaique pistes={a.pistes.filter((p) => p.pochette).slice(0, 1)} /></span>
            <span class="textes">
              <span class="nom">{a.nom}</span>
              <span class="detail">Artiste</span>
            </span>
          </button>
        {/each}
      {/if}

      {#if filtre === "tout"}
        <hr />
        {#each [["titres", "note", "Tous les titres"], ["albums", "album", "Albums"], ["artistes", "micro", "Artistes"]] as [type, icone, libelle] (type)}
          <button class="element" title={libelle} class:actif={vue.type === type} onclick={() => aller({ type } as Vue)}>
            <span class="vignette neutre"><Icone nom={icone as NomIcone} taille={18} /></span>
            <span class="textes"><span class="nom">{libelle}</span></span>
          </button>
        {/each}
      {/if}
    </div>

    <footer>
      {#if bibliotheque.progression}
        <div class="scan">
          <Icone nom="actualiser" taille={14} classe="tourne" />
          {#if bibliotheque.progression.total}
            Analyse… {bibliotheque.progression.traites} / {bibliotheque.progression.total}
          {:else}
            Recherche de nouveaux fichiers…
          {/if}
        </div>
      {/if}
      <button class="lien petit" title="Réglages" class:actif={actif({ type: "reglages" })} onclick={() => aller({ type: "reglages" })}>
        <Icone nom="reglages" taille={18} />
        <span class="libelle">Réglages</span>
      </button>
    </footer>
  </section>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-height: 0;
  }
  .bloc {
    background: var(--fond-panneau);
    border-radius: var(--rayon);
    padding: 8px 12px;
  }
  .haut {
    display: flex;
    flex-direction: column;
  }
  .logo {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px 12px;
    font-size: 20px;
    font-weight: 800;
    letter-spacing: -0.03em;
  }
  .lien {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 10px 12px;
    color: var(--texte-doux);
    font-weight: 700;
    font-size: 15px;
    transition: color 0.15s;
  }
  .lien:hover,
  .lien.actif {
    color: var(--texte);
  }
  .lien.petit {
    font-size: 13px;
    gap: 10px;
    padding: 8px 12px;
  }
  .bibliotheque {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding-bottom: 4px;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .icone {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    color: var(--texte-doux);
  }
  .icone:hover {
    color: var(--texte);
    background: rgb(255 255 255 / 0.08);
  }
  .filtres {
    display: flex;
    gap: 8px;
    padding: 8px 4px 12px;
    flex-wrap: wrap;
  }
  .pastille {
    padding: 6px 12px;
    border-radius: 999px;
    background: rgb(255 255 255 / 0.08);
    font-size: 13px;
  }
  .pastille:hover {
    background: rgb(255 255 255 / 0.14);
  }
  .pastille.active {
    background: var(--texte);
    color: #111;
  }
  .elements {
    flex: 1;
    overflow-y: auto;
    margin: 0 -8px;
    padding: 0 4px;
  }
  .element {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 8px;
    border-radius: 6px;
    text-align: left;
    /* Les longues listes d'albums et d'artistes ne sont dessinées qu'à l'écran. */
    content-visibility: auto;
    contain-intrinsic-height: auto 64px;
  }
  .element:hover {
    background: rgb(255 255 255 / 0.07);
  }
  .element.actif {
    background: rgb(255 255 255 / 0.12);
  }
  .element.depot {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  .vignette {
    width: 48px;
    height: 48px;
    flex-shrink: 0;
    border-radius: 4px;
    overflow: hidden;
    display: grid;
    place-items: center;
  }
  .vignette.ronde {
    border-radius: 50%;
  }
  .vignette.favoris {
    background: linear-gradient(135deg, #4b2bd6, #9b8cf0);
  }
  .vignette.generer {
    background: linear-gradient(135deg, var(--accent), color-mix(in srgb, var(--accent) 35%, #14141c));
    color: #111;
  }
  .vignette.neutre {
    background: rgb(255 255 255 / 0.08);
    color: var(--texte-doux);
  }
  .textes {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .nom,
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .nom {
    font-size: 15px;
  }
  .nom.joue {
    color: var(--accent);
  }
  .detail {
    font-size: 13px;
    color: var(--texte-doux);
  }
  hr {
    border: none;
    border-top: 1px solid rgb(255 255 255 / 0.08);
    margin: 8px;
  }
  footer {
    border-top: 1px solid rgb(255 255 255 / 0.06);
    padding-top: 4px;
  }
  .scan {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px 4px;
    font-size: 12px;
    color: var(--texte-doux);
  }
  .scan :global(.tourne) {
    animation: tourner 1s linear infinite;
  }
  @keyframes tourner {
    to {
      transform: rotate(360deg);
    }
  }

  .bloc {
    border: 1px solid var(--bord);
    box-shadow: var(--relief);
  }
  .logo span {
    background: linear-gradient(90deg, #fff, var(--accent));
    background-clip: text;
    -webkit-background-clip: text;
    color: transparent;
  }
  .lien.actif,
  .element.actif {
    border-radius: 10px;
    background: linear-gradient(90deg, color-mix(in srgb, var(--accent) 24%, transparent), transparent);
    box-shadow: inset 3px 0 0 var(--accent);
  }

  .element {
    transition: background 0.18s, transform 0.18s;
  }
  .element:active {
    transform: scale(0.97);
  }
  @media (max-width: 1100px) {
    .bloc {
      padding: 8px 6px;
    }
    .libelle,
    .textes,
    .filtres,
    .scan,
    .element :global(.egaliseur),
    .logo span {
      display: none;
    }
    .logo,
    .lien,
    .element {
      justify-content: center;
    }
    header {
      flex-direction: column;
    }
    .elements {
      margin: 0;
      padding: 0;
    }
  }
</style>
