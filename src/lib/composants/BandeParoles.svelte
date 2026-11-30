<script lang="ts">
  // Bande de paroles au-dessus de la barre de lecture : la ligne chantée et la suivante.
  import { slide } from "svelte/transition";
  import { duree } from "../animations";
  import { lecteur } from "../lecteur.svelte";
  import { analyserLrc, ligneActive } from "../lrc";
  import { aller } from "../navigation.svelte";
  import { paroles } from "../paroles.svelte";
  import { ui } from "../ui.svelte";
  import Icone from "./Icone.svelte";

  // Paroles retenues pour le titre, jamais l'aperçu d'une recherche en cours.
  const lignes = $derived(paroles.paroles?.synchronisees ? analyserLrc(paroles.paroles.synchronisees) : []);
  const active = $derived(ligneActive(lignes, lecteur.position - (paroles.paroles?.decalage ?? 0)));
  const courante = $derived(lignes[active]?.texte || "♪");
  const prochaine = $derived(lignes[active + 1]?.texte ?? "");

  function ouvrir() {
    aller({ type: "paroles" });
  }

  function chercher() {
    ouvrir();
    if (lecteur.piste) paroles.chercher(lecteur.piste);
  }
</script>

<div class="bande" transition:slide={{ duration: duree(220) }}>
  <span class="pictogramme"><Icone nom="paroles" taille={18} /></span>

  <div class="texte">
    {#if paroles.chargement}
      <span class="discret">Lecture des paroles…</span>
    {:else if lignes.length}
      <button class="lignes" title="Ouvrir les paroles" onclick={ouvrir}>
        {#key active}
          <span class="defile">
            <strong>{courante}</strong>
            {#if prochaine}<span class="prochaine">{prochaine}</span>{/if}
          </span>
        {/key}
      </button>
    {:else if paroles.paroles}
      <button class="discret" onclick={ouvrir}>Paroles non synchronisées · les afficher</button>
    {:else}
      <span class="discret">Pas de paroles pour ce titre</span>
      <button class="puce" onclick={chercher}><Icone nom="recherche" taille={14} /> Chercher</button>
    {/if}
  </div>

  <button class="fermer" aria-label="Masquer la bande de paroles" onclick={() => (ui.bandeParoles = false)}>
    <Icone nom="fermer" taille={16} />
  </button>
</div>

<style>
  .bande {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 46px;
    padding: 0 12px 0 18px;
    border-radius: 14px;
    background:
      linear-gradient(90deg, color-mix(in srgb, var(--accent) 22%, transparent), transparent 60%),
      var(--fond-panneau);
    border: 1px solid var(--bord);
    box-shadow: var(--relief);
  }
  .pictogramme {
    display: grid;
    color: var(--accent);
  }
  .texte {
    flex: 1;
    min-width: 0;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 12px;
    overflow: hidden;
  }
  .lignes {
    width: 100%;
    min-width: 0;
  }
  .defile {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 22px;
    white-space: nowrap;
    animation: monter 0.35s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }
  strong,
  .prochaine {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  strong {
    flex-shrink: 0;
    max-width: 100%;
    font-size: 17px;
    font-weight: 800;
    letter-spacing: -0.02em;
    text-shadow: 0 0 22px color-mix(in srgb, var(--accent) 80%, transparent);
  }
  .prochaine {
    min-width: 0;
    font-size: 14px;
    color: rgb(255 255 255 / 0.35);
  }
  .discret {
    font-size: 13px;
    color: var(--texte-doux);
  }
  button.discret:hover {
    color: var(--texte);
  }
  .fermer {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    color: var(--texte-doux);
  }
  .fermer:hover {
    color: var(--texte);
    background: rgb(255 255 255 / 0.08);
  }
  @keyframes monter {
    from {
      opacity: 0;
      transform: translateY(14px);
    }
  }
</style>
