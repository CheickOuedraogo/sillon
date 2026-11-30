<script lang="ts">
  import { api } from "../api";
  import { bibliotheque } from "../bibliotheque.svelte";
  import Icone from "../composants/Icone.svelte";
  import { choisirDossier } from "../dossiers";
  import { dureeLongue, pluriel } from "../outils";
  import { confirmer } from "../paroles.svelte";
  import { raccourcis } from "../raccourcis";

  const total = $derived(bibliotheque.pistes.reduce((s, p) => s + p.duree, 0));
</script>

<div class="page">
  <h1>Réglages</h1>

  <section>
    <h2>Dossiers de musique</h2>
    <p class="aide">Sillon surveille ces dossiers et leurs sous-dossiers. Les fichiers ne sont modifiés que si tu intègres des paroles.</p>
    {#each bibliotheque.dossiers as d (d)}
      <div class="dossier">
        <Icone nom="dossier" />
        <span>{d}</span>
        <button class="retirer" onclick={() => confirmer(`Retirer ${d} de la bibliothèque ?`).then((ok) => { if (ok) bibliotheque.retirerDossier(d); })}>Retirer</button>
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
    <dl class="raccourcis">
      {#each raccourcis as [touches, description] (touches)}
        <div>
          <dt>{#each touches.split(" + ") as t, i (i)}{#if i}<span class="plus">+</span>{/if}<kbd>{t}</kbd>{/each}</dt>
          <dd>{description}</dd>
        </div>
      {/each}
    </dl>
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
  .raccourcis {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 4px 32px;
  }
  .raccourcis div {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 0;
    border-bottom: 1px solid rgb(255 255 255 / 0.06);
    font-size: 14px;
  }
  dd {
    color: var(--texte-doux);
  }
  kbd {
    font: inherit;
    font-size: 12px;
    padding: 2px 8px;
    border-radius: 4px;
    background: rgb(255 255 255 / 0.1);
    border-bottom: 2px solid rgb(255 255 255 / 0.15);
  }
  .plus {
    margin: 0 4px;
    color: var(--texte-doux);
  }
</style>
