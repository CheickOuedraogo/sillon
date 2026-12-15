<script lang="ts">
  // Statistiques et historique d'écoute.
  import { api } from "../api";
  import { bibliotheque } from "../bibliotheque.svelte";
  import Activite from "../composants/Activite.svelte";
  import ListePistes from "../composants/ListePistes.svelte";
  import Pochette from "../composants/Pochette.svelte";
  import { lecteur } from "../lecteur.svelte";
  import { aller } from "../navigation.svelte";
  import { erreur } from "../notifications.svelte";
  import { activite, classer, cleAlbum, dureeLongue, jourRelatif, normaliser, pluriel } from "../outils";
  import type { Ecoute, Piste } from "../types";

  const periodes: [number, string][] = [
    [7, "7 jours"],
    [30, "30 jours"],
    [365, "12 mois"],
    [0, "Depuis toujours"],
  ];
  const HISTORIQUE_MAX = 200;

  let onglet = $state<"statistiques" | "historique">("statistiques");
  let jours = $state(30);
  let toutes = $state.raw<Ecoute[] | null>(null);

  // Relu à chaque nouvelle écoute comptée.
  const compteur = $derived(bibliotheque.pistes.reduce((s, p) => s + p.lectures, 0));
  $effect(() => {
    void compteur;
    api.listerEcoutes(0).then((e) => (toutes = e), erreur);
  });

  const debut = $derived.by(() => {
    if (!jours) return 0;
    const d = new Date();
    // Douze mois pleins, ou tant de jours aujourd'hui compris.
    const depart =
      jours === 365
        ? new Date(d.getFullYear(), d.getMonth() - 11, 1)
        : new Date(d.getFullYear(), d.getMonth(), d.getDate() - jours + 1);
    return depart.getTime() / 1000;
  });
  const ecoutes = $derived((toutes ?? []).filter((e) => e.date >= debut && bibliotheque.parId.has(e.pisteId)));

  const titres = $derived(classer(ecoutes, bibliotheque.parId, (p) => String(p.id), (p) => p));
  const artistes = $derived(classer(ecoutes, bibliotheque.parId, (p) => normaliser(p.artiste), (p) => p));
  const albums = $derived(classer(ecoutes, bibliotheque.parId, cleAlbum, (p) => p));
  const duree = $derived(titres.reduce((s, t) => s + t.duree, 0));
  const courbe = $derived(activite(ecoutes, jours || 365));

  const historique = $derived.by(() => {
    const groupes: { jour: string; ecoutes: { e: Ecoute; p: Piste }[] }[] = [];
    for (const e of (toutes ?? []).slice(0, HISTORIQUE_MAX)) {
      const p = bibliotheque.parId.get(e.pisteId);
      if (!p) continue;
      const jour = jourRelatif(e.date);
      if (groupes.at(-1)?.jour !== jour) groupes.push({ jour, ecoutes: [] });
      groupes.at(-1)!.ecoutes.push({ e, p });
    }
    return groupes;
  });
  const heure = new Intl.DateTimeFormat("fr-FR", { hour: "2-digit", minute: "2-digit" });
</script>

