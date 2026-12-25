import { call } from "./api";
export type Group =
  "release" | "snapshot" | "experiment" | "old_beta" | "old_alpha";
export type Games = {
  dates?: Record<string, string>;
  groups: Record<Group, string[]>;
  offline: boolean;
};
export type Builds = {
  items: { version: string; recommended: boolean; kind?: string }[];
  offline: boolean;
};
const gameKey = "lumen.games.6";
const loaderKey = "lumen.builds.6";
const interval = 3600000;
function stored<T>(key: string): T | undefined {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "null") ?? undefined;
  } catch {
    return undefined;
  }
}
function save(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    /* Disk cache in Rust remains available. */
  }
}
export const savedGames = () => stored<Games>(gameKey);
export function savedBuilds(loader: string, version: string) {
  const entry = stored<{ loader: string; version: string; data: Builds }>(
    loaderKey,
  );
  return entry?.loader === loader && entry.version === version
    ? entry.data
    : undefined;
}
const subscribers = new Set<(games?: Games) => void>();
let ongoing: Promise<void> | undefined,
  last = 0;
function sync() {
  if (ongoing) return ongoing;
  ongoing = call<Games>("versions")
    .then((data) => {
      if (!data.groups?.release?.length) throw Error("Empty catalog");
      last = data.offline ? 0 : Date.now();
      save(gameKey, data);
      subscribers.forEach((fn) => fn(data));
    })
    .catch(() => {
      last = 0;
      const old = savedGames();
      subscribers.forEach((fn) =>
        fn(old ? { ...old, offline: true } : undefined),
      );
    })
    .finally(() => {
      ongoing = undefined;
    });
  return ongoing;
}
export function subscribe(fn: (games?: Games) => void) {
  subscribers.add(fn);
  if (!last || Date.now() - last >= interval) void sync();
  else fn(savedGames());
  return () => {
    subscribers.delete(fn);
  };
}
export function backgroundCatalog() {
  const check = () => {
    if (!last || Date.now() - last >= interval) void sync();
  };
  const reconnect = () => {
    last = 0;
    void sync();
  };
  check();
  const timer = setInterval(check, 60000);
  window.addEventListener("online", reconnect);
  document.addEventListener("visibilitychange", check);
  return () => {
    clearInterval(timer);
    window.removeEventListener("online", reconnect);
    document.removeEventListener("visibilitychange", check);
  };
}
export async function builds(loader: string, version: string) {
  const data = await call<Builds>("loaders", "", { version, loader });
  save(loaderKey, { version, loader, data });
  return data;
}
