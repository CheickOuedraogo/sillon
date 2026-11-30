<script lang="ts">
  // Petites barres animées indiquant le titre en cours.
</script>

<span class="egaliseur" aria-label="En cours de lecture">
  <i></i><i></i><i></i><i></i>
</span>

<style>
  .egaliseur {
    display: inline-flex;
    align-items: flex-end;
    gap: 2px;
    height: 14px;
  }
  i {
    width: 3px;
    height: 100%;
    background: var(--accent);
    border-radius: 1px;
    transform-origin: bottom;
    animation: rebond 0.9s ease-in-out infinite;
  }
  i:nth-child(2) { animation-delay: -0.3s; animation-duration: 0.8s; }
  i:nth-child(3) { animation-delay: -0.6s; animation-duration: 1.1s; }
  i:nth-child(4) { animation-delay: -0.15s; animation-duration: 0.7s; }
  @keyframes rebond {
    0%, 100% { transform: scaleY(0.25); }
    50% { transform: scaleY(1); }
  }
  @media (prefers-reduced-motion: reduce) {
    i { animation: none; transform: scaleY(0.6); }
  }
</style>
