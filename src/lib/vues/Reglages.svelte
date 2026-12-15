<script lang="ts">
  import { api } from "../api";
  import { bibliotheque } from "../bibliotheque.svelte";
  import Icone from "../composants/Icone.svelte";
  import { choisirDossier } from "../dossiers";
  import { dureeLongue, pluriel } from "../outils";
  import { confirmer } from "../paroles.svelte";
  import ListeRaccourcis from "../composants/ListeRaccourcis.svelte";
  import ReglagesSon from "../composants/ReglagesSon.svelte";
  import { raccourcis, raccourcisListe } from "../raccourcis";
  import { ACCENTS, reglages } from "../reglages.svelte";

  const total = $derived(bibliotheque.pistes.reduce((s, p) => s + p.duree, 0));
</script>

<div class="page">
  <h1>Réglages</h1>

  <section>
    <h2>Dossiers de musique</h2>
    <p class="aide">Les nouveaux fichiers sont ajoutés au lancement et quand tu reviens sur la fenêtre. Tes fichiers ne sont modifiés que si tu intègres des paroles ou changes leurs informations.</p>
    {#each bibliotheque.dossiers as d (d)}
      <div class="dossier">
        <Icone nom="dossier" />
        <span>{d}</span>
        <button class="retirer" onclick={() => confirmer(`Retirer ${d} de la bibliothèque ?\nLes fichiers restent sur le disque, mais les notes, likes et écoutes de ses titres seront effacés.`).then((ok) => { if (ok) bibliotheque.retirerDossier(d); })}>Retirer</button>
      </div>
    {:else}
      <p class="aide">Aucun dossier pour l'instant.</p>
    {/each}
    <div class="boutons">
      <button class="bouton" onclick={choisirDossier}><Icone nom="plus" taille={18} /> Ajouter un dossier</button>
      <button class="bouton secondaire" disabled={!!bibliotheque.progression || !bibliotheque.dossiers.length} onclick={() => bibliotheque.scanner()}>
        <Icone nom="actualiser" taille={18} /> {bibliotheque.progression ? "Analyse en cours…" : "Réanalyser"}
      </button>
    </div>
  </section>

  <section>
    <h2>Son et enchaînement</h2>
    <div class="carte"><ReglagesSon /></div>
  </section>

  <section>
    <h2>Couleur de l'interface</h2>
    <div class="couleurs">
      <button class="puce" aria-pressed={reglages.accent === "pochette"} class:actif={reglages.accent === "pochette"} onclick={() => (reglages.accent = "pochette")}>
        Selon la pochette
      </button>
      {#each ACCENTS as c (c)}
        <button class="couleur" class:actif={reglages.accent === c} style:--c={c} aria-label="Couleur {c}" aria-pressed={reglages.accent === c} onclick={() => (reglages.accent = c)}></button>
      {/each}
    </div>
  </section>

  <section>
    <h2>Bibliothèque</h2>
    <div class="stats">
      <div><strong>{bibliotheque.pistes.length.toLocaleString("fr-FR")}</strong><span>titres</span></div>
      <div><strong>{bibliotheque.albums.length.toLocaleString("fr-FR")}</strong><span>albums</span></div>
      <div><strong>{bibliotheque.artistes.length.toLocaleString("fr-FR")}</strong><span>artistes</span></div>
      <div><strong>{dureeLongue(total)}</strong><span>d'écoute</span></div>
    </div>
    <p class="aide">Formats lus : MP3, FLAC, OGG, Opus, M4A (AAC et ALAC), WAV, AIFF, et le son des vidéos MP4, MKV, WebM, MOV, AVI. {pluriel(bibliotheque.playlists.length, "playlist")}.</p>
    {#await api.ffmpegDisponible() then present}
      {#if !present}
        <p class="aide alerte">ffmpeg n'est pas installé : les vidéos sont ignorées et les fichiers Opus ne seront pas lus. Installe-le puis réanalyse la bibliothèque.</p>
      {/if}
    {/await}
  </section>

  <section>
    <h2>Raccourcis clavier</h2>
    <ListeRaccourcis liste={raccourcis} />
    <h3>Dans une liste de titres</h3>
    <ListeRaccourcis liste={raccourcisListe} />
  </section>
</div>

<style>
  .page {
    padding: 8px 24px 48px;
    max-width: 880px;
  }
  h1 {
    font-size: 48px;
    font-weight: 900;
    letter-spacing: -0.04em;
    margin-bottom: 24px;
  }
  section {
    margin-bottom: 40px;
  }
  h2 {
    font-size: 20px;
    font-weight: 800;
    margin-bottom: 8px;
  }
  .aide {
    color: var(--texte-doux);
    font-size: 14px;
    margin-bottom: 16px;
  }
  .alerte {
    color: #fbbf24;
  }
  .dossier {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 16px;
    margin-bottom: 8px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.05);
    color: var(--texte-doux);
  }
  .dossier span {
    flex: 1;
    color: var(--texte);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: ui-monospace, monospace;
    font-size: 13px;
  }
  .retirer {
    font-size: 13px;
    color: var(--texte-doux);
  }
  .retirer:hover {
    color: #ff7b7b;
  }
  .boutons {
    display: flex;
    gap: 12px;
    margin-top: 16px;
  }
  .stats {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 12px;
    margin: 12px 0 16px;
  }
  .stats div {
    display: flex;
    flex-direction: column;
    padding: 16px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.05);
  }
  .stats strong {
    font-size: 24px;
    font-weight: 800;
  }
  .stats span {
    color: var(--texte-doux);
    font-size: 13px;
  }
  .carte {
    max-width: 640px;
    padding: 20px;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.04);
    border: 1px solid var(--bord);
  }
  .couleurs {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    margin-top: 12px;
  }
  .puce.actif {
    background: var(--accent);
    color: #111;
  }
  .couleur {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--c);
    transition: transform 0.15s;
  }
  .couleur:hover {
    transform: scale(1.12);
  }
  .couleur.actif {
    box-shadow: 0 0 0 3px #16161c, 0 0 0 5px var(--c);
  }
  h3 {
    margin: 20px 0 6px;
    font-size: 15px;
  }
</style>
