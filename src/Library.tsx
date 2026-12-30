import { useState } from "react";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import {
  ArrowRight,
  ChevronRight,
  Copy,
  Download,
  File,
  Folder,
  ListFilter,
  Play,
  Plus,
  Search,
  Trash2,
} from "lucide-react";
import {
  api,
  message,
  type Kind,
  type Selection,
  type Settings,
  type Task,
  type TaskFile,
} from "./api";
import { downloading } from "./activity";
import { Modal, bytes, eta } from "./widgets";
import { AddTask } from "./AddTask";

function status(t: Task) {
  return t.queued
    ? "Queued"
    : t.download_state?.replaceAll("_", " ") ||
        (t.download_finished ? "Completed" : "Unknown");
}
function name(t: Task) {
  return t.name_override || t.name || "Awaiting metadata";
}
function token(t: Task) {
  return (t.queued ? "queue" : "task") + "-" + t.id;
}
interface Props {
  kind: Kind;
  rows: Task[];
  prefs: Settings;
  hasKey: boolean;
  busy: boolean;
  wait: number;
  updated: Date | null;
  error: string;
  refresh: () => void;
  settings: () => void;
}
export function Library({
  kind,
  rows,
  prefs,
  hasKey,
  busy,
  wait,
  updated,
  error,
  refresh,
  settings,
}: Props) {
  const [search, setSearch] = useState(""),
    [filter, setFilter] = useState("All states"),
    [add, setAdd] = useState(false);
  const [selected, select] = useState<string | null>(null),
    [remove, setRemove] = useState(false),
    [working, setWorking] = useState(false),
    [note, setNote] = useState(""),
    [failure, setFailure] = useState("");
  const [fileSearch, setFileSearch] = useState("");
  const task = rows.find((t) => token(t) === selected);
  const files = (task?.files ?? []).filter(
    (file) =>
      file &&
      [file.name, file.short_name].some((name) =>
        (name ?? "").toLowerCase().includes(fileSearch.trim().toLowerCase()),
      ),
  );
  const states = Array.from(new Set(rows.map(status))).sort();
  const filtered = rows
    .filter(
      (t) =>
        (filter === "All states" || status(t) === filter) &&
        name(t).toLowerCase().includes(search.trim().toLowerCase()),
    )
    .sort((a, b) => Number(downloading(b)) - Number(downloading(a)));
  const blocked = working || wait > 0;
  async function action(fn: () => Promise<void>, done: string) {
    if (blocked) return;
    setWorking(true);
    setFailure("");
    setNote("");
    try {
      await fn();
      setNote(done);
    } catch (e) {
      setFailure(message(e));
    } finally {
      setWorking(false);
    }
  }
  function buttons(t: Task, file: TaskFile | null) {
    if (t.id == null || t.queued || (file && file.id == null)) return null;
    const s: Selection = { kind, id: t.id, file_id: file?.id ?? null };
    const title = file?.short_name || file?.name || name(t) + ".zip";
    return (
      <div className="actions">
        <button
          disabled={blocked}
          onClick={() =>
            action(
              async () => writeText(await api.link(s)),
              "Direct link copied.",
            )
          }
        >
          <Copy /> Copy Link
        </button>
        {file && (
          <button
            disabled={blocked || !prefs.player}
            title={prefs.player ? "" : "Configure a player in Settings"}
            onClick={() => action(() => api.play(s), "Player started.")}
          >
            <Play /> Open in Player
          </button>
        )}
        {prefs.aria2 && prefs.directory && (
          <button
            disabled={blocked}
            onClick={() =>
              action(() => api.download(s, title), "aria2 started.")
            }
          >
            <Download /> Download (aria2)
          </button>
        )}
      </div>
    );
  }
  const feedback =
    failure || note ? (
      <p className={failure ? "error" : "notice"} role="status">
        {failure || note}
      </p>
    ) : null;
  return (
    <>
      {!task && feedback}
      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}
      <div className="toolbar">
        <label className="search">
          <Search size={16} />
          <input
            aria-label="Search tasks"
            placeholder="Search tasks"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
        </label>
        <label className="filter">
          <ListFilter size={15} />
          <select
            aria-label="Filter by status"
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
          >
            {Array.from(
              new Set([
                "All states",
                ...states,
                ...(filter === "All states" ? [] : [filter]),
              ]),
            ).map((s) => (
              <option key={s}>{s}</option>
            ))}
          </select>
        </label>
        <button
          className="primary"
          disabled={!hasKey || !!wait}
          onClick={() => {
            setFailure("");
            setNote("");
            setAdd(true);
          }}
        >
          <Plus size={16} /> Add Task
        </button>
      </div>
      <div className="panel">
        <div className="table-head gridrow">
          <span>Name</span>
          <span>Status</span>
          <span>Progress</span>
          <span>Size</span>
          <span />
        </div>
        {busy && !updated && !rows.length ? (
          <div aria-label="Loading tasks" role="status" className="skeleton">
            {[1, 2, 3].map((i) => (
              <div key={i} />
            ))}
          </div>
        ) : !filtered.length ? (
          <div className="empty">
            <div className="empty-icon">
              <Folder size={27} />
            </div>
            <h2>
              {!hasKey
                ? "Connect your account"
                : error && !updated
                  ? "Library unavailable"
                  : rows.length
                    ? "No matching tasks"
                    : "No tasks yet"}
            </h2>
            <p>
              {!hasKey
                ? "Add your TorBox API key to load your library."
                : error && !updated
                  ? "Refresh to try again."
                  : rows.length
                    ? "Try a different search or status."
                    : "New tasks will appear here."}
            </p>
            {!hasKey && (
              <button onClick={settings}>
                Open Settings <ArrowRight size={14} />
              </button>
            )}
          </div>
        ) : (
          filtered.map((t, i) => (
            <button
              className="task-row gridrow"
              key={t.id == null ? i : token(t)}
              disabled={t.id == null}
              onClick={() => {
                setFileSearch("");
                select(token(t));
                setRemove(false);
                setFailure("");
                setNote("");
              }}
            >
              <span className="task-name">
                <strong>{name(t)}</strong>
                <small>
                  {t.download_speed != null
                    ? bytes(t.download_speed) + "/s"
                    : "—"}{" "}
                  · ETA {eta(t.eta)}
                </small>
              </span>
              <span>
                <em
                  className={
                    downloading(t)
                      ? "running"
                      : t.download_finished
                        ? "complete"
                        : t.queued
                          ? "queued"
                          : ""
                  }
                >
                  {status(t)}
                </em>
                {t.cached === true && <small className="cached">Cached</small>}
              </span>
              <span className="progress">
                {t.progress == null ? "—" : Math.round(t.progress * 100) + "%"}
                <progress max="1" value={t.progress ?? 0} />
              </span>
              <span>{bytes(t.size)}</span>
              <ChevronRight size={15} />
            </button>
          ))
        )}
        <div className="table-foot">
          <span>
            {filtered.length} {filtered.length === 1 ? "task" : "tasks"}
          </span>
          <span>
            {busy
              ? "Refreshing…"
              : updated
                ? "Updated " + updated.toLocaleTimeString("en-GB")
                : "Awaiting sync"}
          </span>
        </div>
      </div>
      {add && (
        <AddTask
          kind={kind}
          wait={wait}
          close={() => setAdd(false)}
          created={() => {
            setAdd(false);
            setNote("Task created.");
            refresh();
          }}
        />
      )}
      {task && (
        <Modal
          wide
          title={remove ? "Delete task?" : "Task details"}
          close={() => {
            if (!working) {
              if (remove) setRemove(false);
              else select(null);
            }
          }}
        >
          <section>
            <h3 className="break">{name(task)}</h3>
            {remove ? (
              <p>This removes the task from your TorBox account.</p>
            ) : (
              <>
                <div className="facts">
                  <span>
                    Status <b>{status(task)}</b>
                  </span>
                  <span>
                    Size <b>{bytes(task.size)}</b>
                  </span>
                  <span>
                    Speed{" "}
                    <b>
                      {task.download_speed == null
                        ? "—"
                        : bytes(task.download_speed) + "/s"}
                    </b>
                  </span>
                  <span>
                    Progress{" "}
                    <b>
                      {task.progress == null
                        ? "—"
                        : Math.round(task.progress * 100) + "%"}
                    </b>
                  </span>
                  <span>
                    ETA <b>{eta(task.eta)}</b>
                  </span>
                </div>
                {!task.queued && (
                  <>
                    <h4>Archive</h4>
                    {buttons(task, null)}
                    <h4>
                      Files {task.files?.length ? "· " + files.length : ""}
                    </h4>
                    {(task.files?.length ?? 0) > 1 && (
                      <label className="search file-search">
                        <Search size={15} />
                        <input
                          aria-label="Search files"
                          placeholder="Search files"
                          value={fileSearch}
                          onChange={(e) => setFileSearch(e.target.value)}
                        />
                      </label>
                    )}
                    {files.length ? (
                      files.map(
                        (f, i) =>
                          f && (
                            <div className="file" key={i}>
                              <div>
                                <File size={15} />
                                <strong>
                                  {f.short_name || f.name || "Unnamed file"}
                                </strong>
                                <small>{bytes(f.size)}</small>
                              </div>
                              {buttons(task, f)}
                            </div>
                          ),
                      )
                    ) : (
                      <p>
                        {fileSearch
                          ? "No matching files."
                          : "File metadata is not available yet."}
                      </p>
                    )}
                  </>
                )}
              </>
            )}
            {feedback}
            {wait > 0 && (
              <p className="error">Rate limited · retry in {wait}s</p>
            )}
          </section>
          <footer>
            {remove ? (
              <>
                <button disabled={working} onClick={() => setRemove(false)}>
                  Cancel
                </button>
                <button
                  className="danger"
                  disabled={blocked}
                  onClick={() =>
                    action(async () => {
                      await api.control(kind, task.id!, task.queued, "delete");
                      setRemove(false);
                      select(null);
                      refresh();
                    }, "Task deleted.")
                  }
                >
                  Confirm Delete
                </button>
              </>
            ) : (
              <>
                {task.queued && (
                  <button
                    disabled={blocked}
                    onClick={() =>
                      action(async () => {
                        await api.control(kind, task.id!, true, "start");
                        select(null);
                        refresh();
                      }, "Start requested.")
                    }
                  >
                    Start Task
                  </button>
                )}
                <button
                  className="danger"
                  disabled={blocked}
                  onClick={() => {
                    setRemove(true);
                    setNote("");
                    setFailure("");
                  }}
                >
                  <Trash2 size={14} /> Delete
                </button>
              </>
            )}
          </footer>
        </Modal>
      )}
    </>
  );
}
