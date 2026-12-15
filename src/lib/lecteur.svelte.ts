// Lecture : file d'attente, aléatoire, répétition, volume, minuterie.
// Le moteur Rust ne joue qu'une piste ; tout l'enchaînement est décidé ici.
import { api, evenements } from "./api";
import { bibliotheque } from "./bibliotheque.svelte";
import { melangerPistes } from "./melange";
import { erreur, notifier, notifierAnnulable } from "./notifications.svelte";
import { nomLibre, radio, seuilEcoute } from "./outils";
import { reglages } from "./reglages.svelte";
import type { Piste, Repetition } from "./types";

const CLE_SESSION = "sillon:session";

interface Session {
  file: number[];
  fileOriginale: number[];
  index: number;
  source: string;
  position: number;
  volume: number;
  aleatoire: boolean;
  repetition: Repetition;
}

class Lecteur {
  /** Ordre de lecture effectif (mélangé si l'aléatoire est actif). */
  file = $state<number[]>([]);
  /** Ordre d'origine, pour revenir en arrière quand on coupe l'aléatoire. */
  fileOriginale = $state<number[]>([]);
  index = $state(-1);
  source = $state("");

  enLecture = $state(false);
  position = $state(0);
  duree = $state(0);
  volume = $state(0.8);
  muet = $state(false);
  aleatoire = $state(false);
  /** Augmente à chaque nouveau mélange : les listes affichées remontent en haut. */
  melanges = $state(0);
  repetition = $state<Repetition>("non");

  /** Minuterie de sommeil : horodatage de fin, ou "fin" pour la fin du titre. */
  minuterie = $state<number | "fin" | null>(null);

  pisteId = $derived(this.index >= 0 ? (this.file[this.index] ?? null) : null);
  piste = $derived<Piste | null>(this.pisteId != null ? (bibliotheque.parId.get(this.pisteId) ?? null) : null);
  aSuivre = $derived(bibliotheque.pistesDe(this.file.slice(this.index + 1)));

  // Interpolation locale de la position entre deux évènements du moteur.
  #base = 0;
  #horodatage = 0;
  #animation = 0;
  #dernierEnregistrement = 0;
  #minuterieId: ReturnType<typeof setTimeout> | null = null;
  /** Mélange remplacé par le dernier, pour pouvoir y revenir. */
  #melangePrecedent: { file: number[]; index: number; source: string } | null = null;

  // Temps réellement écouté du titre en cours : un titre sauté ne compte pas.
  #ecoute = 0;
  #ecouteComptee = false;

