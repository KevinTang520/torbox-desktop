import type { Task } from "./api";

export function downloading(task: Task) {
  if (task.queued || task.download_finished || task.progress === 1)
    return false;
  const state = task.download_state?.toLowerCase();
  return (
    (task.download_speed ?? 0) > 0 ||
    state === "downloading" ||
    (task.active === true &&
      !["seeding", "paused", "stalled", "completed"].includes(state ?? ""))
  );
}

export type Sample = { at: number; speed: number | null };
export function transferRate(rows: Task[]) {
  const active = rows.filter(downloading);
  if (!active.length) return 0;
  if (active.some((t) => t.download_speed == null)) return null;
  return active.reduce((sum, t) => sum + Math.max(0, t.download_speed ?? 0), 0);
}
