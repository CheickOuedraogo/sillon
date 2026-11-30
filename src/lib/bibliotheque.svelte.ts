// État de la bibliothèque : pistes, albums, artistes, playlists et dossiers.
import { api, evenements } from "./api";
import { erreur, notifier } from "./notifications.svelte";
import { pluriel, regrouperAlbums, regrouperArtistes } from "./outils";
import type { Album, Artiste, Piste, Playlist, Progression } from "./types";

class Bibliotheque {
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
      await this.recharger();
      const changements = b.ajoutees + b.misesAJour + b.supprimees;
      if (changements > 0) {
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

  /** Incrémente localement le compteur d'écoutes (le backend le fait déjà). */
  compterLecture(id: number) {
    const p = this.pistes.find((x) => x.id === id);
    if (p) {
      p.lectures++;
      p.derniereLecture = Math.floor(Date.now() / 1000);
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

  async retirerDePlaylist(id: number, position: number) {
    const pl = this.playlists.find((p) => p.id === id);
    if (!pl) return;
    await this.definirPistes(id, pl.pistes.filter((_, i) => i !== position));
  }
}

export const bibliotheque = new Bibliotheque();
