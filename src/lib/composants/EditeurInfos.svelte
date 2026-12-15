<script lang="ts">
  // Modification des métadonnées d'un ou plusieurs titres, écrites dans les fichiers.
  import { bibliotheque } from "../bibliotheque.svelte";
  import { edition } from "../etiquettes.svelte";
  import { aller, vueCourante } from "../navigation.svelte";
  import { notifier } from "../notifications.svelte";
  import { cleAlbum, pluriel } from "../outils";
  import type { Modifications, Piste } from "../types";
  import Dialogue from "./Dialogue.svelte";

  type Cle = keyof Modifications;
  interface Champ {
    cle: Cle;
    libelle: string;
    nombre?: boolean;
    /** Propre à chaque titre : masqué quand on en modifie plusieurs. */
    individuel?: boolean;
  }
  const tous: Champ[] = [
    { cle: "titre", libelle: "Titre", individuel: true },
    { cle: "artiste", libelle: "Artiste" },
    { cle: "album", libelle: "Album" },
    { cle: "artisteAlbum", libelle: "Artiste de l'album" },
    { cle: "genre", libelle: "Genre" },
    { cle: "annee", libelle: "Année", nombre: true },
    { cle: "numero", libelle: "Piste n°", nombre: true, individuel: true },
    { cle: "disque", libelle: "Disque n°", nombre: true },
  ];

  const pistes = $derived(edition.pistes);
  const plusieurs = $derived(pistes.length > 1);
  const champs = $derived(tous.filter((c) => !plusieurs || !c.individuel));

  const texte = (p: Piste, cle: Cle) => String(p[cle] ?? "");
  /** Valeur partagée par tous les titres, sinon `null`. */
  const commune = (cle: Cle) => {
    const valeur = texte(pistes[0], cle);
    return pistes.every((p) => texte(p, cle) === valeur) ? valeur : null;
  };

  let saisies = $state<Partial<Record<Cle, string>>>({});
  let enCours = $state(false);

  $effect(() => {
    if (pistes.length) saisies = Object.fromEntries(tous.map((c) => [c.cle, commune(c.cle) ?? ""]));
  });

  // Seuls les champs touchés sont écrits.
  const modifies = $derived(
    pistes.length ? champs.filter((c) => (saisies[c.cle] ?? "").trim() !== (commune(c.cle) ?? "")) : [],
  );
  const invalide = $derived(
    modifies.some((c) => c.nombre && !/^\d{0,4}$/.test((saisies[c.cle] ?? "").trim())),
  );

  const fermer = () => {
    if (!enCours) edition.pistes = [];
  };

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (!modifies.length || invalide || enCours) return;
    const modifications = Object.fromEntries(
      modifies.map((c) => {
        const valeur = (saisies[c.cle] ?? "").trim();
        return [c.cle, c.nombre ? Number(valeur) : valeur];
      }),
    ) as Modifications;
    const ids = pistes.map((p) => p.id);
    enCours = true;
    const reussis = await bibliotheque.modifier(ids, modifications);
    enCours = false;
    if (!reussis) return;
    edition.pistes = [];
    notifier(`${pluriel(reussis, "titre modifié", "titres modifiés")}`);
    // La page d'un album renommé n'existe plus : on suit le titre.
    const vue = vueCourante();
    const suivi = bibliotheque.parId.get(ids[0]);
    if (vue.type === "album" && suivi && !bibliotheque.albumParCle.has(vue.cle)) aller({ type: "album", cle: cleAlbum(suivi) });
  }
</script>

{#if pistes.length}
  <Dialogue
    titre="Modifier les informations"
    sousTitre={plusieurs ? `${pluriel(pistes.length, "titre")} : seuls les champs modifiés seront écrits` : pistes[0].chemin}
    {fermer}
  >
    <form id="infos" onsubmit={enregistrer}>
      {#each champs as c (c.cle)}
        <label class:large={!c.nombre} class:change={modifies.includes(c)}>
          <span>{c.libelle}</span>
          <input
            bind:value={saisies[c.cle]}
            inputmode={c.nombre ? "numeric" : "text"}
            placeholder={commune(c.cle) === null ? "Valeurs différentes" : ""}
            spellcheck="false"
            autocomplete="off"
          />
        </label>
      {/each}
    </form>
    <p>Ces informations sont écrites dans {plusieurs ? "les fichiers" : "le fichier"}. Le son reste identique.</p>
    {#snippet pied()}
      {#if invalide}<span class="alerte">Année et numéros : chiffres uniquement.</span>{/if}
      <button class="puce" onclick={fermer}>Annuler</button>
      <button class="bouton accent" type="submit" form="infos" disabled={!modifies.length || invalide || enCours}>
        {enCours ? "Écriture…" : "Enregistrer"}
      </button>
    {/snippet}
  </Dialogue>
{/if}

<style>
  form {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 14px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  label.large {
    grid-column: 1 / -1;
  }
  label span {
    font-size: 13px;
    font-weight: 600;
    color: var(--texte-doux);
  }
  input {
    width: 100%;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--bord);
    background: rgb(0 0 0 / 0.28);
    color: var(--texte);
    font: inherit;
    font-size: 14px;
    outline: none;
  }
  input:focus,
  .change input {
    border-color: var(--accent);
  }
  p {
    margin-top: 16px;
    font-size: 13px;
    color: var(--texte-doux);
  }
  .alerte {
    margin-right: auto;
    font-size: 13px;
    color: #fbbf24;
  }
</style>
