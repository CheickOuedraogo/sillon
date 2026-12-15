<script lang="ts">
  import { rebond } from "../animations";
  import { bibliotheque } from "../bibliotheque.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { menuPistes, ouvrirMenu } from "../menu.svelte";
  import { aller, basculerVue, vueCourante } from "../navigation.svelte";
  import { cleAlbum, duree } from "../outils";
  import { reglages } from "../reglages.svelte";
  import { dialogues, ui } from "../ui.svelte";
  import { choixAleatoire } from "../aleatoire.svelte";
  import Curseur from "./Curseur.svelte";
  import Etoiles from "./Etoiles.svelte";
  import Icone from "./Icone.svelte";
  import Pochette from "./Pochette.svelte";
  import Visualiseur from "./Visualiseur.svelte";

  let apercu = $state<number | null>(null);
  const p = $derived(lecteur.piste);
  const immersif = $derived(vueCourante().type === "immersif");
  const iconeVolume = $derived(
    lecteur.muet || lecteur.volume === 0 ? "muet" : lecteur.volume < 0.5 ? "volumeBas" : "volume",
  );

  function menuMinuterie(e: MouseEvent) {
    const choix = (m: number | "fin" | null, libelle: string) => ({
      libelle,
      action: () => lecteur.programmerMinuterie(m),
    });
    ouvrirMenu(e, [
      choix(15, "Dans 15 minutes"),
      choix(30, "Dans 30 minutes"),
      choix(45, "Dans 45 minutes"),
      choix(60, "Dans 1 heure"),
      choix("fin", "À la fin du titre"),
      ...(lecteur.minuterie ? [{ separateur: true }, choix(null, "Désactiver la minuterie")] : []),
    ]);
  }
</script>