  async initialiser() {
    await evenements.etat((e) => {
      if (this.enLecture && e.enLecture && e.pisteId === this.pisteId) this.#mesurerEcoute();
      this.enLecture = e.enLecture;
      this.duree = e.duree || this.duree;
      this.#base = e.position;
      this.#horodatage = performance.now();
      this.position = e.position;
      if (e.enLecture) this.#animer();
      if (performance.now() - this.#dernierEnregistrement > 5000) this.enregistrer();
    });
    await evenements.fin(() => this.#finDePiste());
    await evenements.erreurLecture((m) => erreur(m));
    await evenements.media((action) => this.#commandeMedia(action));

    this.restaurer();
    window.addEventListener("beforeunload", () => this.enregistrer());
  }

  /** Appelée à chaque nouvelle de l'état, soit environ quatre fois par seconde. */
  #mesurerEcoute() {
    this.#ecoute += Math.min(1, (performance.now() - this.#horodatage) / 1000);
    if (this.#ecouteComptee || this.pisteId == null || this.#ecoute < seuilEcoute(this.duree)) return;
    this.#ecouteComptee = true;
    bibliotheque.compterLecture(this.pisteId);
  }

  #animer() {
    cancelAnimationFrame(this.#animation);
    const etape = () => {
      if (!this.enLecture) return;
      const ecoule = (performance.now() - this.#horodatage) / 1000;
      this.position = Math.min(this.#base + ecoule, this.duree || Infinity);
      this.#animation = requestAnimationFrame(etape);
    };
    this.#animation = requestAnimationFrame(etape);
  }

  // ---- Contrôle de la file ---------------------------------------------------

  /** Remplace la file par une liste et lance la lecture à partir de `depart`. */
  async lireListe(pistes: Piste[], depart = 0, source = "") {
    if (!pistes.length) return;
    const ids = pistes.map((p) => p.id);
    const remelange = this.#remelange(source);
    this.fileOriginale = ids;
    this.source = source;
    if (this.aleatoire) {
      this.#nouveauMelange(this.#melanger(ids.filter((_, i) => i !== depart), ids[depart]), remelange);
    } else {
      this.file = [...ids];
      this.index = depart;
    }
    await this.#chargerCourante(true);
  }

  /** Lance une liste mélangée ; le premier titre profite aussi de la pondération. */
  async lireAleatoire(pistes: Piste[], source = "") {
    if (!pistes.length) return;
    const remelange = this.#remelange(source);
    this.aleatoire = true;
    const ids = pistes.map((p) => p.id);
    this.fileOriginale = ids;
    this.source = source;
    this.#nouveauMelange(this.#melanger(ids, null), remelange);
    await this.#chargerCourante(true);
  }

  /** Mélange des titres selon les réglages ; `premier` ouvre la liste. */
  #melanger(ids: number[], premier: number | null): number[] {
    const options = {
      ponderer: reglages.melangePondere,
      espacer: reglages.melangeEspace,
      parAlbums: reglages.melangeAlbums,
    };
    const pistes = bibliotheque.pistesDe(ids);
    const tete = premier != null ? (bibliotheque.parId.get(premier) ?? null) : null;
    return melangerPistes(pistes, options, tete).map((p) => p.id);
  }

  /** Vrai si la liste en cours est déjà mélangée et va l'être à nouveau. */
  #remelange(source: string): boolean {
    return this.aleatoire && this.source === source && this.file.length > 0;
  }

  /** Installe un nouvel ordre ; un remélange peut être annulé. */
  #nouveauMelange(file: number[], annulable: boolean) {
    if (annulable) {
      this.#melangePrecedent = { file: [...this.file], index: this.index, source: this.source };
      notifierAnnulable("Liste remélangée", () => this.annulerMelange());
    }
    this.file = file;
    this.index = 0;
    this.melanges++;
  }

  /** Revient au mélange précédent et au titre qui jouait alors. */
  async annulerMelange() {
    const avant = this.#melangePrecedent;
    if (!avant) return;
    this.#melangePrecedent = null;
    const courant = this.pisteId;
    this.file = avant.file;
    this.index = avant.index;
    this.source = avant.source;
    this.aleatoire = true;
    this.melanges++;
    if (this.pisteId !== courant) await this.#chargerCourante(true);
    else this.enregistrer();
  }

  /** Fige l'ordre de lecture actuel dans une nouvelle playlist. */
  async enregistrerLeMelange() {
    const nom = nomLibre(`Mélange · ${this.source.replace(/^[^·]*· /, "") || "Sillon"}`, bibliotheque.playlists.map((p) => p.nom));
    const pl = await bibliotheque.creerPlaylist(nom, [...this.file]);
    if (pl) notifier(`Mélange enregistré dans « ${pl.nom} »`);
    return pl;
  }

  /** Enchaîne des titres proches de celui-ci. */
  async lancerRadio(graine: Piste) {
    // L'ordre est déjà composé : l'aléatoire le déferait.
    this.aleatoire = false;
    await this.lireListe([graine, ...radio(graine, bibliotheque.pistes)], 0, `Radio · ${graine.titre}`);
  }

  async enregistrerLaFile() {
    const nom = nomLibre("File d'attente", bibliotheque.playlists.map((p) => p.nom));
    const pl = await bibliotheque.creerPlaylist(nom, [...this.file]);
    if (pl) notifier(`File enregistrée dans « ${pl.nom} »`);
    return pl;
  }

  /** Complète la file avec des titres proches ; faux s'il n'y a rien à ajouter. */
  #prolonger(): boolean {
    if (!reglages.lectureContinue || !this.piste) return false;
    const suite = radio(this.piste, bibliotheque.pistes, 20, new Set(this.file)).map((p) => p.id);
    this.file.push(...suite);
    this.fileOriginale.push(...suite);
    return suite.length > 0;
  }

  lireEnsuite(pistes: Piste[]) {
    const ids = pistes.map((p) => p.id);
    if (this.index < 0) return void this.lireListe(pistes);
    this.file.splice(this.index + 1, 0, ...ids);
    this.fileOriginale.push(...ids);
    notifier(pistes.length > 1 ? `${pistes.length} titres lus ensuite` : "Sera lu ensuite");
    this.enregistrer();
  }

  ajouterALaFile(pistes: Piste[]) {
    const ids = pistes.map((p) => p.id);
    if (this.index < 0) return void this.lireListe(pistes);
    this.file.push(...ids);
    this.fileOriginale.push(...ids);
    notifier(pistes.length > 1 ? `${pistes.length} titres ajoutés à la file` : "Ajouté à la file d'attente");
    this.enregistrer();
  }

  retirerDeLaFile(indexFile: number) {
    if (indexFile === this.index) return;
    this.file.splice(indexFile, 1);
    if (indexFile < this.index) this.index--;
    this.enregistrer();
  }

  deplacerDansLaFile(de: number, vers: number) {
    if (de === this.index || vers <= this.index) return;
    const [id] = this.file.splice(de, 1);
    this.file.splice(vers, 0, id);
    this.enregistrer();
  }

  viderLaSuite() {
    this.file = this.file.slice(0, this.index + 1);
    this.enregistrer();
  }

  async allerA(indexFile: number) {
    if (indexFile < 0 || indexFile >= this.file.length) return;
    this.index = indexFile;
    await this.#chargerCourante(true);
  }

  // ---- Transport -------------------------------------------------------------

  async basculer() {
    if (this.pisteId == null) {
      // Rien en cours : on lance toute la bibliothèque.
      return this.lireListe(bibliotheque.pistes, 0, "Tous les titres");
    }
    try {
      if (this.enLecture) await api.pause();
      else if (this.position >= this.duree - 0.5 && this.duree > 0) await this.#chargerCourante(true);
      else {
        const etat = await api.etatLecteur();
        // Après un redémarrage, le moteur n'a encore rien chargé.
        if (etat.pisteId !== this.pisteId) await api.lire(this.pisteId, this.position, true);
        else await api.reprendre();
      }
    } catch (e) {
      erreur(e);
    }
  }

  async suivant() {
    if (!this.file.length) return;
    if (this.index < this.file.length - 1) {
      this.index++;
    } else if (this.repetition === "tout") {
      // Chaque tour a son propre ordre, sans rejouer d'affilée le dernier titre.
      if (this.aleatoire && this.file.length > 1) {
        const dernier = this.file[this.index];
        const ordre = this.#melanger(this.file, null);
        if (ordre[0] === dernier) ordre.push(ordre.shift()!);
        this.#nouveauMelange(ordre, false);
      } else {
        this.index = 0;
      }
    } else if (this.#prolonger()) {
      this.index++;
    } else {
      await api.pause();
      return;
    }
    await this.#chargerCourante(true);
  }

  async precedent() {
    if (!this.file.length) return;
    if (this.position > 3 || this.index === 0) {
      await this.chercher(0);
      return;
    }
    this.index--;
    await this.#chargerCourante(true);
  }

  async chercher(secondes: number) {
    const cible = Math.max(0, Math.min(secondes, this.duree || secondes));
    this.position = cible;
    this.#base = cible;
    this.#horodatage = performance.now();
    try {
      const etat = await api.etatLecteur();
      if (this.pisteId != null && etat.pisteId !== this.pisteId) {
        await api.lire(this.pisteId, cible, false);
      } else {
        await api.chercher(cible);
      }
    } catch (e) {
      erreur(e);
    }
  }

  async avancerDe(delta: number) {
    await this.chercher(this.position + delta);
  }

  async reglerVolume(v: number) {
    this.volume = Math.max(0, Math.min(1, v));
    this.muet = false;
    await api.reglerVolume(this.volume);
    this.enregistrer();
  }

  async basculerMuet() {
    this.muet = !this.muet;
    await api.reglerVolume(this.muet ? 0 : this.volume);
  }

  basculerAleatoire() {
    this.aleatoire = !this.aleatoire;
    const courant = this.pisteId;
    if (this.aleatoire) {
      const reste = this.file.filter((_, i) => i !== this.index);
      this.#nouveauMelange(this.#melanger(reste, courant), false);
      if (courant == null) this.index = -1;
    } else {
      // Reprend l'ordre d'origine, en gardant les ajouts faits entre-temps.
      const presents = new Set(this.file);
      const ordre = this.fileOriginale.filter((id) => presents.has(id));
      this.file = ordre;
      this.index = courant != null ? Math.max(0, ordre.indexOf(courant)) : -1;
    }
    this.enregistrer();
  }

  basculerRepetition() {
    const suite: Record<Repetition, Repetition> = { non: "tout", tout: "une", une: "non" };
    this.repetition = suite[this.repetition];
    this.enregistrer();
  }

  // ---- Minuterie de sommeil --------------------------------------------------

  programmerMinuterie(minutes: number | "fin" | null) {
    if (this.#minuterieId) clearTimeout(this.#minuterieId);
    this.#minuterieId = null;
    if (minutes === null) {
      this.minuterie = null;
      notifier("Minuterie désactivée");
    } else if (minutes === "fin") {
      this.minuterie = "fin";
      notifier("La lecture s'arrêtera à la fin du titre");
    } else {
      this.minuterie = Date.now() + minutes * 60_000;
      this.#minuterieId = setTimeout(() => {
        this.minuterie = null;
        api.pause();
        notifier("Minuterie : lecture mise en pause");
      }, minutes * 60_000);
      notifier(`Arrêt de la lecture dans ${minutes} min`);
    }
  }

