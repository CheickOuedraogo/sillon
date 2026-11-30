<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Banniere from "../composants/Banniere.svelte";
  import CarteAlbum from "../composants/CarteAlbum.svelte";
  import CarteArtiste from "../composants/CarteArtiste.svelte";
  import Grille from "../composants/Grille.svelte";
  import Pochette from "../composants/Pochette.svelte";
  import Egaliseur from "../composants/Egaliseur.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { aller } from "../navigation.svelte";
  import { cleAlbum } from "../outils";
  import type { Album } from "../types";

  // Albums triés par dernière écoute, puis par ajout.
  const recents = $derived(
    [...bibliotheque.albums]
      .map((a) => ({ a, t: Math.max(...a.pistes.map((p) => p.derniereLecture ?? 0)) }))
      .filter((x) => x.t > 0)
      .sort((x, y) => y.t - x.t)
      .map((x) => x.a),
  );
  const ajoutes = $derived([...bibliotheque.albums].sort((x, y) => y.ajouteLe - x.ajouteLe));
  const raccourcis = $derived([...recents, ...ajoutes.filter((a) => !recents.includes(a))].slice(0, 8));
  const ecoutes = $derived(
    [...bibliotheque.albums]
      .map((a) => ({ a, n: a.pistes.reduce((s, p) => s + p.lectures, 0) }))
      .filter((x) => x.n > 0)
      .sort((x, y) => y.n - x.n)
      .map((x) => x.a),
  );
  const artistes = $derived(
    [...bibliotheque.artistes]
      .filter((a) => a.albums.length)
      .map((a) => ({ a, n: a.pistes.reduce((s, p) => s + p.lectures, 0) }))
      .sort((x, y) => y.n - x.n || y.a.pistes.length - x.a.pistes.length)
      .map((x) => x.a),
  );
  const decouverte = $derived(
    bibliotheque.albums.filter((a) => a.pistes.every((p) => p.lectures === 0)).sort(() => 0.5 - Math.random()),
  );

  const enCours = (a: Album) => lecteur.piste != null && cleAlbum(lecteur.piste) === a.cle;
</script>

<div class="accueil">
  {#if recents[0] ?? ajoutes[0]}
    <Banniere album={recents[0] ?? ajoutes[0]} />
  {/if}

  {#if raccourcis.length}
    <div class="raccourcis">
      {#each raccourcis as a (a.cle)}
        <button class="raccourci" onclick={() => aller({ type: "album", cle: a.cle })} ondblclick={() => lecteur.lireListe(a.pistes, 0, `Album · ${a.titre}`)}>
          <Pochette chemin={a.pochette} couleur={a.couleur} taille="64px" />
          <span>{a.titre}</span>
          {#if enCours(a) && lecteur.enLecture}<Egaliseur />{/if}
        </button>
      {/each}
    </div>
  {/if}

  {#if recents.length}
    <Grille titre="Écoutés récemment" ligneUnique>
      {#each recents.slice(0, 10) as a (a.cle)}<CarteAlbum album={a} />{/each}
    </Grille>
  {/if}

  <Grille titre="Ajoutés récemment" tout={{ type: "albums" }} ligneUnique>
    {#each ajoutes.slice(0, 10) as a (a.cle)}<CarteAlbum album={a} />{/each}
  </Grille>

  {#if ecoutes.length}
    <Grille titre="Tes albums préférés" ligneUnique>
      {#each ecoutes.slice(0, 10) as a (a.cle)}<CarteAlbum album={a} />{/each}
    </Grille>
  {/if}

  <Grille titre="Tes artistes" tout={{ type: "artistes" }} ligneUnique>
    {#each artistes.slice(0, 10) as a (a.nom)}<CarteArtiste artiste={a} />{/each}
  </Grille>

  {#if decouverte.length}
    <Grille titre="Jamais écoutés" ligneUnique>
      {#each decouverte.slice(0, 10) as a (a.cle)}<CarteAlbum album={a} />{/each}
    </Grille>
  {/if}
</div>

<style>
  .accueil {
    padding: 8px 12px 32px;
  }
  .raccourcis {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(260px, 1fr));
    gap: 8px;
    padding: 0 12px;
    margin-bottom: 36px;
  }
  .raccourci {
    display: flex;
    align-items: center;
    gap: 14px;
    padding-right: 14px;
    border-radius: 6px;
    overflow: hidden;
    background: rgb(255 255 255 / 0.08);
    font-weight: 700;
    font-size: 14px;
    text-align: left;
    transition: background 0.2s;
    --rayon-pochette: 0;
  }
  .raccourci span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .raccourci:hover {
    background: rgb(255 255 255 / 0.16);
  }

  .raccourci {
    border-radius: 12px;
    border: 1px solid var(--bord);
    box-shadow: var(--relief);
    transition: background 0.2s, transform 0.2s;
  }
  .raccourci:hover {
    transform: translateY(-3px);
  }
</style>
