<script lang="ts">
  import { rebond } from "../animations";
  import { onMount } from "svelte";
  import { bibliotheque } from "../bibliotheque.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { menuPistes, ouvrirMenu } from "../menu.svelte";
  import { aller } from "../navigation.svelte";
  import { cleAlbum, dateCourte, duree } from "../outils";
  import type { Piste } from "../types";
  import Egaliseur from "./Egaliseur.svelte";
  import Etoiles from "./Etoiles.svelte";
  import Icone from "./Icone.svelte";
  import Pochette from "./Pochette.svelte";

  let {
    pistes,
    source = "",
    pochettes = true,
    album = true,
    ajoute = false,
    numerosPiste = false,
    playlistId,
  }: {
    pistes: Piste[];
    source?: string;
    pochettes?: boolean;
    album?: boolean;
    ajoute?: boolean;
    numerosPiste?: boolean;
    playlistId?: number;
  } = $props();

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
    lecteur.lireListe(pistes, i, source);
  }

  function selectionnees(i: number): Piste[] {
    if (!selection.has(i)) {
      selection = new Set([i]);
      return [pistes[i]];
    }
    return [...selection].sort((a, b) => a - b).map((k) => pistes[k]);
  }

  function menuContextuel(e: MouseEvent, i: number) {
    const choix = selectionnees(i);
    ouvrirMenu(e, menuPistes(choix, choix.length === 1 ? { playlistId, position: i } : {}));
  }

  function clavier(e: KeyboardEvent, i: number) {
    if (e.key === "Enter") lire(i);
  }

  // ---- Glisser-déposer -------------------------------------------------------

  function glisser(e: DragEvent, i: number) {
    const choix = selectionnees(i);
    e.dataTransfer!.effectAllowed = "copyMove";
    e.dataTransfer!.setData("application/x-sillon-pistes", JSON.stringify(choix.map((p) => p.id)));
    if (playlistId != null) e.dataTransfer!.setData("application/x-sillon-position", String(i));
    const etiquette = document.createElement("div");
    etiquette.className = "etiquette-glisser";
    etiquette.textContent = choix.length > 1 ? `${choix.length} titres` : choix[0].titre;
    document.body.appendChild(etiquette);
    e.dataTransfer!.setDragImage(etiquette, 12, 12);
    setTimeout(() => etiquette.remove());
  }

  function survoler(e: DragEvent, i: number) {
    if (playlistId == null || !e.dataTransfer?.types.includes("application/x-sillon-position")) return;
    e.preventDefault();
    survolDepot = i;
  }

  function deposer(e: DragEvent, i: number) {
    survolDepot = null;
    const de = Number(e.dataTransfer?.getData("application/x-sillon-position"));
    if (playlistId == null || Number.isNaN(de) || de === i) return;
    e.preventDefault();
    const ids = pistes.map((p) => p.id);
    const [id] = ids.splice(de, 1);
    ids.splice(i, 0, id);
    bibliotheque.definirPistes(playlistId, ids);
    selection = new Set([i]);
  }
</script>

<div class="liste" class:sans-album={!album} class:avec-ajoute={ajoute} role="grid" aria-rowcount={pistes.length}>
  <div class="entete ligne" role="row">
    <span class="num">#</span>
    <span>Titre</span>
    {#if album}<span class="col-album">Album</span>{/if}
    {#if ajoute}<span class="col-ajoute">Ajouté le</span>{/if}
    <span class="col-note">Note</span>
    <span class="col-duree"><Icone nom="horloge" taille={16} /></span>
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
            <span class="chiffre">{numerosPiste ? (p.numero ?? "–") : i + 1}</span>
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
      --colonnes: 48px minmax(160px, 1fr) 90px 128px;
    }
    .col-album,
    .col-ajoute {
      display: none;
    }
  }
</style>
