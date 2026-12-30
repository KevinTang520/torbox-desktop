import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { FileUp } from "lucide-react";
import { api, labels, message, type Kind, type Source } from "./api";
import { Modal } from "./widgets";
export function AddTask({
  kind,
  wait,
  close,
  created,
}: {
  kind: Kind;
  wait: number;
  close: () => void;
  created: () => void;
}) {
  const [link, setLink] = useState(""),
    [path, setPath] = useState(""),
    [cached, setCached] = useState(false),
    [note, setNote] = useState(""),
    [error, setError] = useState(""),
    [over, setOver] = useState(false),
    [busy, setBusy] = useState(false);
  const guard = useRef(false),
    ext = kind === "torrents" ? "torrent" : "nzb";
  function choose(p: string) {
    if (guard.current) return;
    setError("");
    setNote("");
    if (!p.toLowerCase().endsWith("." + ext)) {
      setError("Choose a ." + ext + " file.");
      return;
    }
    setPath(p);
    setLink("");
  }
  useEffect(() => {
    if (kind === "webdl") return;
    let active = true;
    const sub = getCurrentWebviewWindow().onDragDropEvent(({ payload }) => {
      if (!active || guard.current) return;
      setOver(payload.type === "enter" || payload.type === "over");
      if (payload.type === "drop") {
        if (payload.paths.length === 1) choose(payload.paths[0]);
        else setError("Choose one file at a time.");
      }
    });
    return () => {
      active = false;
      void sub.then((off) => off()).catch(() => {});
    };
  }, [kind]);
  async function browse() {
    try {
      const p = await open({
        multiple: false,
        filters: [{ name: ext.toUpperCase(), extensions: [ext] }],
      });
      if (p) choose(p);
    } catch {
      setError("File selection failed.");
    }
  }
  async function submit(check: boolean) {
    if (guard.current || wait) return;
    guard.current = true;
    setBusy(true);
    setNote("");
    setError("");
    const source: Source = path
      ? { type: "file", value: path }
      : { type: "link", value: link.trim() };
    try {
      if (check)
        setNote(
          (await api.check(kind, source))
            ? "Cached on TorBox."
            : "Not found in cache. No task was created.",
        );
      else {
        await api.create(kind, source, cached);
        created();
      }
    } catch (e) {
      setError(message(e));
    } finally {
      guard.current = false;
      setBusy(false);
    }
  }
  return (
    <Modal
      title={"Add task · " + labels[kind]}
      close={() => {
        if (!busy) close();
      }}
    >
      <section>
        <label>
          {kind === "torrents" ? "Magnet link" : "Download URL"}
          <textarea
            autoFocus
            disabled={busy}
            placeholder={kind === "torrents" ? "magnet:?xt=…" : "https://…"}
            value={link}
            onChange={(e) => {
              setLink(e.target.value);
              setPath("");
              setNote("");
              setError("");
            }}
          />
        </label>
        {kind !== "webdl" && (
          <button
            disabled={busy}
            className={"drop " + (over ? "over" : "")}
            onClick={browse}
          >
            <FileUp size={22} />
            {path
              ? path.split(/[\\/]/).pop()
              : "Choose or drop a ." + ext + " file"}
          </button>
        )}
        <label className="check">
          <input
            type="checkbox"
            checked={cached}
            onChange={(e) => setCached(e.target.checked)}
          />
          Only create if already cached
        </label>
        {note && (
          <p className="notice" role="status">
            {note}
          </p>
        )}
        {(error || wait > 0) && (
          <p className="error" role="alert">
            {wait ? "Retry in " + wait + "s" : error}
          </p>
        )}
      </section>
      <footer>
        <button
          disabled={busy || !!wait || !(path || link.trim())}
          onClick={() => submit(true)}
        >
          Check Cache
        </button>
        <button
          className="primary"
          disabled={busy || !!wait || !(path || link.trim())}
          onClick={() => submit(false)}
        >
          {busy ? "Working…" : "Create Task"}
        </button>
      </footer>
    </Modal>
  );
}
