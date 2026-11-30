export interface Notification {
  id: number;
  texte: string;
  type: "info" | "erreur";
}

let suivant = 0;

export const notifications = $state<{ liste: Notification[] }>({ liste: [] });

export function notifier(texte: string, type: Notification["type"] = "info", duree = 3200) {
  const id = ++suivant;
  notifications.liste.push({ id, texte, type });
  setTimeout(() => {
    notifications.liste = notifications.liste.filter((n) => n.id !== id);
  }, duree);
}

export function erreur(e: unknown) {
  notifier(String(e), "erreur", 5000);
}
