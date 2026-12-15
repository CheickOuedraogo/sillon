<script lang="ts">
  import { rebond } from "../animations";
  import { bibliotheque } from "../bibliotheque.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { menuPistes, ouvrirMenu } from "../menu.svelte";
  import { aller } from "../navigation.svelte";
  import { cleAlbum, duree } from "../outils";
  import { ui } from "../ui.svelte";
  import Etoiles from "./Etoiles.svelte";
  import Icone from "./Icone.svelte";
  import Pochette from "./Pochette.svelte";

  let onglet = $state<"cours" | "file">("cours");
  let survol = $state<number | null>(null);

  const p = $derived(lecteur.piste);
  const suite = $derived(lecteur.aSuivre.slice(0, 100));

  function glisser(e: DragEvent, indexFile: number) {
    e.dataTransfer!.effectAllowed = "move";
    e.dataTransfer!.setData("application/x-sillon-file", String(indexFile));
  }

  function deposer(e: DragEvent, indexFile: number) {
    survol = null;
    const de = Number(e.dataTransfer?.getData("application/x-sillon-file"));
    if (Number.isNaN(de)) return;
    e.preventDefault();
    lecteur.deplacerDansLaFile(de, indexFile);
  }
</script>

<aside style:--teinte={p?.couleur ?? "#3a3a48"}>
  <header>
    <div class="onglets">
      <button class:actif={onglet === "cours"} onclick={() => (onglet = "cours")}>En cours</button>
      <button class:actif={onglet === "file"} onclick={() => (onglet = "file")}>File d'attente</button>
    </div>
    <button class="fermer" aria-label="Fermer le panneau" onclick={() => (ui.panneauFile = false)}>
      <Icone nom="fermer" taille={18} />
    </button>
  </header>

  <div class="contenu">
    {#if !p}
      <div class="vide">
        <Icone nom="note" taille={40} />
        <p>Rien en cours de lecture</p>
        <span>Lance un titre pour le voir ici.</span>
      </div>
    {:else if onglet === "cours"}
      <div class="grande">
        <Pochette chemin={p.pochette} couleur={p.couleur} alt={p.album} />
      </div>
      <div class="entete-piste">
        <div class="textes">
          <button class="titre" onclick={() => aller({ type: "album", cle: cleAlbum(p) })}>{p.titre}</button>
          <button class="artiste" onclick={() => aller({ type: "artiste", nom: p.artiste })}>{p.artiste}</button>
        </div>
        <button use:rebond class="coeur" class:actif={p.favori} aria-label="Titre liké" onclick={() => bibliotheque.basculerFavori(p.id)}>
          <Icone nom={p.favori ? "coeur" : "coeurVide"} taille={22} />
        </button>
      </div>
      <div class="note">
        <Etoiles note={p.note} taille={24} onchange={(n) => bibliotheque.noter([p.id], n)} />
      </div>
      <dl class="details">
        <div><dt>Album</dt><dd>{p.album}</dd></div>
        {#if p.annee}<div><dt>Année</dt><dd>{p.annee}</dd></div>{/if}
        {#if p.genre}<div><dt>Genre</dt><dd>{p.genre}</dd></div>{/if}
        <div><dt>Écoutes</dt><dd>{p.lectures}</dd></div>
      </dl>
      {#if suite.length}
        <div class="carte-suivante">
          <div class="sous-titre">
            <span>À suivre</span>
            <button onclick={() => (onglet = "file")}>Ouvrir la file</button>
          </div>
          <button class="ligne" onclick={() => lecteur.allerA(lecteur.index + 1)}>
            <Pochette chemin={suite[0].pochette} couleur={suite[0].couleur} taille="44px" />
            <span class="textes">
              <span class="nom">{suite[0].titre}</span>
              <span class="detail">{suite[0].artiste}</span>
            </span>
          </button>
        </div>
      {/if}
    {:else}
      <h3>En cours</h3>
      <div class="ligne courante">
        <Pochette chemin={p.pochette} couleur={p.couleur} taille="44px" />
        <span class="textes">
          <span class="nom">{p.titre}</span>
          <span class="detail">{p.artiste}</span>
        </span>
      </div>
      {#if suite.length}
        <div class="sous-titre">
          <h3>{lecteur.source ? `Ensuite : ${lecteur.source}` : "Ensuite"}</h3>
          <span class="liens">
            <button title="Enregistrer la file comme playlist" onclick={() => lecteur.enregistrerLaFile()}>Enregistrer</button>
            <button onclick={() => lecteur.viderLaSuite()}>Vider</button>
          </span>
        </div>
        {#each suite as s, k (`${s.id}-${k}`)}
          {@const indexFile = lecteur.index + 1 + k}
          <div
            class="ligne"
            class:survol={survol === indexFile}
            role="button"
            tabindex="0"
            draggable="true"
            ondblclick={() => lecteur.allerA(indexFile)}
            onkeydown={(e) => e.key === "Enter" && lecteur.allerA(indexFile)}
            oncontextmenu={(e) => ouvrirMenu(e, menuPistes([s], { indexFile }))}
            ondragstart={(e) => glisser(e, indexFile)}
            ondragover={(e) => (e.preventDefault(), (survol = indexFile))}
            ondragleave={() => (survol = null)}
            ondrop={(e) => deposer(e, indexFile)}
          >
            <Pochette chemin={s.pochette} couleur={s.couleur} taille="44px" />
            <span class="textes">
              <span class="nom">{s.titre}</span>
              <span class="detail">{s.artiste}</span>
            </span>
            <span class="duree">{duree(s.duree)}</span>
          </div>
        {/each}
        {#if lecteur.aSuivre.length > suite.length}
          <p class="reste">et {lecteur.aSuivre.length - suite.length} autres titres</p>
        {/if}
      {:else}
        <p class="reste">La file est vide après ce titre.</p>
      {/if}
    {/if}
  </div>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-radius: var(--rayon);
    background:
      linear-gradient(180deg, color-mix(in srgb, var(--teinte) 45%, transparent) 0, transparent 420px),
      var(--fond-panneau);
    transition: background 0.6s;
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 12px 8px 16px;
  }
  .onglets {
    display: flex;
    gap: 4px;
  }
  .onglets button {
    padding: 6px 12px;
    border-radius: 999px;
    font-size: 13px;
    font-weight: 700;
    color: var(--texte-doux);
  }
  .onglets button.actif {
    background: rgb(255 255 255 / 0.12);
    color: var(--texte);
  }
  .fermer {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 50%;
    color: var(--texte-doux);
  }
  .fermer:hover {
    background: rgb(255 255 255 / 0.08);
    color: var(--texte);
  }
  .contenu {
    flex: 1;
    overflow-y: auto;
    padding: 4px 16px 16px;
  }
  .vide {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding-top: 80px;
    color: var(--texte-doux);
    text-align: center;
  }
  .vide p {
    color: var(--texte);
    font-weight: 700;
  }
  .grande {
    --rayon-pochette: 8px;
    margin-bottom: 16px;
  }
  .entete-piste {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 16px;
  }
  .entete-piste .textes {
    flex: 1;
    min-width: 0;
  }
  .titre {
    display: block;
    max-width: 100%;
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.02em;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .artiste {
    display: block;
    color: var(--texte-doux);
    text-align: left;
  }
  .titre:hover,
  .artiste:hover {
    text-decoration: underline;
  }
  .coeur {
    color: var(--texte-doux);
  }
  .coeur.actif {
    color: var(--accent);
  }
  .note {
    margin-bottom: 14px;
  }
  .details {
    display: grid;
    gap: 8px;
    padding: 16px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.05);
    font-size: 14px;
    margin-bottom: 16px;
  }
  .details div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
  }
  dt {
    color: var(--texte-doux);
  }
  dd {
    text-align: right;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .carte-suivante {
    padding: 12px;
    border-radius: 8px;
    background: rgb(255 255 255 / 0.05);
  }
  .sous-titre {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 12px 0 8px;
    font-weight: 700;
  }
  .carte-suivante .sous-titre {
    margin-top: 0;
  }
  .liens {
    display: flex;
    gap: 12px;
    margin-left: 12px;
  }
  .sous-titre button {
    font-size: 13px;
    color: var(--texte-doux);
  }
  .sous-titre button:hover {
    color: var(--texte);
    text-decoration: underline;
  }
  h3 {
    font-size: 15px;
    margin: 8px 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 6px;
    border-radius: 6px;
    text-align: left;
    --rayon-pochette: 4px;
  }
  .ligne:hover {
    background: rgb(255 255 255 / 0.07);
  }
  .ligne.survol {
    box-shadow: inset 0 2px 0 var(--accent);
  }
  .ligne.courante .nom {
    color: var(--accent);
  }
  .ligne .textes {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .nom,
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .nom {
    font-size: 14px;
  }
  .detail,
  .duree {
    font-size: 13px;
    color: var(--texte-doux);
  }
  .reste {
    margin-top: 12px;
    font-size: 13px;
    color: var(--texte-doux);
    text-align: center;
  }

  aside {
    border: 1px solid var(--bord);
    box-shadow: var(--relief);
  }
  .grande {
    filter: drop-shadow(0 18px 32px color-mix(in srgb, var(--teinte) 70%, transparent));
  }
  aside {
    animation: depuis-la-droite 0.32s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  .grande,
  .details,
  .carte-suivante {
    animation: monter 0.35s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  @keyframes depuis-la-droite {
    from {
      opacity: 0;
      transform: translateX(24px);
    }
  }
  @keyframes monter {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }
</style>
