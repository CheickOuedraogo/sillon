<script lang="ts">
  import { rebond } from "../animations";
  import { onMount, tick, untrack } from "svelte";
  import { bibliotheque } from "../bibliotheque.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { menuPistes, ouvrirMenu } from "../menu.svelte";
  import { aller } from "../navigation.svelte";
  import { cleAlbum, dateCourte, duree, organiser, selonLaFile, triSuivant } from "../outils";
  import type { CleTri, Piste, Tri } from "../types";
  import Egaliseur from "./Egaliseur.svelte";
  import Etoiles from "./Etoiles.svelte";
  import Icone from "./Icone.svelte";
  import Pochette from "./Pochette.svelte";

  let {
    pistes: toutes,
    source = "",
    pochettes = true,
    album = true,
    ajoute = false,
    numerosPiste = false,
    playlistId,
    filtre = "",
    tri = $bindable(null),
  }: {
    pistes: Piste[];
    source?: string;
    pochettes?: boolean;
    album?: boolean;
    ajoute?: boolean;
    numerosPiste?: boolean;
    playlistId?: number;
    filtre?: string;
    tri?: Tri | null;
  } = $props();

  // En aléatoire, la liste qui joue s'affiche dans l'ordre de lecture : on la
  // suit de haut en bas, sans ouvrir la file d'attente. Un tri choisi l'emporte.
  const melangee = $derived(lecteur.aleatoire && !tri && source !== "" && lecteur.source === source);
  const lignes = $derived.by(() => {
    const rangees = organiser(toutes, filtre, tri);
    return melangee ? selonLaFile(rangees, lecteur.file) : rangees;
  });
  const pistes = $derived(lignes.map((l) => l.p));
  // Réordonner n'a de sens que si la liste est affichée telle quelle.
  const ordonnable = $derived(playlistId != null && !tri && !filtre.trim() && !melangee);

  const HAUTEUR = 56;
  const MARGE = 12;

  let liste = $state<HTMLDivElement>();
  let debut = $state(0);
  let fin = $state(60);
  let selection = $state<Set<number>>(new Set());
  let ancre = $state<number | null>(null);
  let survolDepot = $state<number | null>(null);

  // La sélection repère des positions : elle n'a plus de sens si la liste change.
  const ordre = $derived(pistes.map((p) => p.id).join());
  $effect(() => {
    ordre;
    selection = new Set();
    ancre = null;
  });

  const visibles = $derived(pistes.slice(debut, fin).map((p, i) => ({ p, i: debut + i })));

  // Virtualisation : seules les lignes visibles sont rendues.
  onMount(() => {
    const defilement = liste?.closest(".defilement") as HTMLElement | null;
    if (!defilement || !liste) return;
    const calculer = () => {
      const haut = liste!.getBoundingClientRect().top - defilement.getBoundingClientRect().top;
      const visible = defilement.clientHeight;
      debut = Math.max(0, Math.floor(-haut / HAUTEUR) - MARGE);
      fin = Math.ceil((-haut + visible) / HAUTEUR) + MARGE;
    };
    calculer();
    defilement.addEventListener("scroll", calculer, { passive: true });
    const observateur = new ResizeObserver(calculer);
    observateur.observe(defilement);
    return () => {
      defilement.removeEventListener("scroll", calculer);
      observateur.disconnect();
    };
  });

  function cliquer(e: MouseEvent, i: number) {
    const s = new Set(e.ctrlKey || e.metaKey ? selection : []);
    if (e.shiftKey && ancre != null) {
      for (let k = Math.min(ancre, i); k <= Math.max(ancre, i); k++) s.add(k);
    } else if (s.has(i) && (e.ctrlKey || e.metaKey)) {
      s.delete(i);
    } else {
      s.add(i);
      ancre = i;
    }
    selection = s;
  }

  function lire(i: number) {
    // Dans une liste mélangée, on saute dans l'ordre affiché au lieu de remélanger.
    const place = melangee ? lecteur.file.indexOf(pistes[i].id) : -1;
    if (place >= 0) lecteur.allerA(place);
    else lecteur.lireListe(pistes, i, source);
  }

  // Un nouveau mélange remonte la liste, pour voir ce qui vient.
  $effect(() => {
    lecteur.melanges;
    if (!untrack(() => melangee)) return;
    const defilement = liste?.closest(".defilement");
    if (!defilement || !liste) return;
    const haut = liste.getBoundingClientRect().top - defilement.getBoundingClientRect().top;
    if (haut < 110) defilement.scrollBy({ top: haut - 110, behavior: "smooth" });
  });

  function selectionnees(i: number): Piste[] {
    if (!selection.has(i)) {
      selection = new Set([i]);
      return [pistes[i]];
    }
    return [...selection].sort((a, b) => a - b).map((k) => pistes[k]);
  }

  /** Positions d'origine (dans la playlist) des lignes sélectionnées. */
  const positions = () => [...selection].map((k) => lignes[k].origine);

  function menuContextuel(e: MouseEvent, i: number) {
    const choix = selectionnees(i);
    ouvrirMenu(e, menuPistes(choix, { playlistId, positions: positions() }));
  }

  async function atteindre(i: number, etendre: boolean) {
    if (i < 0 || i >= pistes.length) return;
    if (etendre && ancre != null) {
      const s = new Set<number>();
      for (let k = Math.min(ancre, i); k <= Math.max(ancre, i); k++) s.add(k);
      selection = s;
    } else {
      selection = new Set([i]);
      ancre = i;
    }
    // La ligne peut être hors de la partie rendue : on défile avant de la viser.
    const defilement = liste?.closest(".defilement");
    if (defilement && liste) {
      const haut = liste.getBoundingClientRect().top - defilement.getBoundingClientRect().top + i * HAUTEUR;
      const bas = haut + HAUTEUR;
      if (haut < 110) defilement.scrollTop += haut - 110;
      else if (bas > defilement.clientHeight) defilement.scrollTop += bas - defilement.clientHeight;
    }
    await tick();
    liste?.querySelector<HTMLElement>(`[data-ligne="${i}"]`)?.focus({ preventScroll: true });
  }

  function clavier(e: KeyboardEvent, i: number) {
    // Les boutons et étoiles de la ligne gardent leurs propres touches.
    if (e.target !== e.currentTarget) return;
    const ctrl = e.ctrlKey || e.metaKey;
    if (e.key === "Enter") lire(i);
    else if (e.key === "ArrowDown" && !ctrl) atteindre(i + 1, e.shiftKey);
    else if (e.key === "ArrowUp" && !ctrl) atteindre(i - 1, e.shiftKey);
    else if (ctrl && e.key === "a") selection = new Set(pistes.keys());
    else if (e.key === "Delete" && playlistId != null && selection.size) {
      bibliotheque.retirerDePlaylist(playlistId, positions());
    } else return;
    e.preventDefault();
    e.stopPropagation();
  }

  function changerTri(cle: CleTri) {
    tri = triSuivant(tri, cle);
  }

  // ---- Glisser-déposer -------------------------------------------------------

  function glisser(e: DragEvent, i: number) {
    const choix = selectionnees(i);
    e.dataTransfer!.effectAllowed = "copyMove";
    e.dataTransfer!.setData("application/x-sillon-pistes", JSON.stringify(choix.map((p) => p.id)));
    if (ordonnable) e.dataTransfer!.setData("application/x-sillon-position", String(i));
    const etiquette = document.createElement("div");
    etiquette.className = "etiquette-glisser";
    etiquette.textContent = choix.length > 1 ? `${choix.length} titres` : choix[0].titre;
    document.body.appendChild(etiquette);
    e.dataTransfer!.setDragImage(etiquette, 12, 12);
    setTimeout(() => etiquette.remove());
  }

  function survoler(e: DragEvent, i: number) {
    if (!ordonnable || !e.dataTransfer?.types.includes("application/x-sillon-position")) return;
    e.preventDefault();
    survolDepot = i;
  }

  function deposer(e: DragEvent, i: number) {
    survolDepot = null;
    const position = e.dataTransfer?.getData("application/x-sillon-position");
    const de = Number(position);
    if (playlistId == null || !ordonnable || !position || de === i) return;
    e.preventDefault();
    const ids = pistes.map((p) => p.id);
    const [id] = ids.splice(de, 1);
    ids.splice(i, 0, id);
    bibliotheque.definirPistes(playlistId, ids);
    selection = new Set([i]);
  }
