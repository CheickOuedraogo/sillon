<script lang="ts">
  // Grande mise en avant de l'accueil : titre en cours, sinon un album à (re)découvrir.
  import { lecteur } from "../lecteur.svelte";
  import { aller, basculerVue } from "../navigation.svelte";
  import { cleAlbum, pluriel, salutation } from "../outils";
  import type { Album } from "../types";
  import Icone from "./Icone.svelte";
  import Pochette from "./Pochette.svelte";
  import Vinyle from "./Vinyle.svelte";
  import Visualiseur from "./Visualiseur.svelte";

  let { album }: { album: Album } = $props();

  const p = $derived(lecteur.piste);
  const vedette = $derived(
    p
      ? { surtitre: lecteur.enLecture ? "En cours d'écoute" : "En pause", titre: p.titre, detail: `${p.artiste} · ${p.album}`, pochette: p.pochette, couleur: p.couleur, cle: cleAlbum(p) }
      : { surtitre: "À l'affiche", titre: album.titre, detail: `${album.artiste} · ${pluriel(album.pistes.length, "titre")}`, pochette: album.pochette, couleur: album.couleur, cle: album.cle },
  );

  function lire() {
    if (p) lecteur.basculer();
    else lecteur.lireListe(album.pistes, 0, `Album · ${album.titre}`);
  }
</script>

<section class="banniere" style:--teinte={vedette.couleur ?? "#5b3fd6"}>
  <div class="textes">
    <span class="salut">{salutation()} — {vedette.surtitre}</span>
    <h1>{vedette.titre}</h1>
    <p>{vedette.detail}</p>
    <div class="actions">
      <button class="bouton accent" onclick={lire}>
        <Icone nom={p && lecteur.enLecture ? "pause" : "lecture"} taille={18} />
        {p && lecteur.enLecture ? "Pause" : "Écouter"}
      </button>
      <button class="puce" onclick={() => aller({ type: "album", cle: vedette.cle })}>Voir l'album</button>
      {#if p}<button class="puce" onclick={() => basculerVue("paroles")}><Icone nom="paroles" taille={15} /> Paroles</button>{/if}
    </div>
  </div>
  <div class="scene" class:joue={lecteur.enLecture}>
    <div class="disque"><Vinyle pochette={vedette.pochette} tourne={lecteur.enLecture} /></div>
    <div class="couverture"><Pochette chemin={vedette.pochette} couleur={vedette.couleur} /></div>
  </div>
  <div class="onde"><Visualiseur barres={72} /></div>
</section>

<style>
  .banniere {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    min-height: 280px;
    margin: 0 12px 28px;
    padding: 32px 36px 44px;
    border-radius: 22px;
    overflow: hidden;
    background:
      radial-gradient(90% 130% at 85% 20%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%),
      linear-gradient(120deg, color-mix(in srgb, var(--teinte) 85%, #000), color-mix(in srgb, var(--teinte) 30%, #0b0b10));
    border: 1px solid var(--bord);
    box-shadow: var(--ombre);
  }
  .textes {
    position: relative;
    z-index: 1;
    min-width: 0;
  }
  .salut {
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: rgb(255 255 255 / 0.75);
  }
  h1 {
    margin: 10px 0 8px;
    font-size: clamp(32px, 3.6vw, 60px);
    font-weight: 900;
    letter-spacing: -0.045em;
    line-height: 1;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  p {
    color: rgb(255 255 255 / 0.8);
    margin-bottom: 22px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
  .scene {
    position: relative;
    width: 200px;
    flex-shrink: 0;
    margin-right: 56px;
    transform: rotate(-4deg);
  }
  .couverture {
    position: relative;
    --rayon-pochette: 14px;
  }
  .disque {
    position: absolute;
    width: 94%;
    top: 3%;
    right: 3%;
    transform: translateX(26%);
    transition: transform 0.7s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .joue .disque {
    transform: translateX(42%);
  }
  .onde {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    height: 56px;
    padding: 0 12px;
    opacity: 0.45;
    pointer-events: none;
  }
  @media (max-width: 1100px) {
    .scene {
      display: none;
    }
  }
</style>
