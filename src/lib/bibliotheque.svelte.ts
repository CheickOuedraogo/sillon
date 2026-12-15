// État de la bibliothèque : pistes, albums, artistes, playlists et dossiers.
import { api, evenements } from "./api";
import { erreur, notifier, notifierAnnulable } from "./notifications.svelte";
import { pluriel, regrouperAlbums, regrouperArtistes } from "./outils";
import type { Album, Artiste, Modifications, Piste, Playlist, Progression } from "./types";

/** Délai minimal entre deux analyses déclenchées par le retour sur la fenêtre. */
const INTERVALLE_ANALYSE = 2 * 60_000;

class Bibliotheque {
  #derniereAnalyse = 0;

  pistes = $state<Piste[]>([]);
  playlists = $state<Playlist[]>([]);
  dossiers = $state<string[]>([]);
  progression = $state<Progression | null>(null);
  chargee = $state(false);

  parId = $derived(new Map(this.pistes.map((p) => [p.id, p])));
  albums = $derived<Album[]>(regrouperAlbums(this.pistes));
  albumParCle = $derived(new Map(this.albums.map((a) => [a.cle, a])));
  artistes = $derived<Artiste[]>(regrouperArtistes(this.pistes, this.albums));
  favoris = $derived(this.pistes.filter((p) => p.favori));

  async initialiser() {
    // Pendant l'analyse, les titres déjà lus s'affichent au fur et à mesure.
    let dernierAffichage = 0;
    await evenements.progression((p) => {
      this.progression = p;
      if (!p.termine && Date.now() - dernierAffichage > 2000) {
        dernierAffichage = Date.now();
        this.recharger().catch(erreur);
      }
    });
    await evenements.scanTermine(async (b) => {
      this.progression = null;
      this.#derniereAnalyse = Date.now();
      if (b.indisponibles) {
        notifier(
          `${pluriel(b.indisponibles, "dossier introuvable ou vide", "dossiers introuvables ou vides")} : ses titres sont conservés`,
          "erreur",
          6000,
          "indisponibles",
        );
      }
      // Sans changement, inutile de tout recalculer.
      if (b.ajoutees + b.misesAJour + b.supprimees > 0) {
        await this.recharger();
        notifier(
          `Bibliothèque à jour : ${pluriel(b.ajoutees, "ajout")}, ${pluriel(b.supprimees, "suppression")}` +
            (b.erreurs ? `, ${pluriel(b.erreurs, "fichier illisible", "fichiers illisibles")}` : ""),
        );
      }
    });
    await evenements.scanErreur((m) => {
      this.progression = null;
      erreur(m);
    });
    await this.recharger();
    this.chargee = true;
    if (this.dossiers.length) this.scanner();
    // Les fichiers ajoutés entre-temps apparaissent au retour sur la fenêtre.
    window.addEventListener("focus", () => {
      const recente = Date.now() - this.#derniereAnalyse < INTERVALLE_ANALYSE;
      if (this.dossiers.length && !this.progression && !recente) this.scanner();
    });
  }

  async recharger() {
    const [pistes, playlists, dossiers] = await Promise.all([
      api.listerPistes(),
      api.listerPlaylists(),
      api.listerDossiers(),
    ]);
    this.pistes = pistes;
    this.playlists = playlists;
    this.dossiers = dossiers;
  }

  async scanner() {
    try {
      if (await api.scanner()) this.progression = { traites: 0, total: 0, termine: false };
    } catch (e) {
      erreur(e);
    }
  }

  async ajouterDossier(chemin: string) {
    try {
      await api.ajouterDossier(chemin);
      this.dossiers = await api.listerDossiers();
      await this.scanner();
    } catch (e) {
      erreur(e);
    }
  }

  async retirerDossier(chemin: string) {
    try {
      await api.retirerDossier(chemin);
      await this.recharger();
    } catch (e) {
      erreur(e);
    }
  }

  async noter(ids: number[], note: number) {
    try {
      await api.noter(ids, note);
      const choisis = new Set(ids);
      for (const p of this.pistes) if (choisis.has(p.id)) p.note = note;
    } catch (e) {
      erreur(e);
    }
  }

