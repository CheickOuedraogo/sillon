<script lang="ts">
  import { fermerMenu, menu, type ElementMenu } from "../menu.svelte";
  import Icone from "./Icone.svelte";

  let boite = $state<HTMLDivElement>();
  let x = $state(0);
  let y = $state(0);
  let sousMenuOuvert = $state<number | null>(null);

  // Garde le menu dans la fenêtre.
  $effect(() => {
    if (!menu.ouvert || !boite) return;
    sousMenuOuvert = null;
    const r = boite.getBoundingClientRect();
    x = Math.min(menu.x, window.innerWidth - r.width - 8);
    y = Math.min(menu.y, window.innerHeight - r.height - 8);
  });

  function executer(el: ElementMenu) {
    if (el.sousMenu) return;
    fermerMenu();
    el.action?.();
  }

  const aGauche = $derived(x > window.innerWidth - 480);
</script>

<svelte:window
  onkeydown={(e) => e.key === "Escape" && fermerMenu()}
  onresize={fermerMenu}
  onblur={fermerMenu}
/>

{#if menu.ouvert}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="voile" onclick={fermerMenu} oncontextmenu={(e) => (e.preventDefault(), fermerMenu())}></div>
  <div class="menu" bind:this={boite} style:left="{x}px" style:top="{y}px" role="menu">
    {#each menu.elements as el, i (i)}
      {#if el.separateur}
        <hr />
      {:else}
        <div class="ligne" role="none" onmouseenter={() => (sousMenuOuvert = el.sousMenu ? i : null)}>
          <button class:danger={el.danger} role="menuitem" onclick={() => executer(el)}>
            {#if el.icone}<Icone nom={el.icone} taille={16} />{/if}
            <span>{el.libelle}</span>
            {#if el.sousMenu}<Icone nom="droite" taille={16} classe="fleche" />{/if}
          </button>
          {#if el.sousMenu && sousMenuOuvert === i}
            <div class="menu sous" class:a-gauche={aGauche} role="menu">
              {#each el.sousMenu as s, j (j)}
                {#if s.separateur}
                  <hr />
                {:else}
                  <button role="menuitem" onclick={() => executer(s)}>
                    {#if s.icone}<Icone nom={s.icone} taille={16} />{/if}
                    <span>{s.libelle}</span>
                  </button>
                {/if}
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    {/each}
  </div>
{/if}

<style>
  .voile {
    position: fixed;
    inset: 0;
    z-index: 90;
  }
  .menu {
    position: fixed;
    z-index: 100;
    min-width: 220px;
    max-width: 320px;
    padding: 4px;
    background: #282832;
    border: 1px solid rgb(255 255 255 / 0.06);
    border-radius: 8px;
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
    animation: apparition 0.12s ease-out;
  }
  .sous {
    position: absolute;
    left: calc(100% + 2px);
    top: -4px;
    max-height: 60vh;
    overflow-y: auto;
  }
  .sous.a-gauche {
    left: auto;
    right: calc(100% + 2px);
  }
  .ligne {
    position: relative;
  }
  button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 10px 12px;
    border-radius: 4px;
    color: var(--texte);
    font-size: 14px;
    text-align: left;
  }
  button span {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button:hover {
    background: rgb(255 255 255 / 0.1);
  }
  button.danger {
    color: #ff7b7b;
  }
  hr {
    border: none;
    border-top: 1px solid rgb(255 255 255 / 0.08);
    margin: 4px 0;
  }
  @keyframes apparition {
    from {
      opacity: 0;
      transform: scale(0.97);
    }
  }
</style>
