<script lang="ts">
  let { score }: { score: number } = $props();
  const couleur = $derived(score >= 80 ? "#4ade80" : score >= 55 ? "#fbbf24" : "#f87171");
</script>

<div class="anneau" style:--p={score} style:--c={couleur} title="Correspondance : {score} %">
  <span>{score}</span>
</div>

<style>
  .anneau {
    flex-shrink: 0;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 50%;
    background: conic-gradient(var(--c) calc(var(--p) * 1%), rgb(255 255 255 / 0.12) 0);
  }
  span {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: #17171f;
    font-size: 13px;
    font-weight: 800;
    color: var(--c);
  }
</style>
