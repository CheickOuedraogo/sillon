<script lang="ts">
  // Curseur horizontal (progression, volume) : clic, glisser, molette et clavier.
  let {
    valeur,
    max = 1,
    pas = 0.05,
    libelle,
    onchange,
    onapercu,
  }: {
    valeur: number;
    max?: number;
    pas?: number;
    libelle: string;
    onchange: (v: number) => void;
    onapercu?: (v: number | null) => void;
  } = $props();

  let piste = $state<HTMLDivElement>();
  let glisse = $state<number | null>(null);

  const affichee = $derived(glisse ?? valeur);
  const pourcentage = $derived(max > 0 ? Math.min(100, Math.max(0, (affichee / max) * 100)) : 0);

  function valeurDepuis(e: PointerEvent): number {
    const r = piste!.getBoundingClientRect();
    return Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) * max;
  }

  function appuyer(e: PointerEvent) {
    if (e.button !== 0) return;
    piste!.setPointerCapture(e.pointerId);
    glisse = valeurDepuis(e);
    onapercu?.(glisse);
  }

  function deplacer(e: PointerEvent) {
    if (glisse == null) return;
    glisse = valeurDepuis(e);
    onapercu?.(glisse);
  }

  function relacher() {
    if (glisse == null) return;
    onchange(glisse);
    glisse = null;
    onapercu?.(null);
  }

  function clavier(e: KeyboardEvent) {
    const delta = e.key === "ArrowRight" || e.key === "ArrowUp" ? pas : e.key === "ArrowLeft" || e.key === "ArrowDown" ? -pas : 0;
    if (!delta) return;
    e.preventDefault();
    e.stopPropagation();
    onchange(Math.min(max, Math.max(0, valeur + delta)));
  }
</script>

<div
  bind:this={piste}
  class="curseur"
  class:actif={glisse != null}
  role="slider"
  tabindex="0"
  aria-label={libelle}
  aria-valuemin={0}
  aria-valuemax={max}
  aria-valuenow={affichee}
  onpointerdown={appuyer}
  onpointermove={deplacer}
  onpointerup={relacher}
  onpointercancel={relacher}
  onkeydown={clavier}
  onwheel={(e) => (e.preventDefault(), onchange(Math.min(max, Math.max(0, valeur - Math.sign(e.deltaY) * pas))))}
>
  <div class="rail">
    <div class="rempli" style:width="{pourcentage}%"></div>
  </div>
  <div class="poignee" style:left="{pourcentage}%"></div>
</div>

<style>
  .curseur {
    position: relative;
    flex: 1;
    height: 16px;
    display: flex;
    align-items: center;
    cursor: pointer;
    touch-action: none;
    outline: none;
  }
  .rail {
    width: 100%;
    height: 4px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.25);
    overflow: hidden;
  }
  .rempli {
    height: 100%;
    background: var(--texte);
    border-radius: 2px;
  }
  .curseur:hover .rempli,
  .curseur:focus-visible .rempli,
  .actif .rempli {
    background: var(--accent);
  }
  .poignee {
    position: absolute;
    width: 12px;
    height: 12px;
    margin-left: -6px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 2px 4px rgb(0 0 0 / 0.5);
    opacity: 0;
    pointer-events: none;
  }
  .curseur:hover .poignee,
  .curseur:focus-visible .poignee,
  .actif .poignee {
    opacity: 1;
  }
</style>
