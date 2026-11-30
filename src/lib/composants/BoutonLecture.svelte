<script lang="ts">
  import Icone from "./Icone.svelte";

  let {
    enLecture = false,
    taille = 56,
    onclick,
    libelle = "Lire",
  }: { enLecture?: boolean; taille?: number; onclick: (e: MouseEvent) => void; libelle?: string } = $props();
</script>

<button
  class="bouton-lecture"
  style:width="{taille}px"
  style:height="{taille}px"
  aria-label={enLecture ? "Pause" : libelle}
  onclick={(e) => (e.stopPropagation(), onclick(e))}
>
  <Icone nom={enLecture ? "pause" : "lecture"} taille={Math.round(taille * 0.45)} />
</button>

<style>
  .bouton-lecture {
    display: grid;
    place-items: center;
    flex-shrink: 0;
    border-radius: 50%;
    background: var(--accent);
    color: #111;
    box-shadow: 0 8px 20px rgb(0 0 0 / 0.35);
    transition: transform 0.15s, background 0.15s;
  }
  .bouton-lecture:hover {
    transform: scale(1.06);
    background: var(--accent-clair);
  }
  .bouton-lecture:active {
    transform: scale(0.97);
  }

  .bouton-lecture {
    background: linear-gradient(135deg, var(--accent-clair), var(--accent));
    box-shadow: 0 8px 26px color-mix(in srgb, var(--accent) 55%, transparent);
  }
</style>
