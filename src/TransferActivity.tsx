import { Activity } from "lucide-react";
import { downloading, transferRate, type Sample } from "./activity";
import type { Task } from "./api";
import { bytes } from "./widgets";

interface Props {
  hasKey: boolean;
  rows: Task[];
  samples: Sample[];
  updated: Date | null;
  busy: boolean;
  paused: boolean;
  wait: number;
  error: string;
  seconds: number;
  live: boolean;
  toggle: () => void;
}
export function ActivityPanel({
  hasKey,
  rows,
  samples,
  updated,
  busy,
  paused,
  wait,
  error,
  seconds,
  live,
  toggle,
}: Props) {
  const active = rows.filter(downloading).length;
  const speed = updated ? transferRate(rows) : null;
  const stamp = updated?.toLocaleTimeString("en-GB");
  const status = !hasKey
    ? "Connect in Settings to start"
    : wait
      ? "Rate limited"
      : paused
        ? "Paused"
        : busy
          ? "Sampling…"
          : error
            ? "Last request failed"
            : "Next sample in " + seconds + "s";
  const end = updated?.getTime() ?? 0;
  const recent = samples.filter((p) => p.at >= end - 120000);
  const peak = Math.max(1, ...recent.map((p) => p.speed ?? 0));
  let previous = 0;
  const line = recent
    .map((p) => {
      if (p.speed == null) {
        previous = 0;
        return "";
      }
      const command = previous && p.at - previous <= 35000 ? "L" : "M";
      previous = p.at;
      return (
        command +
        ((p.at - end + 120000) / 400).toFixed(1) +
        " " +
        (43 - (40 * p.speed) / peak).toFixed(1)
      );
    })
    .join(" ");
  return (
    <section className="activity-panel" aria-label="Transfer activity">
      <div className="activity-head">
        <h2>
          <Activity size={17} /> Transfer activity
        </h2>
        <button
          disabled={!hasKey}
          aria-pressed={live}
          title="Request fresh statistics every 5 seconds while visible"
          onClick={toggle}
        >
          Live mode {live ? "on" : "off"}
        </button>
      </div>
      <div className="activity-metrics">
        <div>
          <small>Download speed</small>
          <strong>{speed == null ? "—" : bytes(speed) + "/s"}</strong>
        </div>
        <div>
          <small>Downloading</small>
          <strong>{updated ? active : "—"}</strong>
        </div>
        <div>
          <small>Queued</small>
          <strong>{updated ? rows.filter((t) => t.queued).length : "—"}</strong>
        </div>
        <div className="history">
          <small>Speed history · 2 min</small>
          <svg
            role="img"
            aria-label="Recent sampled download speed"
            viewBox="0 0 300 46"
            preserveAspectRatio="none"
          >
            <path d="M0 44H300" stroke="#384346" />
            <path
              d={line}
              fill="none"
              stroke="#a4deca"
              strokeWidth="2"
              vectorEffect="non-scaling-stroke"
            />
            {recent
              .filter((p) => p.speed != null)
              .map((p) => (
                <circle
                  key={p.at}
                  cx={(p.at - end + 120000) / 400}
                  cy={43 - (40 * p.speed!) / peak}
                  r="1.8"
                  fill="#b5e9d7"
                />
              ))}
          </svg>
        </div>
      </div>
      <div className="activity-foot">
        <span>{stamp ? "Last sample " + stamp : "Awaiting first sample"}</span>
        <span>{status}</span>
      </div>
    </section>
  );
}
