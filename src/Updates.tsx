import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ArrowDownToLine, Monitor, RefreshCw, ShieldCheck } from "lucide-react";
import { message } from "./api";
import { Modal } from "./widgets";
import { version } from "../package.json";

type Check = { current: string; available: string | null; installed: boolean };

export function Updates({ dirty }: { dirty: boolean }) {
  const [checked, setChecked] = useState<Check | null>(null);
  const [busy, setBusy] = useState<"check" | "install" | "shortcut" | null>(
    null,
  );
  const [progress, setProgress] = useState(0);
  const [error, setError] = useState("");
  const [note, setNote] = useState("");
  useEffect(() => {
    const sub = listen<number>("update-progress", (event) =>
      setProgress(event.payload),
    );
    return () => {
      void sub.then((off) => off()).catch(() => {});
    };
  }, []);
  async function run(action: "check" | "install" | "shortcut") {
    setError("");
    setNote("");
    setBusy(action);
    try {
      if (action === "shortcut") {
        await invoke("desktop_shortcut");
        setNote("Desktop shortcut created.");
      } else if (action === "check") {
        setChecked(null);
        setChecked(await invoke<Check>("check_updates"));
      } else {
        setProgress(0);
        await invoke("install_update", { tag: checked?.available });
        return;
      }
    } catch (e) {
      setError(message(e));
    }
    setBusy(null);
  }
  const available = checked?.available;
  return (
    <section className="app-updates">
      <div className="update-line">
        <div>
          <h2>
            TorBox Desktop <span className="build-number">v{version} Beta</span>
          </h2>
          <div className="update-info" role="status">
            {busy === "check" ? (
              "Checking GitHub…"
            ) : available ? (
              <>
                <ShieldCheck size={15} /> {available} available ·{" "}
                {checked?.installed ? "Installer" : "Portable"}
              </>
            ) : checked ? (
              "You’re up to date."
            ) : (
              "GitHub releases · Stable and Beta"
            )}
          </div>
        </div>
        {available ? (
          <button
            disabled={!!busy || dirty}
            className="primary"
            onClick={() => run("install")}
          >
            <ArrowDownToLine size={15} />
            Update &amp; Restart
          </button>
        ) : (
          <button disabled={!!busy} onClick={() => run("check")}>
            <RefreshCw size={14} />
            Check for Updates
          </button>
        )}
      </div>
      {available && dirty && (
        <p className="update-info">
          Save or discard your edits before updating.
        </p>
      )}
      <button
        className="link-action"
        disabled={!!busy}
        onClick={() => run("shortcut")}
      >
        <Monitor size={14} />
        Create Desktop Shortcut
      </button>
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      {note && (
        <p role="status" className="notice">
          {note}
        </p>
      )}
      {busy === "install" && (
        <Modal title="Updating TorBox Desktop">
          <section role="status">
            <p>
              {progress === 100
                ? "Verifying download and restarting…"
                : "Downloading " + available + " · " + progress + "%"}
            </p>
            <progress value={progress} max={100} />
          </section>
        </Modal>
      )}
    </section>
  );
}
