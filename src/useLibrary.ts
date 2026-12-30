import { useState, useEffect, useRef, useCallback } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  api,
  message,
  type Settings,
  type Kind,
  type Rate,
  type Task,
} from "./api";
import { downloading, transferRate, type Sample } from "./activity";
export function useLibrary(
  page: Kind | "settings",
  keyVersion: number,
  key: boolean,
  prefs: Settings | null,
) {
  const [visible, setVisible] = useState<boolean | null>(null),
    [rate, setRate] = useState<Rate>({
      until: 0,
      remaining: null,
      reset: null,
    }),
    [now, setNow] = useState(Date.now());
  const [rows, setRows] = useState<Task[]>([]),
    [busy, setBusy] = useState(false),
    [error, setError] = useState(""),
    [connected, setConnected] = useState(false),
    [updated, setUpdated] = useState<Date | null>(null);
  const [live, setLive] = useState(false),
    [samples, setSamples] = useState<Sample[]>([]);
  const tracking = useRef(false);
  const current = useRef({ page, keyVersion, key, prefs, visible, live });
  current.current = { page, keyVersion, key, prefs, visible, live };
  const flight = useRef(false),
    pending = useRef(false),
    mounted = useRef(false),
    until = useRef(0),
    next = useRef(0),
    invalid = useRef(false);
  useEffect(() => {
    mounted.current = true;
    let active = true,
      seen = false,
      budget = false;
    const apply = (r: Rate) => {
      if (active) {
        until.current = r.until;
        setRate(r);
        setNow(Date.now());
      }
    };
    const v = listen<boolean>("window-visibility", (e) => {
      seen = true;
      if (active) setVisible(e.payload);
    });
    const b = listen<Rate>("api-rate", (e) => {
      budget = true;
      apply(e.payload);
    });
    void v
      .then(() => api.visible())
      .then((x) => {
        if (active && !seen) setVisible(x);
      })
      .catch(() => {
        if (active) setError("Window state unavailable.");
      });
    void b
      .then(() => api.rate())
      .then((x) => {
        if (!budget) apply(x);
      })
      .catch(() => {
        if (active) setError("Rate status unavailable.");
      });
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => {
      active = false;
      mounted.current = false;
      clearInterval(timer);
      for (const sub of [v, b]) void sub.then((off) => off()).catch(() => {});
    };
  }, []);
  const refresh = useCallback(async function run(
    manual = false,
  ): Promise<void> {
    const s = current.current;
    if (
      !s.key ||
      s.page === "settings" ||
      !s.prefs ||
      until.current > Date.now() / 1000
    )
      return;
    if (
      !manual &&
      (invalid.current ||
        s.prefs.paused ||
        (s.prefs.tray_pause && s.visible !== true))
    )
      return;
    if (flight.current) {
      if (manual) pending.current = true;
      return;
    }
    flight.current = true;
    setBusy(true);
    const same = () =>
      mounted.current &&
      current.current.page === s.page &&
      current.current.keyVersion === s.keyVersion;
    try {
      const fresh =
        manual || (s.visible === true && (s.live || tracking.current));
      const result = await api.tasks(s.page, fresh);
      if (same()) {
        const at = Date.now();
        setNow(at);
        tracking.current = result.some(downloading);
        setSamples((prev) => [
          ...prev.filter((p) => p.at > at - 120000 && p.at !== at),
          { at, speed: transferRate(result) },
        ]);
        setRows(result);
        setUpdated(new Date(at));
        setConnected(true);
        invalid.current = false;
        setError("");
      }
    } catch (e) {
      if (same()) {
        if (String(e) !== "RATE_LIMIT") setConnected(false);
        invalid.current = String(e) === "UNAUTHORIZED";
        setError(String(e) === "RATE_LIMIT" ? "" : message(e));
      }
    } finally {
      flight.current = false;
      const c = current.current;
      const interval =
        c.visible === true && (c.live || tracking.current)
          ? 5
          : (c.prefs?.interval ?? 25);
      next.current = Date.now() + interval * 1000;
      if (mounted.current) setNow(Date.now());
      if (mounted.current) setBusy(false);
      if (pending.current) {
        pending.current = false;
        if (mounted.current) void run(true);
      } else if (mounted.current && !same()) void run();
    }
  }, []);
  useEffect(() => {
    tracking.current = false;
    setSamples([]);
    setRows([]);
    setUpdated(null);
    setError("");
    invalid.current = false;
  }, [page, keyVersion]);
  useEffect(() => {
    next.current = 0;
    void refresh();
  }, [
    page,
    keyVersion,
    key,
    visible,
    live,
    prefs?.paused,
    prefs?.tray_pause,
    prefs?.interval,
    refresh,
  ]);
  useEffect(() => {
    if (Date.now() >= next.current) void refresh();
  }, [now, refresh]);
  return {
    live,
    setLive,
    samples,
    seconds: Math.max(0, Math.ceil((next.current - now) / 1000)),
    rows,
    busy,
    error,
    connected,
    setConnected,
    updated,
    refresh,
    rate,
    wait: Math.max(0, rate.until - Math.floor(now / 1000)),
  };
}
