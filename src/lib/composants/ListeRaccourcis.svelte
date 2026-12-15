<script lang="ts">
  let { liste }: { liste: [string, string][] } = $props();
</script>

<dl>
  {#each liste as [touches, description] (touches)}
    <div>
      <dt>{#each touches.split(" + ") as t, i (i)}{#if i}<span class="plus">+</span>{/if}<kbd>{t}</kbd>{/each}</dt>
      <dd>{description}</dd>
    </div>
  {/each}
</dl>

<style>
  dl {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 2px 32px;
  }
  div {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 7px 0;
    border-bottom: 1px solid rgb(255 255 255 / 0.06);
    font-size: 14px;
  }
  dt {
    white-space: nowrap;
  }
  dd {
    color: var(--texte-doux);
    text-align: right;
  }
  kbd {
    font: inherit;
    font-size: 12px;
    padding: 2px 8px;
    border-radius: 4px;
    background: rgb(255 255 255 / 0.1);
    border-bottom: 2px solid rgb(255 255 255 / 0.15);
  }
  .plus {
    margin: 0 4px;
    color: var(--texte-doux);
  }
</style>
