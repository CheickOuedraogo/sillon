<script lang="ts">
  // Disque vinyle dont l'étiquette reprend la pochette.
  import { urlPochette } from "../api";

  let { pochette, tourne = false }: { pochette: string | null; tourne?: boolean } = $props();
  const url = $derived(urlPochette(pochette));
</script>

<div class="vinyle" class:tourne aria-hidden="true">
  <div class="etiquette">
    {#if url}<img crossorigin="anonymous" src={url} alt="" />{/if}
  </div>
</div>

<style>
  .vinyle {
    position: relative;
    width: 100%;
    aspect-ratio: 1;
    border-radius: 50%;
    background:
      conic-gradient(from 20deg, transparent 0 8%, rgb(255 255 255 / 0.14) 13%, transparent 19% 55%, rgb(255 255 255 / 0.1) 62%, transparent 70%),
      repeating-radial-gradient(circle, #0c0c0f 0 2px, #1b1b21 3px, #0c0c0f 4px);
    box-shadow: 0 10px 30px rgb(0 0 0 / 0.55), inset 0 0 0 1px rgb(255 255 255 / 0.08);
    animation: tourner 4s linear infinite paused;
  }
  .tourne {
    animation-play-state: running;
  }
  .etiquette {
    position: absolute;
    inset: 31%;
    border-radius: 50%;
    overflow: hidden;
    background: var(--accent);
    box-shadow: 0 0 0 3px #0c0c0f;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .etiquette::after {
    content: "";
    position: absolute;
    inset: 44%;
    border-radius: 50%;
    background: #0c0c0f;
  }
  @keyframes tourner {
    to {
      transform: rotate(360deg);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .vinyle {
      animation: none;
    }
  }
</style>
