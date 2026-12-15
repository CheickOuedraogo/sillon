export interface Notification {
  id: number;
  cle: string;
  texte: string;
  type: "info" | "erreur";
  /** Bouton facultatif, par exemple « Annuler ». */
  action?: { libelle: string; faire: () => void };
}

/** Nombre maximal de messages affichés à la fois. */
const MAXIMUM = 3;

let suivant = 0;
const minuteries = new Map<number, ReturnType<typeof setTimeout>>();

export const notifications = $state<{ liste: Notification[] }>({ liste: [] });

export function retirer(id: number) {
  clearTimeout(minuteries.get(id));
  minuteries.delete(id);
  notifications.liste = notifications.liste.filter((n) => n.id !== id);
}

/** Deux messages de même clé ne s'empilent pas : le second remplace le premier. */
export function notifier(
  texte: string,
  type: Notification["type"] = "info",
  duree = 3200,
  cle = texte,
  action?: Notification["action"],
) {
  let n = notifications.liste.find((x) => x.cle === cle);
  if (n) {
    Object.assign(n, { texte, type, action });
    clearTimeout(minuteries.get(n.id));
  } else {
    n = { id: ++suivant, cle, texte, type, action };
    notifications.liste.push(n);
    if (notifications.liste.length > MAXIMUM) retirer(notifications.liste[0].id);
  }
  const { id } = n;
  minuteries.set(id, setTimeout(() => retirer(id), duree));
}

/** Message accompagné d'un bouton « Annuler ». */
export function notifierAnnulable(texte: string, annuler: () => void) {
  notifier(texte, "info", 7000, texte, { libelle: "Annuler", faire: annuler });
}

export function erreur(e: unknown) {
  notifier(String(e), "erreur", 5000);
}
