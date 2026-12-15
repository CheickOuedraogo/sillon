<script lang="ts">
  // Égaliseur à 10 bandes, fondu enchaîné, volume homogène et lecture continue.
  import { FONDU_MAX, FREQUENCES, GAIN_MAX, PRESELECTIONS, preselectionActuelle, reglages } from "../reglages.svelte";
  import Curseur from "./Curseur.svelte";
  import Interrupteur from "./Interrupteur.svelte";

  const LARGEUR = 500;
  const HAUTEUR = 160;

  const choisie = $derived(preselectionActuelle());
  const x = (i: number) => ((i + 0.5) / FREQUENCES.length) * LARGEUR;
  const y = (gain: number) => HAUTEUR / 2 - (gain / GAIN_MAX) * (HAUTEUR / 2 - 8);

  // Courbe lisse passant par chaque bande.
  const courbe = $derived.by(() => {
    const g = reglages.gains;
    let d = `M0 ${y(g[0])} L${x(0)} ${y(g[0])}`;
    for (let i = 1; i < g.length; i++) {
      const milieu = (x(i - 1) + x(i)) / 2;
      d += ` C${milieu} ${y(g[i - 1])} ${milieu} ${y(g[i])} ${x(i)} ${y(g[i])}`;
    }
    return `${d} L${LARGEUR} ${y(g[g.length - 1])}`;
  });

  function choisir(gains: number[]) {
    reglages.gains = [...gains];
    reglages.egaliseurActif = true;
  }

  function regler(i: number, gain: number) {
    reglages.gains[i] = Math.max(-GAIN_MAX, Math.min(GAIN_MAX, Math.round(gain)));
    reglages.egaliseurActif = true;
  }

  function glisser(e: PointerEvent & { currentTarget: HTMLElement }, i: number) {
    if (e.type === "pointerdown") {
      if (e.button !== 0) return;
      e.currentTarget.setPointerCapture(e.pointerId);
    } else if (!e.currentTarget.hasPointerCapture(e.pointerId)) return;
    const r = e.currentTarget.getBoundingClientRect();
    regler(i, (1 - ((e.clientY - r.top - 8) / (r.height - 16)) * 2) * GAIN_MAX);
  }

  function clavier(e: KeyboardEvent, i: number) {
    const pas = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1 }[e.key];
    if (!pas) return;
    e.preventDefault();
    e.stopPropagation();
    regler(i, reglages.gains[i] + pas);
  }

  const texteGain = (g: number) => (g > 0 ? `+${g}` : String(g));
</script>

