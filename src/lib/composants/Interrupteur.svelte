<script lang="ts">
  let { libelle, detail, actif = $bindable() }: { libelle: string; detail?: string; actif: boolean } = $props();
</script>

<label>
  <span class="textes">
    <span class="libelle">{libelle}</span>
    {#if detail}<span class="detail">{detail}</span>{/if}
  </span>
  <input type="checkbox" role="switch" bind:checked={actif} />
</label>

<style>
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 24px;
    cursor: pointer;
  }
  .textes {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .libelle {
    font-size: 15px;
    font-weight: 600;
  }
  .detail {
    font-size: 13px;
    color: var(--texte-doux);
    line-height: 1.4;
  }
  input {
    appearance: none;
    position: relative;
    flex-shrink: 0;
    width: 42px;
    height: 24px;
    border-radius: 999px;
    background: rgb(255 255 255 / 0.18);
    cursor: pointer;
    transition: background 0.2s;
  }
  input::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.4);
    transition: transform 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
  }
  input:checked {
    background: var(--accent);
  }
  input:checked::after {
    transform: translateX(18px);
  }
</style>
