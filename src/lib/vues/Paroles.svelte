<script lang="ts">
  import AnneauScore from "../composants/AnneauScore.svelte";
  import Icone from "../composants/Icone.svelte";
  import Pochette from "../composants/Pochette.svelte";
  import TexteParoles from "../composants/TexteParoles.svelte";
  import Vinyle from "../composants/Vinyle.svelte";
  import Visualiseur from "../composants/Visualiseur.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { retour } from "../navigation.svelte";
  import { duree } from "../outils";
  import { paroles } from "../paroles.svelte";
  import type { Candidat } from "../types";

  const p = $derived(lecteur.piste);
  let titre = $state("");
  let artiste = $state("");

  $effect(() => {
    titre = p?.titre ?? "";
    artiste = p?.artiste ?? "";
  });

  const origines = {
    enregistrees: "Enregistrées dans Sillon",
    "fichier-lrc": "Fichier .lrc à côté du morceau",
    integrees: "Intégrées au fichier audio",
  };

  function chercher(e?: SubmitEvent) {
    e?.preventDefault();
    if (p) paroles.chercher(p, titre, artiste);
  }

  function ecart(c: Candidat): string {
    if (c.ecart == null) return "durée inconnue";
    const s = Math.round(c.ecart);
    return s === 0 ? "même durée" : `${s > 0 ? "+" : "−"}${Math.abs(s)} s`;
  }
</script>