  // ---- Interne ---------------------------------------------------------------

  async #chargerCourante(demarrer: boolean, position = 0) {
    const id = this.pisteId;
    if (id == null) return;
    const piste = bibliotheque.parId.get(id);
    this.position = position;
    this.duree = piste?.duree ?? 0;
    this.#ecoute = 0;
    this.#ecouteComptee = false;
    try {
      await api.lire(id, position, demarrer);
    } catch (e) {
      erreur(e);
    }
    this.enregistrer();
  }

  async #finDePiste() {
    if (this.minuterie === "fin") {
      this.minuterie = null;
      notifier("Minuterie : fin du titre atteinte");
      return;
    }
    if (this.repetition === "une") {
      await this.#chargerCourante(true);
      return;
    }
    const derniere = this.index >= this.file.length - 1;
    // Le moteur publie lui-même l'arrêt, une fois le titre vraiment terminé.
    if (derniere && this.repetition !== "tout" && !this.#prolonger()) return;
    await this.suivant();
  }

  async #commandeMedia(action: string) {
    if (action.startsWith("position:")) {
      return this.chercher(Number(action.slice("position:".length)));
    }
    switch (action) {
      case "lecture":
        if (!this.enLecture) await this.basculer();
        break;
      case "pause":
        if (this.enLecture) await this.basculer();
        break;
      case "basculer":
        await this.basculer();
        break;
      case "suivant":
        await this.suivant();
        break;
      case "precedent":
        await this.precedent();
        break;
      case "arret":
        await api.pause();
        break;
    }
  }

  enregistrer() {
    this.#dernierEnregistrement = performance.now();
    const session: Session = {
      file: this.file,
      fileOriginale: this.fileOriginale,
      index: this.index,
      source: this.source,
      position: this.position,
      volume: this.volume,
      aleatoire: this.aleatoire,
      repetition: this.repetition,
    };
    try {
      localStorage.setItem(CLE_SESSION, JSON.stringify(session));
    } catch {
      // Stockage plein ou indisponible : la session ne sera simplement pas restaurée.
    }
  }

  restaurer() {
    let session: Partial<Session> = {};
    try {
      session = JSON.parse(localStorage.getItem(CLE_SESSION) ?? "{}");
    } catch {
      return;
    }
    const connus = (ids: unknown) =>
      Array.isArray(ids) ? ids.filter((id): id is number => bibliotheque.parId.has(id)) : [];
    this.volume = typeof session.volume === "number" ? session.volume : 0.8;
    this.aleatoire = !!session.aleatoire;
    this.repetition = session.repetition ?? "non";
    api.reglerVolume(this.volume);

    const file = connus(session.file);
    const courant = session.file?.[session.index ?? -1];
    this.file = file;
    this.fileOriginale = connus(session.fileOriginale);
    this.source = session.source ?? "";
    this.index = courant != null ? file.indexOf(courant) : -1;
    if (this.pisteId != null) {
      this.position = session.position ?? 0;
      this.duree = this.piste?.duree ?? 0;
    }
  }
}

export const lecteur = new Lecteur();
