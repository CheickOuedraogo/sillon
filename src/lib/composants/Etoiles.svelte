<script lang="ts">
  // Note sur 5. Recliquer sur la note actuelle l'efface.
  import Icone from "./Icone.svelte";

  let {
    note,
    taille = 16,
    libelle = "Note",
    onchange,
  }: { note: number; taille?: number; libelle?: string; onchange: (n: number) => void } = $props();

  let survol = $state(0);
</script>

<span class="etoiles" role="group" aria-label={libelle} onmouseleave={() => (survol = 0)}>
  {#each [1, 2, 3, 4, 5] as n (n)}
    <button
      type="button"
      aria-pressed={note === n}
      aria-label="{n} étoile{n > 1 ? 's' : ''}"
      class:pleine={n <= (survol || note)}
      onmouseenter={() => (survol = n)}
      onclick={(e) => (e.stopPropagation(), onchange(n === note ? 0 : n))}
      ondblclick={(e) => e.stopPropagation()}
    >
      <Icone nom="etoile" {taille} />
    </button>
  {/each}
</span>

<style>
  .etoiles {
    display: inline-flex;
    flex-shrink: 0;
  }
  button {
    display: grid;
    place-items: center;
    padding: 1px;
    color: rgb(255 255 255 / 0.18);
    transition: color 0.12s, transform 0.12s;
  }
  button:hover {
    transform: scale(1.2);
  }
  .pleine {
    color: #fbbf24;
  }
</style>