<footer class="barre" class:joue={lecteur.enLecture}>
  <div class="onde"><Visualiseur barres={96} /></div>
  <div class="gauche">
    {#if p}
      {#key p.id}
      <div class="morceau">
      <button class="pochette" aria-label="Affichage immersif" onclick={() => basculerVue("immersif")}>
        <Pochette chemin={p.pochette} couleur={p.couleur} taille="56px" />
        <span class="agrandir"><Icone nom={immersif ? "reduire" : "agrandir"} taille={14} /></span>
      </button>
      <div class="infos">
        <button class="titre" onclick={() => aller({ type: "album", cle: cleAlbum(p) })}>{p.titre}</button>
        <button class="artiste" onclick={() => aller({ type: "artiste", nom: p.artiste })}>{p.artiste}</button>
      </div>
      </div>
      {/key}
      <button use:rebond
        class="petit"
        class:actif={p.favori}
        aria-label={p.favori ? "Retirer des titres likés" : "Ajouter aux titres likés"}
        onclick={() => bibliotheque.basculerFavori(p.id)}
        oncontextmenu={(e) => ouvrirMenu(e, menuPistes([p]))}
      >
        <Icone nom={p.favori ? "coeur" : "coeurVide"} taille={18} />
      </button>
      <span class="etoiles" use:rebond><Etoiles note={p.note} taille={15} libelle="Note du titre en cours" onchange={(n) => bibliotheque.noter([p.id], n)} /></span>
    {/if}
  </div>

  <div class="centre">
    <div class="commandes">
      <button class="petit" class:actif={lecteur.aleatoire} aria-label="Lecture aléatoire" title="Lecture aléatoire (S)" onclick={() => lecteur.basculerAleatoire()}>
        <Icone nom="aleatoire" taille={18} />
      </button>
      <button
        class="petit"
        aria-label="Aléatoire par étoiles"
        title="Aléatoire par étoiles"
        onclick={() => choixAleatoire.ouvrir(bibliotheque.pistes, "Toute la bibliothèque")}
      >
        <Icone nom="etoileDe" taille={18} />
      </button>
      <button class="petit fort" aria-label="Précédent" title="Précédent (Ctrl+←)" onclick={() => lecteur.precedent()}>
        <Icone nom="precedent" />
      </button>
      <button class="principal" aria-label={lecteur.enLecture ? "Pause" : "Lecture"} title="Lecture / pause (Espace)" onclick={() => lecteur.basculer()}>
        <Icone nom={lecteur.enLecture ? "pause" : "lecture"} taille={18} />
      </button>
      <button class="petit fort" aria-label="Suivant" title="Suivant (Ctrl+→)" onclick={() => lecteur.suivant()}>
        <Icone nom="suivant" />
      </button>
      <button
        class="petit repetition"
        class:actif={lecteur.repetition !== "non"}
        aria-label="Répétition : {lecteur.repetition}"
        title="Répétition (R)"
        onclick={() => lecteur.basculerRepetition()}
      >
        <Icone nom="repetition" taille={18} />
        {#if lecteur.repetition === "une"}<span class="un">1</span>{/if}
      </button>
    </div>
    <div class="progression">
      <span class="temps">{duree(apercu ?? lecteur.position)}</span>
      <Curseur
        valeur={lecteur.position}
        max={lecteur.duree || 1}
        pas={5}
        libelle="Position dans le titre"
        onapercu={(v) => (apercu = v)}
        onchange={(v) => lecteur.chercher(v)}
      />
      <span class="temps">{duree(lecteur.duree)}</span>
    </div>
  </div>

  <div class="droite">
    <button
      class="petit"
      class:actif={reglages.egaliseurActif}
      aria-label="Égaliseur et son"
      title="Égaliseur et son (E)"
      onclick={() => (dialogues.son = true)}
    >
      <Icone nom="egaliseur" taille={18} />
    </button>
    <button class="petit" class:actif={lecteur.minuterie} aria-label="Minuterie de sommeil" title="Minuterie de sommeil" onclick={menuMinuterie}>
      <Icone nom="lune" taille={18} />
    </button>
    <button
      class="petit"
      class:actif={vueCourante().type === "paroles"}
      aria-label="Paroles"
      title="Paroles (P)"
      onclick={() => basculerVue("paroles")}
    >
      <Icone nom="paroles" taille={18} />
    </button>
    <button
      class="petit"
      class:actif={ui.bandeParoles}
      aria-label="Bande de paroles"
      aria-pressed={ui.bandeParoles}
      title="Bande de paroles (B)"
      onclick={() => (ui.bandeParoles = !ui.bandeParoles)}
    >
      <Icone nom="bandeParoles" taille={18} />
    </button>
    <button class="petit" class:actif={ui.panneauFile} aria-label="File d'attente" title="File d'attente (Q)" onclick={() => (ui.panneauFile = !ui.panneauFile)}>
      <Icone nom="file" taille={18} />
    </button>
    <button class="petit" aria-label={lecteur.muet ? "Réactiver le son" : "Couper le son"} title="Muet (M)" onclick={() => lecteur.basculerMuet()}>
      <Icone nom={iconeVolume} taille={18} />
    </button>
    <div class="volume">
      <Curseur valeur={lecteur.muet ? 0 : lecteur.volume} libelle="Volume" onchange={(v) => lecteur.reglerVolume(v)} />
    </div>
  </div>
</footer>

<style>
  .barre {
    display: grid;
    grid-template-columns: minmax(240px, 1fr) minmax(320px, 600px) minmax(240px, 1fr);
    align-items: center;
    gap: 16px;
    height: 80px;
    padding: 0 8px;
  }
  .gauche {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
  }
  .pochette {
    position: relative;
    --rayon-pochette: 4px;
  }
  .agrandir {
    position: absolute;
    top: 4px;
    right: 4px;
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: rgb(0 0 0 / 0.7);
    opacity: 0;
    transition: opacity 0.15s;
  }
  .pochette:hover .agrandir {
    opacity: 1;
  }
  .infos {
    display: flex;
    flex-direction: column;
    min-width: 0;
    align-items: flex-start;
  }
  .titre,
  .artiste {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: left;
  }
  .titre {
    font-size: 14px;
    font-weight: 600;
  }
  .artiste {
    font-size: 12px;
    color: var(--texte-doux);
  }
  .titre:hover,
  .artiste:hover {
    text-decoration: underline;
    color: var(--texte);
  }
  .centre {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }
  .commandes {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .petit {
    position: relative;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    color: var(--texte-doux);
    transition: color 0.15s, transform 0.1s;
  }
  .petit:hover {
    color: var(--texte);
  }
  .petit.fort {
    color: var(--texte);
  }
  .petit.actif {
    color: var(--accent);
  }
  .petit.actif::after {
    content: "";
    position: absolute;
    bottom: -2px;
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--accent);
  }
  .petit:active {
    transform: scale(0.92);
  }
  .un {
    position: absolute;
    top: 3px;
    right: 1px;
    font-size: 9px;
    font-weight: 800;
    background: var(--fond);
    border-radius: 50%;
    width: 12px;
    height: 12px;
    display: grid;
    place-items: center;
  }
  .principal {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: var(--texte);
    color: #111;
    transition: transform 0.1s;
  }
  .principal:hover {
    transform: scale(1.06);
  }
  .progression {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
  }
  .temps {
    min-width: 40px;
    font-size: 12px;
    color: var(--texte-doux);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
  .droite {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
  }
  .volume {
    display: flex;
    width: 110px;
  }

  .barre {
    position: relative;
    height: 88px;
    padding: 0 18px;
    border-radius: var(--rayon);
    background: var(--fond-panneau);
    border: 1px solid var(--bord);
    box-shadow: var(--relief);
    overflow: hidden;
    transition: box-shadow 0.6s;
  }
  .barre.joue {
    box-shadow: var(--relief), 0 0 42px color-mix(in srgb, var(--accent) 22%, transparent);
  }
  .barre > div:not(.onde) {
    position: relative;
  }
  .onde {
    position: absolute;
    left: 14px;
    right: 14px;
    bottom: 0;
    height: 100%;
    opacity: 0.13;
    pointer-events: none;
  }
  .principal {
    width: 42px;
    height: 42px;
    background: linear-gradient(135deg, var(--accent-clair), var(--accent));
    box-shadow: 0 0 22px color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .morceau {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
    animation: arrivee 0.4s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  @keyframes arrivee {
    from {
      opacity: 0;
      transform: translateX(-14px);
    }
  }
  /* La note reste accessible dans le panneau : la place va au titre. */
  @media (max-width: 1400px) {
    .etoiles {
      display: none;
    }
  }
  @media (max-width: 1100px) {
    .barre {
      grid-template-columns: minmax(0, 1fr) minmax(260px, 1.2fr) auto;
      gap: 10px;
      padding: 0 10px;
    }
    .commandes {
      gap: 8px;
    }
    .droite {
      gap: 0;
    }
    .volume {
      width: 70px;
    }
  }
</style>
