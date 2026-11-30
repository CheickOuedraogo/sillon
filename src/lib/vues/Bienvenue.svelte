<script lang="ts">
  import { bibliotheque } from "../bibliotheque.svelte";
  import Icone from "../composants/Icone.svelte";
  import { choisirDossier } from "../dossiers";
</script>

<div class="bienvenue">
  <div class="disque" aria-hidden="true">
    {#each [0, 1, 2, 3, 4] as i (i)}<span style:--i={i}></span>{/each}
  </div>
  <h1>Bienvenue sur Sillon</h1>
  <p>Ta musique, chez toi. Choisis le dossier où se trouvent tes fichiers audio : Sillon les analyse et construit ta bibliothèque.</p>
  {#if bibliotheque.progression}
    <div class="progression">
      <div class="barre"><div style:width="{bibliotheque.progression.total ? (bibliotheque.progression.traites / bibliotheque.progression.total) * 100 : 5}%"></div></div>
      <span>
        {bibliotheque.progression.total ? `${bibliotheque.progression.traites} / ${bibliotheque.progression.total} fichiers analysés` : "Recherche des fichiers…"}
      </span>
    </div>
  {:else}
    <button class="bouton grand" onclick={choisirDossier}><Icone nom="dossier" /> Choisir un dossier de musique</button>
    {#if bibliotheque.dossiers.length}
      <p class="aide">Aucun fichier audio trouvé dans {bibliotheque.dossiers.join(", ")}.</p>
    {/if}
  {/if}
</div>

<style>
  .bienvenue {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 20px;
    min-height: 100%;
    padding: 48px;
    text-align: center;
  }
  .disque {
    position: relative;
    width: 180px;
    height: 180px;
    margin-bottom: 16px;
    border-radius: 50%;
    background: radial-gradient(circle, var(--accent) 0 18%, #111 19% 100%);
    box-shadow: 0 20px 60px color-mix(in srgb, var(--accent) 35%, transparent);
    animation: tourner 8s linear infinite;
  }
  .disque span {
    position: absolute;
    inset: calc(8px + var(--i) * 12px);
    border-radius: 50%;
    border: 1px solid rgb(255 255 255 / 0.08);
  }
  .disque::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: 50%;
    background: conic-gradient(from 30deg, transparent 0 20%, rgb(255 255 255 / 0.12) 25%, transparent 30% 70%, rgb(255 255 255 / 0.08) 75%, transparent 80%);
  }
  h1 {
    font-size: 40px;
    font-weight: 900;
    letter-spacing: -0.04em;
  }
  p {
    max-width: 460px;
    color: var(--texte-doux);
    line-height: 1.5;
  }
  .grand {
    padding: 14px 28px;
    font-size: 16px;
  }
  .aide {
    font-size: 13px;
  }
  .progression {
    width: min(420px, 100%);
    display: flex;
    flex-direction: column;
    gap: 8px;
    color: var(--texte-doux);
    font-size: 14px;
  }
  .barre {
    height: 6px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.12);
    overflow: hidden;
  }
  .barre div {
    height: 100%;
    background: var(--accent);
    transition: width 0.3s;
  }
  @keyframes tourner {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .disque {
      animation: none;
    }
  }
</style>
