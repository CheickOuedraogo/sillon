<script lang="ts">
  import { urlPochette } from "../api";
  import { bibliotheque } from "../bibliotheque.svelte";
  import Curseur from "../composants/Curseur.svelte";
  import Icone from "../composants/Icone.svelte";
  import Pochette from "../composants/Pochette.svelte";
  import Vinyle from "../composants/Vinyle.svelte";
  import Visualiseur from "../composants/Visualiseur.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { basculerVue, retour } from "../navigation.svelte";
  import { duree } from "../outils";

  const p = $derived(lecteur.piste);
  const fond = $derived(urlPochette(p?.pochette ?? null));
  const suivante = $derived(lecteur.aSuivre[0]);
</script>

<div class="immersif" style:--teinte={p?.couleur ?? "#2b2b3a"}>
  {#if fond}<img class="flou" crossorigin="anonymous" src={fond} alt="" />{/if}
  <div class="voile"></div>

  <button class="fermer" aria-label="Quitter l'affichage immersif" onclick={retour}><Icone nom="reduire" /></button>

  {#if p}
    <div class="contenu">
      <div class="pochette" class:joue={lecteur.enLecture}>
        <div class="disque"><Vinyle pochette={p.pochette} tourne={lecteur.enLecture} /></div>
        <div class="couverture"><Pochette chemin={p.pochette} couleur={p.couleur} alt={p.album} /></div>
      </div>
      <div class="infos">
        <span class="source">{lecteur.source || "En cours de lecture"}</span>
        <h1>{p.titre}</h1>
        <p>{p.artiste} — {p.album}</p>
        <div class="onde"><Visualiseur barres={48} /></div>
        <div class="progression">
          <span>{duree(lecteur.position)}</span>
          <Curseur valeur={lecteur.position} max={lecteur.duree || 1} pas={5} libelle="Position" onchange={(v) => lecteur.chercher(v)} />
          <span>{duree(lecteur.duree)}</span>
        </div>
        <div class="commandes">
          <button class:actif={lecteur.aleatoire} aria-label="Aléatoire" onclick={() => lecteur.basculerAleatoire()}><Icone nom="aleatoire" taille={24} /></button>
          <button aria-label="Précédent" onclick={() => lecteur.precedent()}><Icone nom="precedent" taille={32} /></button>
          <button class="principal" aria-label={lecteur.enLecture ? "Pause" : "Lecture"} onclick={() => lecteur.basculer()}>
            <Icone nom={lecteur.enLecture ? "pause" : "lecture"} taille={32} />
          </button>
          <button aria-label="Suivant" onclick={() => lecteur.suivant()}><Icone nom="suivant" taille={32} /></button>
          <button class:actif={p.favori} aria-label="Titre liké" onclick={() => bibliotheque.basculerFavori(p.id)}>
            <Icone nom={p.favori ? "coeur" : "coeurVide"} taille={24} />
          </button>
        </div>
        <button class="puce vers-paroles" onclick={() => basculerVue("paroles")}><Icone nom="paroles" taille={16} /> Voir les paroles</button>
        {#if suivante}
          <div class="suivante">À suivre : <strong>{suivante.titre}</strong> · {suivante.artiste}</div>
        {/if}
      </div>
    </div>
  {:else}
    <div class="contenu"><p>Rien en cours de lecture.</p></div>
  {/if}
</div>

<style>
  .immersif {
    position: absolute;
    inset: 0;
    z-index: 20;
    overflow: hidden;
    background: color-mix(in srgb, var(--teinte) 40%, #000);
    border-radius: var(--rayon);
  }
  .flou {
    position: absolute;
    top: -80px;
    left: -80px;
    width: calc(100% + 160px);
    height: calc(100% + 160px);
    object-fit: cover;
    filter: blur(80px) saturate(1.6);
    opacity: 0.7;
    transform: scale(1.2);
    animation: respiration 18s ease-in-out infinite alternate;
  }
  .voile {
    position: absolute;
    inset: 0;
    background: linear-gradient(180deg, rgb(0 0 0 / 0.15), rgb(0 0 0 / 0.65));
  }
  .fermer {
    position: absolute;
    top: 20px;
    right: 20px;
    z-index: 2;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: 50%;
    background: rgb(0 0 0 / 0.4);
  }
  .contenu {
    position: relative;
    z-index: 1;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 64px;
    padding: 48px;
  }
  .couverture {
    position: relative;
  }
  .disque {
    position: absolute;
    width: 94%;
    top: 3%;
    right: 3%;
    transition: transform 0.8s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .joue .disque {
    transform: translateX(34%);
  }
  .onde {
    height: 72px;
    margin-bottom: 12px;
  }
  .pochette {
    position: relative;
    margin-right: 8%;
    flex-shrink: 0;
    width: min(40vh, 28vw);
    --rayon-pochette: 12px;
    transform: scale(0.94);
    transition: transform 0.6s cubic-bezier(0.2, 0.8, 0.2, 1);
    filter: drop-shadow(0 30px 60px rgb(0 0 0 / 0.6));
  }
  .pochette.joue {
    transform: none;
  }
  .infos {
    flex: 1;
    max-width: 520px;
    min-width: 0;
  }
  .source {
    font-size: 13px;
    text-transform: uppercase;
    letter-spacing: 0.12em;
    color: rgb(255 255 255 / 0.7);
  }
  h1 {
    margin: 12px 0 8px;
    font-size: clamp(32px, 5vw, 64px);
    font-weight: 900;
    letter-spacing: -0.04em;
    line-height: 1.05;
    overflow-wrap: anywhere;
  }
  p {
    font-size: 18px;
    color: rgb(255 255 255 / 0.8);
    margin-bottom: 16px;
  }
  .progression {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: 13px;
    font-variant-numeric: tabular-nums;
    color: rgb(255 255 255 / 0.8);
  }
  .commandes {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 24px;
  }
  .commandes button {
    display: grid;
    place-items: center;
    color: rgb(255 255 255 / 0.85);
    transition: transform 0.15s, color 0.15s;
  }
  .commandes button:hover {
    color: #fff;
    transform: scale(1.08);
  }
  .commandes button.actif {
    color: var(--accent);
  }
  .principal {
    width: 72px;
    height: 72px;
    border-radius: 50%;
    background: #fff;
    color: #111 !important;
  }
  .vers-paroles {
    margin-top: 24px;
  }
  .suivante {
    margin-top: 16px;
    padding: 12px 16px;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.25);
    font-size: 14px;
    color: rgb(255 255 255 / 0.75);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .suivante strong {
    color: #fff;
  }
  @keyframes respiration {
    to {
      transform: scale(1.35) rotate(6deg);
    }
  }
  @media (max-width: 1000px) {
    .contenu {
      flex-direction: column;
      gap: 32px;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .flou {
      animation: none;
    }
  }
</style>
