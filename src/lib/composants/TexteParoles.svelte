<script lang="ts">
  // Paroles défilantes : la ligne chantée est mise en avant, un clic y saute.
  import { lecteur } from "../lecteur.svelte";
  import { ligneActive } from "../lrc";
  import { paroles } from "../paroles.svelte";

  let boite = $state<HTMLDivElement>();
  // Le défilement automatique se suspend quand on fait défiler à la main.
  let pauseJusqua = 0;

  const active = $derived(ligneActive(paroles.lignes, lecteur.position - paroles.decalage));
  const texte = $derived(paroles.affichees?.texte ?? "");

  $effect(() => {
    const i = active;
    void paroles.lignes;
    if (!boite || Date.now() < pauseJusqua) return;
    const element = boite.querySelector<HTMLElement>(`[data-i="${Math.max(0, i)}"]`);
    if (element) {
      boite.scrollTo({ top: element.offsetTop - boite.clientHeight * 0.4, behavior: "smooth" });
    }
  });
</script>

<div
  class="boite"
  bind:this={boite}
  onwheel={() => (pauseJusqua = Date.now() + 4000)}
>
  {#if paroles.lignes.length}
    {#each paroles.lignes as l, i (i)}
      <button
        class="ligne"
        class:active={i === active}
        class:passee={i < active}
        data-i={i}
        onclick={() => ((pauseJusqua = 0), lecteur.chercher(l.temps + paroles.decalage))}
      >
        {l.texte || "♪"}
      </button>
    {/each}
  {:else}
    <p class="simple">{texte}</p>
  {/if}
</div>

<style>
  .boite {
    position: relative;
    height: 100%;
    overflow-y: auto;
    padding: 18vh 8px 40vh;
    scrollbar-width: none;
    mask-image: linear-gradient(transparent, #000 18%, #000 78%, transparent);
  }
  .boite::-webkit-scrollbar {
    display: none;
  }
  .ligne {
    display: block;
    width: 100%;
    padding: 8px 12px;
    border-radius: 10px;
    text-align: left;
    font-size: clamp(22px, 2.4vw, 34px);
    font-weight: 800;
    letter-spacing: -0.025em;
    line-height: 1.25;
    color: rgb(255 255 255 / 0.32);
    transform-origin: left center;
    transform: scale(0.94);
    transition: color 0.3s, transform 0.35s cubic-bezier(0.2, 0.8, 0.2, 1), text-shadow 0.3s;
  }
  .ligne:hover {
    color: rgb(255 255 255 / 0.7);
    background: rgb(255 255 255 / 0.05);
  }
  .passee {
    color: rgb(255 255 255 / 0.5);
  }
  .active,
  .active:hover {
    color: #fff;
    transform: none;
    text-shadow: 0 0 28px color-mix(in srgb, var(--accent) 80%, transparent);
  }
  .simple {
    padding: 0 12px;
    white-space: pre-line;
    font-size: 22px;
    font-weight: 600;
    line-height: 1.7;
    user-select: text;
  }
</style>