<div class="page">
  <h1>Mes écoutes</h1>
  <div class="barre">
    <div class="groupe" role="tablist">
      {#each [["statistiques", "Statistiques"], ["historique", "Historique"]] as const as [cle, libelle] (cle)}
        <button class="puce" role="tab" aria-selected={onglet === cle} class:actif={onglet === cle} onclick={() => (onglet = cle)}>{libelle}</button>
      {/each}
    </div>
    {#if onglet === "statistiques"}
      <div class="groupe">
        {#each periodes as [n, libelle] (n)}
          <button class="puce" aria-pressed={jours === n} class:actif={jours === n} onclick={() => (jours = n)}>{libelle}</button>
        {/each}
      </div>
    {/if}
  </div>

  {#if toutes === null}
    <p class="vide">Chargement…</p>
  {:else if !toutes.length}
    <p class="vide">Rien pour l'instant. Un titre compte comme écouté au bout de 30 secondes, ou de la moitié s'il est court.</p>
  {:else if onglet === "historique"}
    {#each historique as g (g.jour)}
      <h2>{g.jour}</h2>
      <div class="historique">
        {#each g.ecoutes as { e, p }, i (`${e.date}-${e.pisteId}-${i}`)}
          <button class="ligne" ondblclick={() => lecteur.lireListe([p], 0, "Historique")} onkeydown={(e) => e.key === "Enter" && lecteur.lireListe([p], 0, "Historique")} title="Double-clic pour écouter">
            <Pochette chemin={p.pochette} couleur={p.couleur} taille="40px" />
            <span class="textes"><span class="nom">{p.titre}</span><span class="detail">{p.artiste}</span></span>
            <span class="detail">{heure.format(new Date(e.date * 1000))}</span>
          </button>
        {/each}
      </div>
    {/each}
  {:else if !ecoutes.length}
    <p class="vide">Aucune écoute sur cette période.</p>
  {:else}
    <div class="chiffres">
      <div><strong>{dureeLongue(duree)}</strong><span>de musique</span></div>
      <div><strong>{ecoutes.length.toLocaleString("fr-FR")}</strong><span>{ecoutes.length > 1 ? "écoutes" : "écoute"}</span></div>
      <div><strong>{titres.length.toLocaleString("fr-FR")}</strong><span>{titres.length > 1 ? "titres différents" : "titre"}</span></div>
      <div><strong>{artistes.length.toLocaleString("fr-FR")}</strong><span>{artistes.length > 1 ? "artistes" : "artiste"}</span></div>
    </div>

    <h2>Activité {jours > 0 && jours < 365 ? "par jour" : "des 12 derniers mois"}</h2>
    <Activite donnees={courbe} />

    <div class="classements">
      {#each [["Artistes", artistes, "artiste"], ["Albums", albums, "album"]] as const as [libelle, liste, type] (type)}
        <section>
          <h2>{libelle} les plus écoutés</h2>
          {#each liste.slice(0, 5) as c, i (type === "artiste" ? c.element.artiste : cleAlbum(c.element))}
            <button
              class="ligne"
              onclick={() => aller(type === "artiste" ? { type, nom: c.element.artiste } : { type, cle: cleAlbum(c.element) })}
            >
              <span class="rang">{i + 1}</span>
              <Pochette chemin={c.element.pochette} couleur={c.element.couleur} taille="44px" rond={type === "artiste"} />
              <span class="textes">
                <span class="nom">{type === "artiste" ? c.element.artiste : c.element.album}</span>
                <span class="detail">{pluriel(c.ecoutes, "écoute")} · {dureeLongue(c.duree)}</span>
              </span>
            </button>
          {/each}
        </section>
      {/each}
    </div>

    <h2>Titres les plus écoutés</h2>
    <div class="liste"><ListePistes pistes={titres.slice(0, 20).map((t) => t.element)} source="Mes titres les plus écoutés" /></div>
  {/if}
</div>

<style>
  .page {
    padding: 8px 24px 40px;
  }
  h1 {
    font-size: 48px;
    font-weight: 900;
    letter-spacing: -0.04em;
  }
  h2 {
    margin: 30px 0 12px;
    font-size: 20px;
    font-weight: 800;
    letter-spacing: -0.02em;
  }
  .barre {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 12px;
    margin: 16px 0 20px;
  }
  .groupe {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .puce.actif {
    background: var(--texte);
    color: #111;
  }
  .vide {
    padding: 40px 0;
    color: var(--texte-doux);
  }
  .chiffres {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 12px;
  }
  .chiffres div {
    display: flex;
    flex-direction: column;
    padding: 16px 18px;
    border-radius: 14px;
    background: rgb(255 255 255 / 0.05);
    border: 1px solid var(--bord);
  }
  .chiffres strong {
    font-size: 28px;
    font-weight: 800;
    letter-spacing: -0.03em;
  }
  .chiffres span {
    font-size: 13px;
    color: var(--texte-doux);
  }
  .classements {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 0 32px;
  }
  .ligne {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 7px 8px;
    border-radius: 10px;
    text-align: left;
    --rayon-pochette: 6px;
  }
  .ligne:hover {
    background: rgb(255 255 255 / 0.07);
  }
  .rang {
    width: 18px;
    text-align: center;
    font-weight: 800;
    color: var(--texte-doux);
  }
  .textes {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .nom,
  .detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .nom {
    font-size: 15px;
  }
  .detail {
    font-size: 13px;
    color: var(--texte-doux);
  }
  .liste {
    margin: 0 -24px;
  }
</style>
