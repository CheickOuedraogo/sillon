<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import CarteAlbum from "../composants/CarteAlbum.svelte";
  import CarteArtiste from "../composants/CarteArtiste.svelte";
  import Grille from "../composants/Grille.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import Pochette from "../composants/Pochette.svelte";
  import BoutonLecture from "../composants/BoutonLecture.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { aller, nav } from "../navigation.svelte";
  import { comparer, correspond, motsRecherche, normaliser } from "../outils";

  let genre = $state<string | null>(null);
  const mots = $derived(motsRecherche(nav.recherche));
  const titres = $derived(mots.length ? bibliotheque.pistes.filter((p) => correspond(p, mots)) : []);
  const albums = $derived(
    mots.length ? bibliotheque.albums.filter((a) => mots.every((m) => normaliser(`${a.titre} ${a.artiste}`).includes(m))) : [],
  );
  const artistes = $derived(
    mots.length ? bibliotheque.artistes.filter((a) => mots.every((m) => normaliser(a.nom).includes(m))) : [],
  );
  const meilleur = $derived(artistes[0] ? { type: "artiste" as const, a: artistes[0] } : albums[0] ? { type: "album" as const, a: albums[0] } : null);

  const genres = $derived.by(() => {
    const compte = new Map<string, { nom: string; n: number; couleur: string | null; pochette: string | null }>();
    for (const p of bibliotheque.pistes) {
      if (!p.genre) continue;
      for (const g of p.genre.split(/[;,/]/).map((s) => s.trim()).filter(Boolean)) {
        const cle = normaliser(g);
        const e = compte.get(cle) ?? { nom: g, n: 0, couleur: null, pochette: null };
        e.n++;
        e.couleur ??= p.couleur;
        e.pochette ??= p.pochette;
        compte.set(cle, e);
      }
    }
    return [...compte.values()].sort((a, b) => b.n - a.n || comparer(a.nom, b.nom));
  });
  const pistesGenre = $derived(
    genre ? bibliotheque.pistes.filter((p) => p.genre && normaliser(p.genre).includes(normaliser(genre!))) : [],
  );
</script>

