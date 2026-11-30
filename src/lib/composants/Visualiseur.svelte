<script lang="ts">
  // Spectre en temps réel, dessiné sur un canvas à partir des niveaux du moteur audio.
  import { onMount } from "svelte";
  import { lecteur } from "../lecteur.svelte";
  import { spectre } from "../spectre";

  let { barres = 48, miroir = false }: { barres?: number; miroir?: boolean } = $props();
  let canvas = $state<HTMLCanvasElement>();

  onMount(() => {
    const c = canvas!;
    const ctx = c.getContext("2d")!;
    const affiches = new Array<number>(barres).fill(0);
    let animation = 0;
    let couleur = "";
    let image = 0;

    const dessiner = () => {
      animation = requestAnimationFrame(dessiner);
      const ratio = window.devicePixelRatio || 1;
      const l = Math.round(c.clientWidth * ratio);
      const h = Math.round(c.clientHeight * ratio);
      if (!l || !h) return;
      const redimensionne = c.width !== l || c.height !== h;
      // En pause et barres retombées : rien à redessiner.
      if (!redimensionne && !lecteur.enLecture && affiches.every((a) => a < 0.005)) return;
      if (redimensionne) {
        c.width = l;
        c.height = h;
      }
      // La couleur d'accent change avec la pochette : relue de temps en temps.
      if (image++ % 20 === 0) couleur = getComputedStyle(c).color;

      const niveaux = spectre.niveaux;
      const pas = l / barres;
      const epaisseur = Math.max(1, pas * 0.62);
      ctx.clearRect(0, 0, l, h);
      ctx.fillStyle = couleur;
      for (let i = 0; i < barres; i++) {
        const source = niveaux[Math.floor((i / barres) * niveaux.length)] ?? 0;
        const cible = lecteur.enLecture ? source : 0;
        // Montée vive, descente douce.
        affiches[i] += (cible - affiches[i]) * (cible > affiches[i] ? 0.55 : 0.12);
        const haut = Math.max(epaisseur, affiches[i] * h);
        const y = miroir ? (h - haut) / 2 : h - haut;
        ctx.beginPath();
        ctx.roundRect(i * pas + (pas - epaisseur) / 2, y, epaisseur, haut, epaisseur / 2);
        ctx.fill();
      }
    };
    dessiner();
    return () => cancelAnimationFrame(animation);
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas {
    display: block;
    width: 100%;
    height: 100%;
    color: var(--accent);
  }
</style>
