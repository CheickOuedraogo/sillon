<script lang="ts">
  import { lecteur } from "../lecteur.svelte";
  import { MIX } from "../mix";
  import { aller } from "../navigation.svelte";
  import { pluriel } from "../outils";
  import type { IdMix, Piste } from "../types";
  import BoutonLecture from "./BoutonLecture.svelte";
  import Icone from "./Icone.svelte";
  import Pochette from "./Pochette.svelte";

  let { id, pistes }: { id: IdMix; pistes: Piste[] } = $props();

  const mix = $derived(MIX[id]);
  const source = $derived(`Mix · ${mix.nom}`);
  const actif = $derived(lecteur.source === source && lecteur.enLecture);
  // Trois jaquettes différentes, en éventail.
  const jaquettes = $derived([...new Map(pistes.filter((p) => p.pochette).map((p) => [p.pochette, p])).values()].slice(0, 3));
  const ouvrir = () => aller({ type: "mix", id });

  function lire() {
    if (lecteur.source === source && lecteur.pisteId != null) lecteur.basculer();
    else lecteur.lireListe(pistes, 0, source);
  }
</script>

<div
  class="mix"
  class:actif
  style:--de={mix.couleurs[0]}
  style:--vers={mix.couleurs[1]}
  role="button"
  tabindex="0"
  onclick={ouvrir}
  onkeydown={(e) => e.key === "Enter" && ouvrir()}
>
  <div class="eventail">
    {#each jaquettes as p, i (p.pochette)}
      <div class="jaquette" style:--i={i}><Pochette chemin={p.pochette} couleur={p.couleur} /></div>
    {/each}
  </div>
  <div class="textes">
    <Icone nom={mix.icone} taille={18} />
    <strong>{mix.nom}</strong>
    <span>{mix.detail}</span>
    <span class="nombre">{pluriel(pistes.length, "titre")}</span>
  </div>
  <div class="lecture"><BoutonLecture enLecture={actif} taille={44} onclick={lire} /></div>
</div>

<style>
  .mix {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    height: 200px;
    padding: 16px;
    border-radius: 18px;
    overflow: hidden;
    cursor: pointer;
    border: 1px solid var(--bord);
    background: linear-gradient(150deg, var(--de), var(--vers));
    box-shadow: var(--relief);
    transition: transform 0.25s, box-shadow 0.25s;
  }
  .mix:hover,
  .mix:focus-visible {
    transform: translateY(-4px);
    box-shadow: 0 18px 36px color-mix(in srgb, var(--de) 35%, transparent);
  }
  .eventail {
    position: absolute;
    top: -10px;
    right: -10px;
    width: 96px;
    height: 96px;
  }
  .jaquette {
    position: absolute;
    inset: 0;
    --rayon-pochette: 10px;
    z-index: calc(3 - var(--i));
    opacity: calc(1 - var(--i) * 0.2);
    transform: rotate(calc(10deg - var(--i) * 13deg)) translateX(calc(var(--i) * -26px)) scale(calc(1 - var(--i) * 0.08));
    transition: transform 0.35s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  .mix:hover .jaquette {
    transform: rotate(calc(8deg - var(--i) * 17deg)) translateX(calc(var(--i) * -34px)) scale(calc(1 - var(--i) * 0.08));
  }
  .textes {
    position: relative;
    z-index: 4;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  strong {
    margin-top: 4px;
    font-size: 21px;
    font-weight: 900;
    letter-spacing: -0.03em;
  }
  span {
    font-size: 13px;
    line-height: 1.3;
    color: rgb(255 255 255 / 0.85);
  }
  .nombre {
    font-weight: 700;
  }
  .lecture {
    position: absolute;
    z-index: 5;
    right: 12px;
    bottom: 12px;
    opacity: 0;
    transform: translateY(8px);
    transition: opacity 0.2s, transform 0.2s;
  }
  .mix:hover .lecture,
  .mix:focus-within .lecture,
  .actif .lecture {
    opacity: 1;
    transform: none;
  }
</style>