<div class="recherche">
  {#if !mots.length}
    {#if genre}
      <div class="titre-genre">
        <button class="retour" onclick={() => (genre = null)}>← Tous les genres</button>
        <h1>{genre}</h1>
        <BoutonLecture onclick={() => lecteur.lireListe(pistesGenre, 0, `Genre · ${genre}`)} />
      </div>
      <ListePistes pistes={pistesGenre} source="Genre · {genre}" />
    {:else}
      <h2>Parcourir par genre</h2>
      {#if genres.length}
        <div class="genres">
          {#each genres as g (g.nom)}
            <button class="genre" style:--teinte={g.couleur ?? "#5d4bd8"} onclick={() => (genre = g.nom)}>
              <span>{g.nom}</span>
              <div class="vignette"><Pochette chemin={g.pochette} couleur={g.couleur} taille="96px" /></div>
            </button>
          {/each}
        </div>
      {:else}
        <p class="vide">Aucun genre dans les métadonnées de ta musique.</p>
      {/if}
    {/if}
  {:else if !titres.length && !albums.length && !artistes.length}
    <div class="aucun">
      <h2>Aucun résultat pour « {nav.recherche} »</h2>
      <p>Vérifie l'orthographe ou essaie avec moins de mots.</p>
    </div>
  {:else}
    <div class="haut">
      {#if meilleur}
        <section class="meilleur">
          <h2>Meilleur résultat</h2>
          <div
            class="carte-meilleur"
            role="button"
            tabindex="0"
            onclick={() => meilleur.type === "artiste" ? aller({ type: "artiste", nom: meilleur.a.nom }) : aller({ type: "album", cle: meilleur.a.cle })}
            onkeydown={() => {}}
          >
            {#if meilleur.type === "artiste"}
              <Pochette chemin={meilleur.a.pochette} couleur={meilleur.a.couleur} rond taille="96px" />
              <strong>{meilleur.a.nom}</strong>
              <span>Artiste</span>
            {:else}
              <Pochette chemin={meilleur.a.pochette} couleur={meilleur.a.couleur} taille="96px" />
              <strong>{meilleur.a.titre}</strong>
              <span>Album · {meilleur.a.artiste}</span>
            {/if}
            <div class="lecture">
              <BoutonLecture taille={48} onclick={() => lecteur.lireListe(meilleur.a.pistes, 0, meilleur.type === "artiste" ? `Artiste · ${meilleur.a.nom}` : `Album · ${meilleur.a.titre}`)} />
            </div>
          </div>
        </section>
      {/if}
      {#if titres.length}
        <section class="titres">
          <h2>Titres</h2>
          <ListePistes pistes={titres.slice(0, 4)} album={false} source="Recherche" />
        </section>
      {/if}
    </div>
    {#if titres.length > 4}
      <h2 class="marge">Tous les titres ({titres.length})</h2>
      <ListePistes pistes={titres} source="Recherche" />
    {/if}
    {#if artistes.length}
      <Grille titre="Artistes">{#each artistes.slice(0, 12) as a (a.nom)}<CarteArtiste artiste={a} />{/each}</Grille>
    {/if}
    {#if albums.length}
      <Grille titre="Albums">{#each albums.slice(0, 24) as a (a.cle)}<CarteAlbum album={a} />{/each}</Grille>
    {/if}
  {/if}
</div>

<style>
  .recherche {
    padding: 8px 12px 32px;
  }
  h2 {
    font-size: 24px;
    font-weight: 800;
    letter-spacing: -0.02em;
    margin: 0 12px 16px;
  }
  .marge {
    margin-top: 32px;
  }
  .genres {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 20px;
    padding: 0 12px;
  }
  .genre {
    position: relative;
    aspect-ratio: 1.6;
    border-radius: 8px;
    overflow: hidden;
    padding: 16px;
    text-align: left;
    background: color-mix(in srgb, var(--teinte) 80%, #222);
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .genre span {
    position: relative;
    z-index: 1;
    overflow-wrap: anywhere;
  }
  .vignette {
    position: absolute;
    right: -16px;
    bottom: -8px;
    transform: rotate(25deg);
    transition: transform 0.25s;
  }
  .genre:hover .vignette {
    transform: rotate(18deg) scale(1.05);
  }
  .vide,
  .aucun {
    padding: 0 12px;
    color: var(--texte-doux);
  }
  .aucun {
    text-align: center;
    padding-top: 80px;
  }
  .aucun h2 {
    color: var(--texte);
  }
  .haut {
    display: grid;
    grid-template-columns: minmax(280px, 2fr) 3fr;
    gap: 24px;
    margin-bottom: 24px;
  }
  .carte-meilleur {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0 12px;
    padding: 20px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
    cursor: pointer;
    transition: background 0.2s;
  }
  .carte-meilleur:hover {
    background: rgb(255 255 255 / 0.11);
  }
  .carte-meilleur strong {
    margin-top: 12px;
    font-size: 30px;
    letter-spacing: -0.03em;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .carte-meilleur span {
    color: var(--texte-doux);
    font-size: 14px;
  }
  .lecture {
    position: absolute;
    right: 20px;
    bottom: 20px;
    opacity: 0;
    transform: translateY(8px);
    transition: opacity 0.2s, transform 0.2s;
  }
  .carte-meilleur:hover .lecture {
    opacity: 1;
    transform: none;
  }
  .titres :global(.entete) {
    display: none;
  }
  .titre-genre {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 16px;
    padding: 0 12px 24px;
  }
  .titre-genre h1 {
    font-size: 64px;
    font-weight: 900;
    letter-spacing: -0.04em;
  }
  .retour {
    color: var(--texte-doux);
    font-size: 14px;
  }
  .retour:hover {
    color: var(--texte);
  }
  @media (max-width: 1100px) {
    .haut {
      grid-template-columns: 1fr;
    }
  }
</style>
