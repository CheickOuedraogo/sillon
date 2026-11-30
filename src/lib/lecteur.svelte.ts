// Lecture : file d'attente, aléatoire, répétition, volume, minuterie.
// Le moteur Rust ne joue qu'une piste ; tout l'enchaînement est décidé ici.
import { api, evenements } from "./api";
import { bibliotheque } from "./bibliotheque.svelte";
import { erreur, notifier } from "./notifications.svelte";
import { melanger } from "./outils";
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

  async initialiser() {
    await evenements.etat((e) => {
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
    this.fileOriginale = ids;
    this.source = source;
    if (this.aleatoire) {
      const premier = ids[depart];
      this.file = [premier, ...melanger(ids.filter((_, i) => i !== depart))];
      this.index = 0;
    } else {
      this.file = [...ids];
      this.index = depart;
    }
    await this.#chargerCourante(true);
  }

  async lireAleatoire(pistes: Piste[], source = "") {
    if (!pistes.length) return;
    this.aleatoire = true;
    await this.lireListe(pistes, Math.floor(Math.random() * pistes.length), source);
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
      this.index = 0;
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
      this.file = courant != null ? [courant, ...melanger(reste)] : melanger(reste);
      this.index = courant != null ? 0 : -1;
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
    try {
      await api.lire(id, position, demarrer);
      if (demarrer) bibliotheque.compterLecture(id);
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
    if (this.index >= this.file.length - 1 && this.repetition !== "tout") {
      this.enLecture = false;
      return;
    }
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