  async basculerFavori(id: number) {
    try {
      const favori = await api.basculerFavori(id);
      const p = this.pistes.find((x) => x.id === id);
      if (p) p.favori = favori;
      notifier(favori ? "Ajouté aux titres likés" : "Retiré des titres likés", "info", 2200, "favori");
    } catch (e) {
      erreur(e);
    }
  }

  async compterLecture(id: number) {
    try {
      await api.compterLecture(id);
    } catch (e) {
      return erreur(e);
    }
    const p = this.pistes.find((x) => x.id === id);
    if (p) {
      p.lectures++;
      p.derniereLecture = Math.floor(Date.now() / 1000);
    }
  }

  /** Écrit les métadonnées dans les fichiers ; renvoie le nombre de réussites. */
  async modifier(ids: number[], modifications: Modifications): Promise<number> {
    const relues = new Map<number, Piste>();
    let echec: unknown = null;
    for (const id of ids) {
      try {
        relues.set(id, await api.modifierEtiquettes(id, modifications));
      } catch (e) {
        echec = e;
      }
    }
    if (relues.size) this.pistes = this.pistes.map((p) => relues.get(p.id) ?? p);
    if (echec) erreur(ids.length > 1 ? `${pluriel(ids.length - relues.size, "fichier")} non modifiés : ${echec}` : echec);
    return relues.size;
  }

  async afficherDansDossier(id: number) {
    try {
      await api.afficherDansDossier(id);
    } catch (e) {
      erreur(e);
    }
  }

  pistesDe(ids: number[]): Piste[] {
    return ids.map((id) => this.parId.get(id)).filter((p): p is Piste => !!p);
  }

  // ---- Playlists -----------------------------------------------------------

  async creerPlaylist(nom?: string, pistes: number[] = []): Promise<Playlist | null> {
    try {
      const pl = await api.creerPlaylist(nom ?? `Ma playlist n° ${this.playlists.length + 1}`);
      if (pistes.length) {
        await api.definirPistesPlaylist(pl.id, pistes);
        pl.pistes = pistes;
      }
      this.playlists.push(pl);
      return pl;
    } catch (e) {
      erreur(e);
      return null;
    }
  }

  async renommerPlaylist(id: number, nom: string) {
    try {
      await api.renommerPlaylist(id, nom);
      const pl = this.playlists.find((p) => p.id === id);
      if (pl) pl.nom = nom.trim();
    } catch (e) {
      erreur(e);
    }
  }

  async supprimerPlaylist(id: number) {
    try {
      await api.supprimerPlaylist(id);
      this.playlists = this.playlists.filter((p) => p.id !== id);
    } catch (e) {
      erreur(e);
    }
  }

  async definirPistes(id: number, pistes: number[]) {
    const pl = this.playlists.find((p) => p.id === id);
    if (!pl) return;
    const avant = pl.pistes;
    pl.pistes = pistes;
    try {
      await api.definirPistesPlaylist(id, pistes);
    } catch (e) {
      pl.pistes = avant;
      erreur(e);
    }
  }

  async ajouterAPlaylist(id: number, pistes: number[]) {
    const pl = this.playlists.find((p) => p.id === id);
    if (!pl) return;
    await this.definirPistes(id, [...pl.pistes, ...pistes]);
    notifier(`Ajouté à « ${pl.nom} »`);
  }

  async retirerDePlaylist(id: number, positions: number[]) {
    const pl = this.playlists.find((p) => p.id === id);
    if (!pl || !positions.length) return;
    const avant = [...pl.pistes];
    const retirees = new Set(positions);
    await this.definirPistes(id, avant.filter((_, i) => !retirees.has(i)));
    notifierAnnulable(`${pluriel(retirees.size, "titre retiré", "titres retirés")} de « ${pl.nom} »`, () =>
      this.definirPistes(id, avant),
    );
  }
}

export const bibliotheque = new Bibliotheque();