</script>

{#snippet colonne(cle: CleTri, libelle: string)}
  <button class="tri" class:actif={tri?.cle === cle} title="Trier par {libelle.toLowerCase()}" onclick={() => changerTri(cle)}>
    {libelle}
    {#if tri?.cle === cle}<span class="sens" class:bas={tri.inverse}><Icone nom="haut" taille={14} /></span>{/if}
  </button>
{/snippet}

<div class="liste" class:sans-album={!album} class:avec-ajoute={ajoute} role="grid" aria-rowcount={pistes.length}>
  <div class="entete ligne" role="row">
    <span class="num" title={melangee ? "Ordre de lecture aléatoire" : undefined}>
      {#if melangee}<Icone nom="aleatoire" taille={14} />{:else}#{/if}
    </span>
    <span class="titres">{@render colonne("titre", "Titre")}{@render colonne("artiste", "Artiste")}</span>
    {#if album}<span class="col-album">{@render colonne("album", "Album")}</span>{/if}
    {#if ajoute}<span class="col-ajoute">{@render colonne("ajout", "Ajouté le")}</span>{/if}
    <span class="col-note">{@render colonne("note", "Note")}</span>
    <span class="col-duree">{@render colonne("duree", "Durée")}</span>
  </div>

  <div bind:this={liste} class="corps" style:height="{pistes.length * HAUTEUR}px">
    {#each visibles as { p, i } (`${p.id}-${i}`)}
      {@const courante = lecteur.pisteId === p.id}
      <div
        class="ligne piste"
        class:selectionnee={selection.has(i)}
        class:courante
        class:depot={survolDepot === i}
        style:top="{i * HAUTEUR}px"
        data-ligne={i}
        role="row"
        tabindex="0"
        aria-selected={selection.has(i)}
        draggable="true"
        onclick={(e) => cliquer(e, i)}
        ondblclick={() => lire(i)}
        onkeydown={(e) => clavier(e, i)}
        oncontextmenu={(e) => menuContextuel(e, i)}
        ondragstart={(e) => glisser(e, i)}
        ondragover={(e) => survoler(e, i)}
        ondragleave={() => (survolDepot = null)}
        ondrop={(e) => deposer(e, i)}
      >
        <span class="num">
          {#if courante && lecteur.enLecture}
            <Egaliseur />
          {:else}
            <span class="chiffre">{numerosPiste && !melangee ? (p.numero ?? "–") : i + 1}</span>
          {/if}
          <button
            class="lire"
            aria-label={courante && lecteur.enLecture ? "Pause" : `Lire ${p.titre}`}
            onclick={(e) => (e.stopPropagation(), courante ? lecteur.basculer() : lire(i))}
          >
            <Icone nom={courante && lecteur.enLecture ? "pause" : "lecture"} taille={16} />
          </button>
        </span>
        <span class="titre">
          {#if pochettes}<Pochette chemin={p.pochette} couleur={p.couleur} taille="40px" />{/if}
          <span class="textes">
            <span class="nom">{p.titre}</span>
            <button class="lien artiste" onclick={(e) => (e.stopPropagation(), aller({ type: "artiste", nom: p.artiste }))}>
              {p.artiste}
            </button>
          </span>
        </span>
        {#if album}
          <span class="col-album">
            <button class="lien" onclick={(e) => (e.stopPropagation(), aller({ type: "album", cle: cleAlbum(p) }))}>
              {p.album}
            </button>
          </span>
        {/if}
        {#if ajoute}<span class="col-ajoute">{dateCourte(p.ajouteLe)}</span>{/if}
        <span class="col-note">
          <Etoiles
            note={p.note}
            taille={14}
            libelle="Note de {p.titre}"
            onchange={(n) => bibliotheque.noter(selection.has(i) ? [...selection].map((k) => pistes[k].id) : [p.id], n)}
          />
        </span>
        <span class="col-duree">
          <button use:rebond
            class="coeur"
            class:actif={p.favori}
            aria-label={p.favori ? "Retirer des titres likés" : "Ajouter aux titres likés"}
            onclick={(e) => (e.stopPropagation(), bibliotheque.basculerFavori(p.id))}
          >
            <Icone nom={p.favori ? "coeur" : "coeurVide"} taille={16} />
          </button>
          <span class="temps">{duree(p.duree)}</span>
          <button class="options" aria-label="Plus d'options" onclick={(e) => menuContextuel(e, i)}>
            <Icone nom="plus3" taille={16} />
          </button>
        </span>
      </div>
    {/each}
  </div>
  {#if filtre.trim() && !pistes.length}
    <p class="aucun">Aucun titre ne correspond à « {filtre.trim()} ».</p>
  {/if}
</div>

<style>
  .liste {
    --colonnes: 48px minmax(180px, 4fr) minmax(100px, 3fr) 90px 128px;
    padding: 0 8px;
  }
  .liste.sans-album {
    --colonnes: 48px minmax(180px, 1fr) 90px 128px;
  }
  .liste.avec-ajoute {
    --colonnes: 48px minmax(180px, 4fr) minmax(100px, 3fr) 100px 90px 128px;
  }
  .ligne {
    display: grid;
    grid-template-columns: var(--colonnes);
    align-items: center;
    gap: 16px;
    padding: 0 16px;
    height: 56px;
    border-radius: 6px;
    color: var(--texte-doux);
    font-size: 14px;
  }
  .entete {
    height: 36px;
    position: sticky;
    top: 64px;
    z-index: 2;
    margin-bottom: 8px;
    border-bottom: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 0;
    background: var(--fond-entete);
    font-size: 12px;
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }
  .titres {
    display: flex;
    gap: 18px;
  }
  .tri {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    letter-spacing: inherit;
    text-transform: inherit;
    white-space: nowrap;
  }
  .tri:hover {
    color: var(--texte);
  }
  .tri.actif {
    color: var(--accent);
  }
  .sens {
    display: grid;
  }
  .sens.bas {
    transform: rotate(180deg);
  }
  .aucun {
    padding: 24px 16px;
    color: var(--texte-doux);
  }
  .corps {
    position: relative;
  }
  .piste {
    position: absolute;
    left: 0;
    right: 0;
    user-select: none;
    outline: none;
  }
  .piste:hover,
  .piste:focus-visible {
    background: rgb(255 255 255 / 0.07);
  }
  .piste.selectionnee {
    background: rgb(255 255 255 / 0.14);
  }
  .piste.depot {
    box-shadow: inset 0 2px 0 var(--accent);
  }
  .num {
    position: relative;
    display: grid;
    place-items: center;
    width: 24px;
    justify-self: end;
    font-variant-numeric: tabular-nums;
    font-size: 15px;
  }
  .lire {
    position: absolute;
    inset: -4px;
    display: none;
    place-items: center;
    color: var(--texte);
  }
  .piste:hover .lire {
    display: grid;
  }
  .piste:hover .chiffre,
  .piste:hover :global(.egaliseur) {
    visibility: hidden;
  }
  .titre {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
    --rayon-pochette: 4px;
  }
  .textes {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .nom {
    color: var(--texte);
    font-size: 15px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .courante .nom,
  .courante .chiffre {
    color: var(--accent);
  }
  .lien {
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 100%;
  }
  .lien:hover {
    color: var(--texte);
    text-decoration: underline;
  }
  .artiste {
    font-size: 13px;
  }
  .col-album,
  .col-ajoute {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .col-duree {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 12px;
    font-variant-numeric: tabular-nums;
  }
  .coeur,
  .options {
    display: grid;
    place-items: center;
    visibility: hidden;
  }
  .coeur.actif {
    visibility: visible;
    color: var(--accent);
  }
  .piste:hover .coeur,
  .piste:hover .options {
    visibility: visible;
  }
  .coeur:hover,
  .options:hover {
    color: var(--texte);
  }
  .coeur.actif:hover {
    color: var(--accent);
  }
  @media (max-width: 1000px) {
    .liste,
    .liste.avec-ajoute {
      --colonnes: 32px minmax(140px, 1fr) 84px 112px;
    }
    .col-album,
    .col-ajoute {
      display: none;
    }
  }
</style>
