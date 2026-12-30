import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { FolderOpen, KeyRound } from "lucide-react";
import {
  api,
  message,
  type Settings as Prefs,
  type Account,
  type Usage,
} from "./api";
import { Updates } from "./Updates";
import { bytes } from "./widgets";
export function Settings({
  initial,
  hasKey,
  wait,
  saved,
  keySaved,
  connection,
}: {
  initial: Prefs;
  hasKey: boolean;
  wait: number;
  saved: (s: Prefs) => void;
  keySaved: (bound: boolean) => void;
  connection: (ok: boolean) => void;
}) {
  const [d, setD] = useState(initial),
    [secret, setSecret] = useState(""),
    [busy, setBusy] = useState(false),
    [note, setNote] = useState(""),
    [error, setError] = useState("");
  const [account, setAccount] = useState<Account | null>(null),
    [usage, setUsage] = useState<Usage | null>(null);
  function field<K extends keyof Prefs>(k: K, v: Prefs[K]) {
    setD((old) => ({ ...old, [k]: v }));
    setNote("");
    setError("");
  }
  async function act(fn: () => Promise<void>) {
    setBusy(true);
    setNote("");
    setError("");
    try {
      await fn();
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  }
  async function test() {
    setAccount(null);
    setUsage(null);
    try {
      setAccount(await api.test());
      connection(true);
    } catch (e) {
      connection(false);
      throw e;
    }
    setNote("TorBox connection verified.");
    try {
      setUsage(await api.usage());
    } catch {
      setNote(
        "Connection verified. Usage statistics are temporarily unavailable.",
      );
    }
  }
  async function browse(k: "player" | "aria2" | "directory") {
    const dir = k === "directory";
    const p = await open({
      directory: dir,
      multiple: false,
      ...(dir
        ? {}
        : { filters: [{ name: "Windows executable", extensions: ["exe"] }] }),
    });
    if (p) field(k, p);
  }
  return (
    <div className="settings">
      <Updates
        dirty={
          busy || !!secret || JSON.stringify(initial) !== JSON.stringify(d)
        }
      />
      {(error || note) && (
        <p className={error ? "error" : "notice"} role="status">
          {error || note}
        </p>
      )}
      <section>
        <h2>
          <KeyRound size={17} /> API access
        </h2>
        <label>
          TorBox API key
          <input
            type="password"
            autoComplete="new-password"
            spellCheck={false}
            disabled={busy}
            value={secret}
            placeholder={hasKey ? "••••••••••••••••" : "Enter API key"}
            onChange={(e) => setSecret(e.target.value)}
          />
        </label>
        <div className="actions">
          <button
            disabled={busy || !!wait || !secret.trim()}
            onClick={() =>
              act(async () => {
                const verified = await api.saveKey(secret);
                setSecret("");
                setAccount(verified);
                setUsage(null);
                keySaved(true);
                connection(true);
                setNote(
                  "Connection verified. Key saved in Windows Credential Manager.",
                );
              })
            }
          >
            Verify &amp; Save Key
          </button>
          <button
            disabled={busy || !hasKey || !!secret || !!wait}
            onClick={() => act(test)}
          >
            Test Connection
          </button>
          {hasKey && (
            <button
              disabled={busy}
              onClick={() =>
                act(async () => {
                  await api.disconnect();
                  setSecret("");
                  setAccount(null);
                  setUsage(null);
                  keySaved(false);
                  setNote("Local API key removed.");
                })
              }
            >
              Disconnect
            </button>
          )}
        </div>
        {account && (
          <div className="facts">
            <span>
              Subscription{" "}
              <b>
                {account.is_subscribed == null
                  ? "—"
                  : account.is_subscribed
                    ? "Active"
                    : "Inactive"}
              </b>
            </span>
            <span>
              Total downloaded <b>{bytes(usage?.total_downloaded)}</b>
            </span>
            <span>
              Airlock storage limit <b>{bytes(usage?.airlock_storage_limit)}</b>
            </span>
          </div>
        )}
      </section>
      <section>
        <h2>Polling &amp; window</h2>
        <label>
          Idle refresh interval (5–3600 seconds)
          <input
            type="number"
            min="5"
            max="3600"
            value={d.interval || ""}
            onChange={(e) => field("interval", Number(e.target.value))}
          />
        </label>
        <label className="check">
          <input
            type="checkbox"
            checked={d.paused}
            onChange={(e) => field("paused", e.target.checked)}
          />
          Pause automatic refresh
        </label>
        <label className="check">
          <input
            type="checkbox"
            checked={d.tray_pause}
            onChange={(e) => field("tray_pause", e.target.checked)}
          />
          Pause when hidden or minimized
        </label>
        <label>
          Close button
          <select
            value={d.exit_on_close ? "exit" : "tray"}
            onChange={(e) => field("exit_on_close", e.target.value === "exit")}
          >
            <option value="tray">Minimize to tray</option>
            <option value="exit">Exit app</option>
          </select>
        </label>
      </section>
      <section>
        <h2>External tools</h2>
        {(["player", "aria2", "directory"] as const).map((k, i) => (
          <label key={k}>
            {["Media player", "aria2 executable", "Download directory"][i]}
            <span className="path">
              <input
                value={d[k]}
                placeholder="Not configured"
                onChange={(e) => field(k, e.target.value)}
              />
              <button
                aria-label={"Browse " + k}
                onClick={() => act(() => browse(k))}
              >
                <FolderOpen size={16} />
              </button>
            </span>
          </label>
        ))}
      </section>
      <div className="save-bar">
        <button
          className="primary"
          disabled={
            busy ||
            !Number.isInteger(d.interval) ||
            d.interval < 5 ||
            d.interval > 3600
          }
          onClick={() =>
            act(async () => {
              await api.savePreferences(d);
              saved(d);
              setNote("Preferences saved.");
            })
          }
        >
          Save Preferences
        </button>
        <button
          disabled={busy || JSON.stringify(d) === JSON.stringify(initial)}
          onClick={() => {
            setD(initial);
            setNote("");
            setError("");
          }}
        >
          Discard
        </button>
        {d.interval < 5 ||
        d.interval > 3600 ||
        !Number.isInteger(d.interval) ? (
          <small>Enter a whole number from 5 to 3600.</small>
        ) : (
          <small>
            {JSON.stringify(d) !== JSON.stringify(initial)
              ? "Unsaved changes"
              : ""}
          </small>
        )}
      </div>
    </div>
  );
}
