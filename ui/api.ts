import { tr, locale } from "./i18n";
import { invoke } from "@tauri-apps/api/core";
export type Instance = {
  source?: { site: string; pack: string; release: string };
  id: string;
  name: string;
  version: string;
  loader: string;
  seconds: number;
  last?: number;
  pin?: boolean;
  group?: string;
  ram: number;
  autoJava?: boolean;
  gc?: string;
  adaptive?: boolean;
  compact?: boolean;
  gcLog?: boolean;
  java: string;
  width: number;
  height: number;
};
export type Library = {
  profiles: string[];
  instances: Instance[];
  archived: string[];
};
export type Mod = {
  id: string;
  file: string;
  title: string;
  version: string;
  icon: string | null;
  active: boolean;
  deps: string[];
  warning: string;
};
export type Args = Record<
  string,
  string | boolean | number | { name: string; ip: string }[]
>;
export function call<T = string>(op: string, id = "", args: Args = {}) {
  return invoke<T>("request", { op, id, args, locale });
}
export function hours(s: number) {
  return (
    Math.floor(s / 3600) + tr("h") + Math.floor((s % 3600) / 60) + tr("min")
  );
}
export type Run = (
  op: string,
  data?: Args,
  refresh?: boolean,
  instance?: string,
) => Promise<boolean>;
export type Screen = {
  i: Instance;
  run: Run;
  notify: (s: string) => void;
  busy: boolean;
  go: (page: string) => void;
};
export type FileVersion = {
  filename: string;
  version: string;
  type: string;
  hashes: { sha512: string };
  deps: string[];
  old?: string;
  url: string;
};
export type Overview = {
  count: number;
  packs: number;
  shaders: number;
  shots: number;
  iris: { active: boolean | null; pack: string };
  worlds: { name: string; date: number; icon?: string }[];
  components: { id: string; version: string }[];
};
export type Launch = (
  id?: string,
  target?: { server?: string; world?: string },
) => void;
export function dateLabel(n?: number) {
  return n
    ? new Date(n > 1e12 ? n : n * 1000).toLocaleString(locale, {
        hour: "2-digit",
        minute: "2-digit",
        day: "2-digit",
        month: "2-digit",
        year: "numeric",
      })
    : tr("never_played");
}
