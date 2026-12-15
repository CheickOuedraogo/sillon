<script lang="ts">
  // Nombre d'écoutes par jour ou par mois, en barres.
  import { pluriel } from "../outils";

  let { donnees }: { donnees: { date: Date; ecoutes: number }[] } = $props();

  const parMois = $derived(donnees.length > 1 && donnees[1].date.getTime() - donnees[0].date.getTime() > 20 * 86_400_000);
  const maximum = $derived(Math.max(1, ...donnees.map((d) => d.ecoutes)));
  let survol = $state<number | null>(null);

  const formats = {
    mois: new Intl.DateTimeFormat("fr-FR", { month: "short" }),
    moisLong: new Intl.DateTimeFormat("fr-FR", { month: "long", year: "numeric" }),
    semaine: new Intl.DateTimeFormat("fr-FR", { weekday: "short" }),
    jour: new Intl.DateTimeFormat("fr-FR", { day: "numeric", month: "short" }),
    jourLong: new Intl.DateTimeFormat("fr-FR", { weekday: "long", day: "numeric", month: "long" }),
  };

  // Une étiquette par barre si la place suffit, sinon une par semaine.
  function etiquette(i: number): string {
    const { date } = donnees[i];
    if (parMois) return formats.mois.format(date);
    if (donnees.length <= 7) return formats.semaine.format(date);
    return (donnees.length - 1 - i) % 7 === 0 ? formats.jour.format(date) : "";
  }
  const libelleLong = (d: Date) => (parMois ? formats.moisLong : formats.jourLong).format(d);
</script>

<div class="graphique" role="group" aria-label="Écoutes par {parMois ? 'mois' : 'jour'}">
  <div class="trace">
    <span class="repere haut">{maximum}</span>
    {#each donnees as d, i (d.date.getTime())}
      <div
        class="colonne"
        role="img"
        aria-label="{libelleLong(d.date)} : {pluriel(d.ecoutes, 'écoute')}"
        onmouseenter={() => (survol = i)}
        onmouseleave={() => (survol = null)}
      >
        <div class="barre" class:vide={!d.ecoutes} style:height="{(d.ecoutes / maximum) * 100}%"></div>
        {#if survol === i}
          <div class="bulle" class:debut={i < donnees.length * 0.12} class:fin={i > donnees.length * 0.88 - 1}>
            <strong>{pluriel(d.ecoutes, "écoute")}</strong>{libelleLong(d.date)}
          </div>
        {/if}
      </div>
    {/each}
  </div>
  <div class="axe" aria-hidden="true">
    {#each donnees as d, i (d.date.getTime())}<span><em>{etiquette(i)}</em></span>{/each}
  </div>
</div>

<style>
  .graphique {
    padding: 18px 18px 12px;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.05);
    border: 1px solid var(--bord);
  }
  .trace {
    position: relative;
    display: flex;
    height: 150px;
    border-bottom: 1px solid rgb(255 255 255 / 0.16);
    border-top: 1px solid rgb(255 255 255 / 0.06);
  }
  .repere {
    position: absolute;
    top: 4px;
    left: 0;
    font-size: 11px;
    color: var(--texte-doux);
    pointer-events: none;
  }
  .colonne {
    position: relative;
    flex: 1;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    border-radius: 4px;
  }
  .colonne:hover {
    background: rgb(255 255 255 / 0.05);
  }
  .barre {
    width: calc(100% - 4px);
    max-width: 26px;
    min-height: 3px;
    border-radius: 4px 4px 0 0;
    background: var(--accent);
    transform-origin: bottom;
    animation: pousser 0.5s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  .barre.vide {
    min-height: 0;
  }
  @keyframes pousser {
    from {
      transform: scaleY(0);
    }
  }
  .bulle {
    position: absolute;
    bottom: calc(100% + 8px);
    left: 50%;
    transform: translateX(-50%);
    z-index: 3;
    display: flex;
    flex-direction: column;
    padding: 8px 12px;
    border-radius: 8px;
    background: #2c2c37;
    border: 1px solid var(--bord);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.5);
    font-size: 12px;
    color: var(--texte-doux);
    white-space: nowrap;
    pointer-events: none;
  }
  .bulle strong {
    color: var(--texte);
    font-size: 14px;
  }
  .bulle.debut {
    left: 0;
    transform: none;
  }
  .bulle.fin {
    left: auto;
    right: 0;
    transform: none;
  }
  .axe {
    display: flex;
    height: 20px;
    margin-top: 6px;
  }
  .axe span {
    flex: 1;
    min-width: 0;
    display: flex;
    justify-content: center;
  }
  .axe em {
    font-style: normal;
    font-size: 11px;
    color: var(--texte-doux);
    white-space: nowrap;
  }
</style>