<div class="son">
  <Interrupteur libelle="Égaliseur" detail="Ajuste le son à ton casque ou à tes enceintes." bind:actif={reglages.egaliseurActif} />

  <div class="preselections">
    {#each Object.entries(PRESELECTIONS) as [nom, gains] (nom)}
      <button class="puce" class:actif={choisie === nom} onclick={() => choisir(gains)}>{nom}</button>
    {/each}
  </div>

  <div class="egaliseur" class:coupe={!reglages.egaliseurActif}>
    <div class="scene">
      <svg viewBox="0 0 {LARGEUR} {HAUTEUR}" preserveAspectRatio="none" aria-hidden="true">
        <line x1="0" x2={LARGEUR} y1={HAUTEUR / 2} y2={HAUTEUR / 2} />
        <path class="aire" d="{courbe} L{LARGEUR} {HAUTEUR / 2} L0 {HAUTEUR / 2} Z" />
        <path class="trait" d={courbe} />
      </svg>
      <div class="bandes">
        {#each FREQUENCES as f, i (f)}
          {@const gain = reglages.gains[i]}
          <div
            class="bande"
            role="slider"
            tabindex="0"
            aria-orientation="vertical"
            aria-label="{f} hertz"
            aria-valuemin={-GAIN_MAX}
            aria-valuemax={GAIN_MAX}
            aria-valuenow={gain}
            aria-valuetext="{texteGain(gain)} décibels"
            title="Double-clic pour remettre à zéro"
            onpointerdown={(e) => glisser(e, i)}
            onpointermove={(e) => glisser(e, i)}
            ondblclick={() => regler(i, 0)}
            onkeydown={(e) => clavier(e, i)}
            onwheel={(e) => (e.preventDefault(), regler(i, gain - Math.sign(e.deltaY)))}
          >
            <span class="poignee" style:top="{(y(gain) / HAUTEUR) * 100}%"></span>
          </div>
        {/each}
      </div>
    </div>
    <div class="legende">
      {#each FREQUENCES as f, i (f)}
        <span><strong>{texteGain(reglages.gains[i])}</strong>{f}</span>
      {/each}
    </div>
  </div>

  <hr />

  <div class="fondu">
    <div class="textes">
      <span class="libelle">Fondu enchaîné</span>
      <span class="detail">
        {reglages.fondu ? `Les titres se mélangent pendant ${reglages.fondu} s.` : "Désactivé : les titres s'enchaînent directement."}
      </span>
    </div>
    <div class="curseur">
      <Curseur valeur={reglages.fondu} max={FONDU_MAX} pas={1} libelle="Durée du fondu en secondes" onchange={(v) => (reglages.fondu = Math.round(v))} />
      <span>{reglages.fondu} s</span>
    </div>
  </div>

  <Interrupteur
    libelle="Volume homogène"
    detail="Évite les sauts de volume entre les titres, grâce au ReplayGain ou à une mesure rapide."
    bind:actif={reglages.normaliser}
  />
  <Interrupteur
    libelle="Lecture continue"
    detail="Quand la file est finie, enchaîne avec des titres proches."
    bind:actif={reglages.lectureContinue}
  />
  <Interrupteur
    libelle="Aléatoire : favoriser les mieux notés"
    detail="Les titres bien notés ou likés passent plus souvent devant."
    bind:actif={reglages.melangePondere}
  />
  <Interrupteur
    libelle="Aléatoire : varier les artistes"
    detail="Évite deux titres de suite du même artiste ou du même album."
    bind:actif={reglages.melangeEspace}
  />
  <Interrupteur
    libelle="Aléatoire : album par album"
    detail="Mélange les albums, mais écoute chacun dans l'ordre."
    bind:actif={reglages.melangeAlbums}
  />
</div>

<style>
  .son {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .preselections {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .puce {
    padding: 6px 12px;
  }
  .puce.actif {
    background: var(--accent);
    color: #111;
  }
  .egaliseur {
    padding: 14px 12px 12px;
    border-radius: 14px;
    background: rgb(0 0 0 / 0.28);
    border: 1px solid var(--bord);
    transition: opacity 0.2s;
  }
  .egaliseur.coupe {
    opacity: 0.45;
  }
  .scene {
    position: relative;
    height: 160px;
  }
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  line {
    stroke: rgb(255 255 255 / 0.14);
    vector-effect: non-scaling-stroke;
  }
  .aire {
    fill: color-mix(in srgb, var(--accent) 20%, transparent);
  }
  .trait {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    vector-effect: non-scaling-stroke;
  }
  .bandes {
    position: absolute;
    inset: 0;
    display: grid;
    grid-template-columns: repeat(10, 1fr);
  }
  .bande {
    position: relative;
    cursor: ns-resize;
    touch-action: none;
    border-radius: 8px;
  }
  .bande::before {
    content: "";
    position: absolute;
    left: 50%;
    top: 8px;
    bottom: 8px;
    width: 2px;
    margin-left: -1px;
    border-radius: 1px;
    background: rgb(255 255 255 / 0.08);
  }
  .bande:hover::before {
    background: rgb(255 255 255 / 0.2);
  }
  .poignee {
    position: absolute;
    left: 50%;
    width: 14px;
    height: 14px;
    margin: -7px 0 0 -7px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 55%, transparent), 0 2px 6px rgb(0 0 0 / 0.5);
  }
  .legende {
    display: grid;
    grid-template-columns: repeat(10, 1fr);
    margin-top: 8px;
    font-size: 12px;
    color: var(--texte-doux);
    font-variant-numeric: tabular-nums;
  }
  .legende span {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
  }
  .legende strong {
    color: var(--texte);
  }
  hr {
    border: none;
    border-top: 1px solid rgb(255 255 255 / 0.07);
  }
  .fondu {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
  }
  .textes {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .libelle {
    font-size: 15px;
    font-weight: 600;
  }
  .detail {
    font-size: 13px;
    color: var(--texte-doux);
  }
  .curseur {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 180px;
    flex-shrink: 0;
  }
  .curseur span {
    min-width: 32px;
    font-size: 13px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
</style>
