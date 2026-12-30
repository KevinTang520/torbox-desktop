import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import {
  ArrowDownToLine,
  Box,
  Boxes,
  Globe2,
  Layers3,
  Pause,
  Play,
  RefreshCw,
  Settings2,
} from "lucide-react";
import { api, labels, message, type Kind, type Settings as Prefs } from "./api";
import { useLibrary } from "./useLibrary";
import { Library } from "./Library";
import { Settings } from "./Settings";
import "./style.css";
import { ActivityPanel } from "./TransferActivity";

function Desktop() {
  const [page, setPage] = useState<Kind | "settings">("torrents"),
    [prefs, setPrefs] = useState<Prefs | null>(null),
    [hasKey, setKey] = useState(false),
    [version, setVersion] = useState(0),
    [initError, setInitError] = useState("");
  const lib = useLibrary(page, version, hasKey, prefs);
  useEffect(() => {
    let active = true;
    Promise.all([api.preferences(), api.hasKey()])
      .then(([s, k]) => {
        if (active) {
          setPrefs(s);
          setKey(k);
        }
      })
      .catch((e) => {
        if (active) setInitError(message(e));
      });
    return () => {
      active = false;
    };
  }, []);
  const title = page === "settings" ? "Settings" : labels[page];
  const icons = { torrents: Layers3, webdl: Globe2, usenet: Boxes };
  async function pause() {
    if (!prefs) return;
    const s = { ...prefs, paused: !prefs.paused };
    try {
      await api.savePreferences(s);
      setPrefs(s);
    } catch (e) {
      setInitError(message(e));
    }
  }
  return (
    <div className="shell">
      <aside>
        <div className="brand">
          <span className="brandmark">
            <Box size={20} />
          </span>
          TorBox <span>Desktop</span>
        </div>
        <nav aria-label="Library">
          {(Object.keys(labels) as Kind[]).map((k) => {
            const Icon = icons[k];
            return (
              <button
                key={k}
                aria-current={page === k ? "page" : undefined}
                onClick={() => setPage(k)}
              >
                <Icon />
                {labels[k]}
              </button>
            );
          })}
          <hr />
          <button
            aria-current={page === "settings" ? "page" : undefined}
            onClick={() => setPage("settings")}
          >
            <Settings2 />
            Settings
          </button>
        </nav>
        <div className="sidefoot">
          <div className="connection">
            <i className={lib.connected ? "on" : ""} />
            {!hasKey
              ? "Not configured"
              : lib.connected
                ? "Connected"
                : "Not connected"}
          </div>
          {lib.rate.remaining != null && (
            <small>{lib.rate.remaining} requests remaining</small>
          )}
          <div className="sidebuttons">
            <button
              disabled={
                !hasKey || page === "settings" || !!lib.wait || lib.busy
              }
              onClick={() => lib.refresh(true)}
            >
              <RefreshCw size={14} /> Refresh
            </button>
            <button
              className="icon"
              disabled={!prefs || page === "settings"}
              aria-label={prefs?.paused ? "Resume polling" : "Pause polling"}
              title={prefs?.paused ? "Resume polling" : "Pause polling"}
              onClick={pause}
            >
              {prefs?.paused ? <Play size={14} /> : <Pause size={14} />}
            </button>
          </div>
        </div>
      </aside>
      <main>
        <div className="pagehead">
          <div className="page-icon">
            {page === "settings" ? (
              <Settings2 size={20} />
            ) : (
              <ArrowDownToLine size={20} />
            )}
          </div>
          <h1>{title}</h1>
        </div>
        {lib.wait > 0 && (
          <p role="alert" className="error">
            TorBox rate limit reached. Requests resume in {lib.wait}s.
          </p>
        )}
        {initError && (
          <p className="error" role="alert">
            {initError}
          </p>
        )}
        {prefs &&
          (page === "settings" ? (
            <Settings
              initial={prefs}
              wait={lib.wait}
              hasKey={hasKey}
              saved={setPrefs}
              keySaved={(bound) => {
                setKey(bound);
                setVersion((v) => v + 1);
                lib.setConnected(false);
              }}
              connection={lib.setConnected}
            />
          ) : (
            <>
              <ActivityPanel
                hasKey={hasKey}
                rows={lib.rows}
                samples={lib.samples}
                updated={lib.updated}
                busy={lib.busy}
                paused={prefs.paused}
                wait={lib.wait}
                error={lib.error}
                seconds={lib.seconds}
                live={lib.live}
                toggle={() => lib.setLive((v) => !v)}
              />
              <Library
                key={page}
                kind={page}
                prefs={prefs}
                hasKey={hasKey}
                rows={lib.rows}
                busy={lib.busy}
                error={lib.error}
                wait={lib.wait}
                updated={lib.updated}
                refresh={() => lib.refresh(true)}
                settings={() => setPage("settings")}
              />
            </>
          ))}
      </main>
    </div>
  );
}
createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <Desktop />
  </StrictMode>,
);