<div class="paroles" style:--teinte={p?.couleur ?? "#3a2f6b"}>
  <button class="fermer rond" aria-label="Fermer les paroles" onclick={retour}><Icone nom="fermer" /></button>

  {#if !p}
    <div class="message plein"><h2>Rien en cours de lecture</h2><p>Lance un titre pour voir ses paroles.</p></div>
  {:else}
    <aside class="piste">
      <div class="scene" class:joue={lecteur.enLecture}>
        <div class="disque"><Vinyle pochette={p.pochette} tourne={lecteur.enLecture} /></div>
        <div class="couverture"><Pochette chemin={p.pochette} couleur={p.couleur} alt={p.album} /></div>
      </div>
      <h1>{p.titre}</h1>
      <p class="artiste">{p.artiste} · {duree(p.duree)}</p>
      <div class="onde"><Visualiseur barres={40} miroir /></div>

      {#if paroles.paroles && !paroles.candidats}
        <p class="origine">
          {origines[paroles.paroles.origine]}{paroles.paroles.source ? ` · ${paroles.paroles.source}` : ""}
        </p>
        {#if paroles.paroles.synchronisees}
          <div class="decalage">
            <span>Synchro</span>
            <button class="puce" title="Paroles plus tôt" onclick={() => paroles.decaler(-0.5)}>−0,5 s</button>
            <strong>{paroles.decalage > 0 ? "+" : ""}{paroles.decalage.toFixed(1)} s</strong>
            <button class="puce" title="Paroles plus tard" onclick={() => paroles.decaler(0.5)}>+0,5 s</button>
          </div>
        {/if}
        <div class="actions">
          <button class="puce" onclick={() => chercher()}><Icone nom="recherche" taille={15} /> Chercher mieux</button>
          <button class="puce" onclick={() => paroles.exporter()}><Icone nom="telecharger" taille={15} /> Exporter .lrc</button>
          <button class="puce" onclick={() => paroles.integrer()}><Icone nom="integrer" taille={15} /> Intégrer au fichier</button>
          {#if paroles.paroles.origine === "enregistrees"}
            <button class="puce danger" onclick={() => paroles.oublier()}><Icone nom="poubelle" taille={15} /> Oublier</button>
          {/if}
        </div>
      {/if}
    </aside>

    <section class="texte">
      {#if paroles.chargement}
        <div class="message">Lecture des paroles…</div>
      {:else if paroles.recherche}
        <div class="message">
          <div class="rotation"><Icone nom="actualiser" taille={36} /></div>
          <p>Recherche et comparaison des durées…</p>
        </div>
      {:else if paroles.apercu?.instrumental || (paroles.affichees && (paroles.lignes.length || paroles.affichees.texte))}
        {#if paroles.apercu?.instrumental}
          <div class="message"><h2>♪ Morceau instrumental</h2></div>
        {:else}
          <TexteParoles />
        {/if}
      {:else}
        <div class="message">
          <h2>{paroles.candidats ? "Aucun résultat" : "Pas encore de paroles"}</h2>
          <p>
            {paroles.candidats
              ? "Corrige le titre ou l'artiste puis relance la recherche."
              : "Sillon peut les chercher en ligne et comparer leur durée à celle de ton morceau."}
          </p>
          <form onsubmit={chercher}>
            <input bind:value={titre} placeholder="Titre" aria-label="Titre" />
            <input bind:value={artiste} placeholder="Artiste" aria-label="Artiste" />
            <button class="bouton accent" type="submit" disabled={!titre.trim()}>
              <Icone nom="recherche" taille={18} /> Chercher les paroles
            </button>
          </form>
          <small>Les paroles choisies sont écrites dans le fichier audio. Seuls le titre et l'artiste sont envoyés à LRCLIB et lyrics.ovh, et seulement quand tu cliques.</small>
        </div>
      {/if}
    </section>

    {#if paroles.candidats}
      <aside class="resultats">
        <header>
          <h3>{paroles.candidats.length} résultat{paroles.candidats.length > 1 ? "s" : ""}</h3>
          <button class="puce" onclick={() => paroles.fermerRecherche()}>Fermer</button>
        </header>
        <form onsubmit={chercher}>
          <input bind:value={titre} placeholder="Titre" aria-label="Titre" />
          <input bind:value={artiste} placeholder="Artiste" aria-label="Artiste" />
          <button class="puce" type="submit">Relancer</button>
        </form>
        <div class="liste">
          {#each paroles.candidats as c, i (i)}
            <div class="candidat" class:choisi={paroles.apercu === c}>
              <button class="apercu" onclick={() => (paroles.apercu = c)}>
                <AnneauScore score={c.score} />
                <span class="infos">
                  <strong>{c.titre}</strong>
                  <span>{c.artiste}{c.album ? ` · ${c.album}` : ""}</span>
                  <span class="mesures">
                    {c.duree != null ? duree(c.duree) : "?"} ({ecart(c)})
                    {#if c.derniereLigne != null} · fin à {duree(c.derniereLigne)}{/if}
                  </span>
                  <span class="etiquettes">
                    <em class:sync={c.synchronisees}>{c.instrumental ? "Instrumental" : c.synchronisees ? "Synchronisées" : "Texte seul"}</em>
                    <em>{c.source}</em>
                  </span>
                </span>
              </button>
              {#if paroles.apercu === c && !c.instrumental}
                <button class="bouton accent utiliser" onclick={() => paroles.choisir(c)}>Télécharger et intégrer</button>
              {/if}
            </div>
          {/each}
        </div>
      </aside>
    {/if}
  {/if}
</div>

<style>
  .paroles {
    animation: voile 0.32s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
    position: absolute;
    inset: 0;
    z-index: 20;
    display: flex;
    gap: 32px;
    padding: 32px;
    overflow: hidden;
    border-radius: var(--rayon);
    background:
      radial-gradient(80% 70% at 15% 10%, color-mix(in srgb, var(--teinte) 80%, transparent), transparent 70%),
      radial-gradient(70% 80% at 90% 100%, color-mix(in srgb, var(--accent) 28%, transparent), transparent 70%),
      #0d0d13;
  }
  .fermer {
    position: absolute;
    top: 16px;
    right: 16px;
    z-index: 3;
  }
  .piste {
    width: clamp(200px, 24%, 300px);
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    min-height: 0;
    overflow-y: auto;
    scrollbar-width: none;
  }
  .scene {
    position: relative;
    width: 82%;
    margin-bottom: 20px;
    flex-shrink: 0;
  }
  .couverture {
    position: relative;
    --rayon-pochette: 12px;
  }
  .disque {
    position: absolute;
    width: 92%;
    top: 4%;
    right: 4%;
    transition: transform 0.7s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .joue .disque {
    transform: translateX(28%);
  }
  h1 {
    font-size: 24px;
    font-weight: 900;
    letter-spacing: -0.03em;
    overflow-wrap: anywhere;
  }
  .artiste {
    color: rgb(255 255 255 / 0.7);
    margin-top: 4px;
  }
  .onde {
    height: 44px;
    flex-shrink: 0;
    margin: 16px 0;
  }
  .origine,
  small {
    font-size: 12px;
    color: rgb(255 255 255 / 0.55);
  }
  .decalage {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin: 12px 0;
    font-size: 13px;
  }
  .decalage span {
    width: 100%;
  }
  .decalage .puce {
    padding: 6px 10px;
    white-space: nowrap;
  }
  .decalage strong {
    min-width: 46px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 8px;
  }
  .danger {
    color: #ff9b9b;
  }
  .texte {
    flex: 1;
    min-width: 0;
    min-height: 0;
  }
  .message {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    text-align: center;
    color: rgb(255 255 255 / 0.75);
  }
  .plein {
    flex: 1;
  }
  .message h2 {
    color: #fff;
    font-size: 32px;
    font-weight: 900;
    letter-spacing: -0.03em;
  }
  .message p {
    max-width: 420px;
    line-height: 1.5;
  }
  .message form {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    width: min(340px, 100%);
    margin: 8px 0;
  }
  input {
    width: 100%;
    min-width: 0;
    padding: 10px 14px;
    border-radius: 10px;
    border: 1px solid var(--bord);
    background: rgb(0 0 0 / 0.35);
    color: var(--texte);
    font: inherit;
    font-size: 14px;
    outline: none;
  }
  input:focus {
    border-color: var(--accent);
  }
  .rotation {
    animation: tourner 1s linear infinite;
  }
  .resultats {
    width: clamp(260px, 30%, 340px);
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    margin-top: 32px;
    padding: 14px;
    border-radius: 16px;
    background: rgb(0 0 0 / 0.38);
    border: 1px solid var(--bord);
  }
  .resultats header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .resultats form {
    display: grid;
    gap: 6px;
    justify-items: start;
  }
  .liste {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .candidat {
    flex-shrink: 0;
    border-radius: 12px;
    border: 1px solid transparent;
  }
  .candidat:hover {
    background: rgb(255 255 255 / 0.05);
  }
  .choisi {
    background: rgb(255 255 255 / 0.08);
    border-color: color-mix(in srgb, var(--accent) 55%, transparent);
  }
  .apercu {
    display: flex;
    gap: 12px;
    width: 100%;
    padding: 10px;
    text-align: left;
  }
  .infos {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
    font-size: 12px;
    color: rgb(255 255 255 / 0.65);
  }
  .infos strong {
    color: #fff;
    font-size: 14px;
  }
  .infos > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .mesures {
    font-variant-numeric: tabular-nums;
  }
  .etiquettes {
    display: flex;
    gap: 6px;
    margin-top: 3px;
  }
  em {
    font-style: normal;
    font-size: 11px;
    padding: 1px 8px;
    border-radius: 99px;
    background: rgb(255 255 255 / 0.1);
  }
  em.sync {
    background: color-mix(in srgb, var(--accent) 28%, transparent);
    color: #fff;
  }
  .utiliser {
    margin: 0 10px 10px;
    justify-content: center;
    width: calc(100% - 20px);
  }
  .resultats {
    animation: glisser 0.35s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  @keyframes voile {
    from {
      opacity: 0;
      transform: scale(1.025);
    }
  }
  @keyframes glisser {
    from {
      opacity: 0;
      transform: translateX(24px);
    }
  }
  @keyframes tourner {
    to {
      transform: rotate(360deg);
    }
  }
  @media (max-width: 1500px) {
    .paroles:has(.resultats) .piste {
      display: none;
    }
  }
  @media (max-width: 1100px) {
    .piste {
      display: none;
    }
  }
</style>
