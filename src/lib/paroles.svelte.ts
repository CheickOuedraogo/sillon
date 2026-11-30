// État des paroles du titre en cours : lecture locale, recherche et sauvegarde.
import { api } from "./api";
import { analyserLrc } from "./lrc";
import { erreur, notifier } from "./notifications.svelte";
import type { Candidat, Paroles, Piste } from "./types";

class GestionParoles {
  pisteId = $state<number | null>(null);
  paroles = $state<Paroles | null>(null);
  chargement = $state(false);

  /** `null` tant qu'aucune recherche n'a été lancée pour ce titre. */
  candidats = $state<Candidat[] | null>(null);
  recherche = $state(false);
  /** Candidat affiché en aperçu avant d'être choisi. */
  apercu = $state<Candidat | null>(null);

  affichees = $derived(this.apercu ?? this.paroles);
  lignes = $derived(this.affichees?.synchronisees ? analyserLrc(this.affichees.synchronisees) : []);
  decalage = $derived(this.apercu ? 0 : (this.paroles?.decalage ?? 0));

  async charger(id: number | null) {
    if (id === this.pisteId) return;
    this.pisteId = id;
    this.paroles = null;
    this.candidats = null;
    this.apercu = null;
    this.recherche = false;
    if (id == null) return;
    this.chargement = true;
    try {
      const p = await api.parolesLocales(id);
      if (this.pisteId === id) this.paroles = p;
    } catch (e) {
      erreur(e);
    } finally {
      if (this.pisteId === id) this.chargement = false;
    }
  }

  async chercher(piste: Piste, titre = piste.titre, artiste = piste.artiste) {
    this.recherche = true;
    this.apercu = null;
    try {
      const resultats = await api.chercherParoles(piste.id, titre, artiste);
      // Le titre a pu changer pendant la requête.
      if (this.pisteId !== piste.id) return;
      this.candidats = resultats;
      this.apercu = resultats.find((c) => !c.instrumental) ?? null;
    } catch (e) {
      erreur(e);
    } finally {
      if (this.pisteId === piste.id) this.recherche = false;
    }
  }

  fermerRecherche() {
    this.candidats = null;
    this.apercu = null;
  }

  /** Retient un candidat et l'écrit aussitôt dans le fichier audio. */
  async choisir(c: Candidat) {
    const id = this.pisteId;
    if (id == null) return;
    try {
      await api.enregistrerParoles(id, c.synchronisees, c.texte, c.source);
    } catch (e) {
      return erreur(e);
    }
    this.paroles = {
      synchronisees: c.synchronisees,
      texte: c.texte,
      origine: "enregistrees",
      source: c.source,
      decalage: 0,
    };
    this.fermerRecherche();
    try {
      await api.integrerParoles(id);
      notifier("Paroles téléchargées et intégrées au fichier");
    } catch (e) {
      // Vidéo, format sans métadonnées, fichier protégé : elles restent dans Sillon.
      notifier(`Paroles gardées dans Sillon, sans intégration : ${e}`, "erreur", 6000);
    }
  }

  async decaler(delta: number) {
    if (this.pisteId == null || !this.paroles) return;
    const valeur = Math.round((this.paroles.decalage + delta) * 10) / 10;
    try {
      await api.decalerParoles(this.pisteId, valeur);
      this.paroles = { ...this.paroles, origine: "enregistrees", decalage: valeur };
    } catch (e) {
      erreur(e);
    }
  }

  async oublier() {
    const id = this.pisteId;
    if (id == null) return;
    try {
      await api.supprimerParoles(id);
      this.pisteId = null;
      await this.charger(id);
    } catch (e) {
      erreur(e);
    }
  }

  async exporter() {
    const id = this.pisteId;
    if (id == null) return;
    try {
      let chemin: string;
      try {
        chemin = await api.exporterParoles(id, false);
      } catch (e) {
        if (e !== "existe-deja") throw e;
        if (!(await confirmer("Un fichier .lrc existe déjà à côté de ce morceau. Le remplacer ?"))) return;
        chemin = await api.exporterParoles(id, true);
      }
      notifier(`Fichier créé : ${chemin}`, "info", 5000);
    } catch (e) {
      erreur(e);
    }
  }

  async integrer() {
    const id = this.pisteId;
    if (id == null) return;
    const accord = await confirmer(
      "Écrire les paroles dans le fichier audio ?\nSes métadonnées seront modifiées (le son reste identique).",
    );
    if (!accord) return;
    try {
      await api.integrerParoles(id);
      notifier("Paroles intégrées au fichier audio");
    } catch (e) {
      erreur(e);
    }
  }
}

/** Boîte de confirmation maison : `window.confirm` n'est pas fiable dans une WebView. */
export const confirmation = $state<{ message: string | null; repondre: (ok: boolean) => void }>({
  message: null,
  repondre: () => {},
});

export function confirmer(message: string): Promise<boolean> {
  confirmation.repondre(false);
  return new Promise((resoudre) => {
    confirmation.message = message;
    confirmation.repondre = (ok) => {
      confirmation.message = null;
      confirmation.repondre = () => {};
      resoudre(ok);
    };
  });
}

export const paroles = new GestionParoles();
