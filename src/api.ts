import { invoke } from "@tauri-apps/api/core";

export type Kind = "torrents" | "webdl" | "usenet";
export const labels: Record<Kind, string> = {
  torrents: "Torrents",
  webdl: "WebDL",
  usenet: "Usenet",
};
export interface Settings {
  interval: number;
  paused: boolean;
  tray_pause: boolean;
  exit_on_close: boolean;
  player: string;
  aria2: string;
  directory: string;
}
type Maybe<T> = T | null;
export interface TaskFile {
  id: Maybe<number>;
  name: Maybe<string>;
  short_name: Maybe<string>;
  size: Maybe<number>;
}
export interface Task {
  id: Maybe<number>;
  name: Maybe<string>;
  name_override: Maybe<string>;
  size: Maybe<number>;
  download_state: Maybe<string>;
  progress: Maybe<number>;
  download_speed: Maybe<number>;
  active: Maybe<boolean>;
  eta: Maybe<number>;
  cached: Maybe<boolean>;
  download_finished: Maybe<boolean>;
  download_present: Maybe<boolean>;
  files: Maybe<(TaskFile | null)[]>;
  created_at: Maybe<string>;
  queued: boolean;
}
export interface Rate {
  until: number;
  remaining: Maybe<number>;
  reset: Maybe<number>;
}
export interface Account {
  plan: Maybe<number>;
  is_subscribed: Maybe<boolean>;
  premium_expires_at: Maybe<string>;
}
export interface Usage {
  total_downloaded: Maybe<number>;
  airlock_storage_limit: Maybe<number>;
}
export interface Source {
  type: "file" | "link";
  value: string;
}
export interface Selection {
  kind: Kind;
  id: number;
  file_id: number | null;
}
export const api = {
  preferences: () => invoke<Settings>("preferences"),
  savePreferences: (settings: Settings) =>
    invoke<void>("save_preferences", { settings }),
  disconnect: () => invoke<void>("disconnect"),
  hasKey: () => invoke<boolean>("has_key"),
  saveKey: (value: string) => invoke<Account>("save_key", { value }),
  test: () => invoke<Account>("test_connection"),
  usage: () => invoke<Usage>("usage"),
  rate: () => invoke<Rate>("rate_state"),
  visible: () => invoke<boolean>("window_visible"),
  tasks: (kind: Kind, fresh: boolean) =>
    invoke<Task[]>("tasks", { kind, fresh }),
  check: (kind: Kind, source: Source) =>
    invoke<boolean>("check_cache", { kind, source }),
  create: (kind: Kind, source: Source, cachedOnly: boolean) =>
    invoke<void>("create_task", { kind, source, cachedOnly }),
  control: (
    kind: Kind,
    id: number,
    queued: boolean,
    operation: "start" | "delete",
  ) => invoke<void>("control_task", { kind, id, queued, operation }),
  link: (selection: Selection) => invoke<string>("direct_link", { selection }),
  play: (selection: Selection) => invoke<void>("open_in_player", { selection }),
  download: (selection: Selection, suggestedName: string) =>
    invoke<void>("send_to_aria2", { selection, suggestedName }),
};
export function message(error: unknown) {
  const text = String(error);
  if (text === "UNAUTHORIZED") return "Invalid API key. Update it in Settings.";
  if (text === "NO_KEY") return "Add your API key in Settings.";
  if (text === "RATE_LIMIT")
    return "Rate limit reached. Wait for the countdown.";
  if (/https?:\/\/|authorization|bearer\s|token=/i.test(text))
    return "The request failed. Please try again.";
  return text;
}
