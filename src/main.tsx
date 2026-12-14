import React, { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import {
  Button,
  Dialog,
  Heading,
  Modal,
  ModalOverlay,
} from "react-aria-components";
import {
  ArrowRight,
  ChevronDown,
  FolderOpen,
  HardDrive,
  Laptop,
  Plus,
  Settings,
  SlidersHorizontal,
  X,
  Download,
  ShieldCheck,
} from "lucide-react";
import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import { Activity } from "./Activity";
import {
  initialJob,
  emptyLocation,
  operations,
  bytes,
  label,
  totals,
  exportReport,
  type Run,
  type Job,
  type Location,
  type Progress,
} from "./model";
import "./style.css";

const pages = ["Home", "Activity", "Connections", "History"] as const;
const themes = [
  "Regular Light",
  "Regular Dark",
  "Terminal White",
  "Terminal Dark",
];
const help = {
  Backup: [
    "New and changed files go to each destination.",
    "If you delete an original",
    "The backup stays available.",
    "If a destination file differs",
    "Backup replaces it with the source version. Use a dedicated backup folder.",
  ],
  Copy: [
    "Make a one-time copy. Originals stay where they are.",
    "If a file already exists",
    "Identical content is skipped. A different file is kept and reported.",
    "If you edit the original later",
    "Choose Copy again to send new files.",
  ],
  Compare: [
    "List differences in both folders using names, sizes and content checks.",
    "If there are extra files",
    "They count as differences.",
    "Your files are safe",
    "Compare does not write to either folder.",
  ],
  Verify: [
    "Read both copies and compare their contents using BLAKE3.",
    "If the bytes differ",
    "A mismatch appears in the report.",
    "If other files exist at the destination",
    "Only files selected at the source are checked.",
  ],
};
function App() {
  const [page, setPage] = useState<(typeof pages)[number]>("Home");
  const [theme, chooseTheme] = useState(
    localStorage.getItem("theme") || themes[0],
  );
  const [job, setJob] = useState<Job>(initialJob);
  const [dialog, show] = useState("");
  const [side, setSide] = useState<"sources" | "targets">("sources");
  const [index, setIndex] = useState(0);
  const [draft, setDraft] = useState<Location>(emptyLocation());
  const [saved, setSaved] = useState<Location[]>(
    JSON.parse(localStorage.getItem("locations") || "[]"),
  );
  const [error, fail] = useState("");
  const [plan, setPlan] = useState<Progress[]>([]);
  const [run, display] = useState<Run | null>(null);
  const [history, setHistory] = useState<Run[]>([]);
  const [busy, wait] = useState(false);
  const version = useRef(0);
  const active = run?.active.some(Boolean);
  const text = help[job.operation];
  const ready = [...job.sources, ...job.targets].every((l) => l.path);
  const total = totals(job, plan);
  const check = async () => {
    if (!isTauri()) {
      fail("Open the desktop build to access your folders.");
      return;
    }
    const current = ++version.current;
    wait(true);
    fail("");
    try {
      const results = await invoke<Progress[]>("inspect", { job });
      if (current === version.current) setPlan(results);
    } catch (e) {
      if (current === version.current) fail(String(e));
    } finally {
      if (current === version.current) wait(false);
    }
  };
  useEffect(() => {
    setPlan([]);
    fail("");
    wait(false);
    const timer = ready ? setTimeout(check, 450) : undefined;
    return () => {
      clearTimeout(timer);
      version.current++;
    };
  }, [job]);
  useEffect(() => {
    document.body.dataset.theme = theme;
    localStorage.setItem("theme", theme);
  }, [theme]);
  useEffect(() => {
    if (!isTauri()) return;
    let cancelled = false;
    let timer: number;
    async function poll() {
      try {
        const current = await invoke<Run | null>("snapshot");
        if (!cancelled) display(current);
      } catch (e) {
        fail(String(e));
      }
      if (!cancelled) timer = window.setTimeout(poll, 500);
    }
    poll();
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, []);
  useEffect(() => {
    if (page === "History" && isTauri())
      invoke<Run[]>("history")
        .then(setHistory)
        .catch((e) => fail(String(e)));
  }, [page, active]);
  function edit(which: typeof side, position: number, value?: Location) {
    setSide(which);
    setIndex(position);
    setDraft(value || job[which][position] || emptyLocation());
    show("Choose folder");
  }
  function useFolder() {
    const items = [...job[side]];
    items[index] = draft;
    setJob({ ...job, [side]: items });
    show("");
    if (draft.server) {
      const list = [
        draft,
        ...saved.filter((l) => label(l) !== label(draft)),
      ].slice(0, 20);
      setSaved(list);
      localStorage.setItem("locations", JSON.stringify(list));
    }
  }
  function locations(which: typeof side) {
    const from = which === "sources";
    const allowMany =
      job[from ? "targets" : "sources"].length === 1 && job[which].length < 8;
    return (
      <div>
        {job[which].map((l, k) => (
          <div className="line" key={k}>
            {k ? "and" : from ? "from" : "to"}
            <button className="slot" onClick={() => edit(which, k)}>
              {from ? <Laptop /> : <HardDrive />}
              <span>
                {l.path
                  ? label(l)
                  : from
                    ? "Choose source"
                    : "Choose destination"}
              </span>
              <ChevronDown />
            </button>
            {job[which].length > 1 && (
              <button
                aria-label="Remove folder"
                onClick={() =>
                  setJob({
                    ...job,
                    [which]: job[which].filter((_, i) => i !== k),
                  })
                }
              >
                <X />
              </button>
            )}
            {k === job[which].length - 1 && allowMany && l.path && (
              <button
                className="add"
                aria-label={from ? "Add source" : "Add destination"}
                onClick={() => edit(which, k + 1)}
              >
                <Plus />
              </button>
            )}
          </div>
        ))}
      </div>
    );
  }
  async function start() {
    show("");
    wait(true);
    try {
      await invoke("start", { job });
      display(await invoke<Run>("snapshot"));
      setPage("Activity");
      setPlan([]);
    } catch (e) {
      fail(String(e));
    } finally {
      wait(false);
    }
  }
  return (
    <>
      <header>
        <img src="/syncoba.webp" alt="Syncoba" />
        <nav>
          {pages.map((p) => (
            <button
              key={p}
              aria-current={page === p ? "page" : undefined}
              onClick={() => setPage(p)}
            >
              {p}
            </button>
          ))}
        </nav>
        <Button onPress={() => show("Settings")}>
          <Settings /> Settings
        </Button>
      </header>
      {error && (
        <div role="alert">
          {error} <button onClick={() => fail("")}>Dismiss</button>
        </div>
      )}
      {page === "Home" && (
        <main>
          <section className="composer">
            <div className="line">
              I want to{" "}
              <button className="slot" onClick={() => show("Choose operation")}>
                {job.operation === "Backup"
                  ? "back up"
                  : job.operation.toLowerCase()}{" "}
                <ChevronDown />
              </button>
            </div>
            {locations("sources")}
            {locations("targets")}
            {job.operation === "Backup" && (
              <select
                className="slot timing"
                aria-label="When"
                value={job.watch ? "watch" : "once"}
                onChange={(e) =>
                  setJob({ ...job, watch: e.target.value === "watch" })
                }
              >
                <option value="watch">Whenever files change</option>
                <option value="once">Just once</option>
              </select>
            )}
            <div className="actions row">
              <div className="status" aria-live="polite">
                {busy ? (
                  "Checking…"
                ) : plan.length ? (
                  <>
                    <strong>
                      <ShieldCheck /> Ready for review
                    </strong>
                    <small>
                      {total.files.toLocaleString()} files ·{" "}
                      {bytes(total.bytes)}
                    </small>
                  </>
                ) : ready ? (
                  <button onClick={check}>Check again</button>
                ) : (
                  "Choose both locations"
                )}
              </div>
              <Button onPress={() => show("Options")}>
                <SlidersHorizontal /> Options
              </Button>
              {active ? (
                <Button className="primary" onPress={() => setPage("Activity")}>
                  View activity
                </Button>
              ) : (
                <Button
                  className="primary"
                  isDisabled={!plan.length || busy}
                  onPress={() => show("Review plan")}
                >
                  Review {job.operation.toLowerCase()} <ArrowRight />
                </Button>
              )}
            </div>
          </section>
          <aside>
            <div className="illustration">
              <Laptop />
              <span>·····➜</span>
              <HardDrive />
            </div>
            <h2>How {job.operation.toLowerCase()} works</h2>
            <p>{text[0]}</p>
            <p>
              <strong>{text[1]}</strong>
              <br />
              {text[2]}
            </p>
            <p>
              <strong>{text[3]}</strong>
              <br />
              {text[4]}
            </p>
            <Button className="link" onPress={() => show("Choose operation")}>
              Compare operations
            </Button>
          </aside>
        </main>
      )}
      {page === "Activity" &&
        (run ? (
          <Activity run={run} fail={fail} />
        ) : (
          <section>
            <h1>Activity</h1>
            <p>Choose folders on Home to start your first transfer.</p>
          </section>
        ))}
      {page === "Connections" && (
        <section>
          <h1>Connections</h1>
          <p>
            SSH uses your existing OpenSSH known hosts and an SSH agent or key
            file. Only connection settings and paths are saved.
          </p>
          {saved.map((l, i) => (
            <article key={i}>
              <b>{label(l)}</b>
              <div className="row">
                <button onClick={() => edit("sources", 0, l)}>
                  Use as source
                </button>
                <button onClick={() => edit("targets", 0, l)}>
                  Use as destination
                </button>
                <button
                  onClick={() => {
                    const next = saved.filter((_, k) => i !== k);
                    setSaved(next);
                    localStorage.setItem("locations", JSON.stringify(next));
                  }}
                >
                  Forget shortcut
                </button>
              </div>
            </article>
          ))}
          <button
            onClick={() =>
              edit("targets", 0, {
                path: "/",
                server: { host: "", port: 22, user: "", key: "" },
              })
            }
          >
            Add SFTP destination
          </button>
        </section>
      )}
      {page === "History" && (
        <section>
          <h1>History</h1>
          <p>
            CSV reports contain one row per route, paths, byte counts,
            verification and differences. Open in Excel or use File → Import →
            Upload in Google Sheets.
          </p>
          {!history.length && <p>No recorded transfers yet.</p>}
          {history.map((r) => (
            <article key={r.id}>
              <b>
                {r.job.operation} · {new Date(r.id).toLocaleString()}
              </b>
              <small>
                {r.job.sources.map(label).join(", ")} →{" "}
                {r.job.targets.map(label).join(", ")}
              </small>
              {r.progress.map((p, i) => (
                <p key={i}>
                  {p.phase} · {p.copied} copied · {p.differences} differences{" "}
                  {p.message}
                </p>
              ))}
              <div className="row">
                <button onClick={() => exportReport(r)}>
                  <Download /> Export CSV
                </button>
                <button
                  onClick={() => {
                    setJob({ ...r.job });
                    setPage("Home");
                  }}
                >
                  Review and repeat
                </button>
              </div>
            </article>
          ))}
        </section>
      )}
      <ModalOverlay
        isOpen={!!dialog}
        onOpenChange={(open) => {
          if (!open) show("");
        }}
        isDismissable
      >
        <Modal>
          <Dialog>
            <div className="row">
              <Heading slot="title">{dialog}</Heading>
              <Button aria-label="Close" onPress={() => show("")}>
                <X />
              </Button>
            </div>
            {dialog === "Settings" && (
              <>
                <h3>Appearance</h3>
                {themes.map((t) => (
                  <Button
                    key={t}
                    aria-pressed={t === theme}
                    onPress={() => chooseTheme(t)}
                  >
                    {t}
                  </Button>
                ))}
                <p>Syncoba 0.1 · Created by Brijesh Bhaskaran · GPLv3</p>
              </>
            )}
            {dialog === "Choose operation" &&
              operations.map((op) => (
                <Button
                  key={op}
                  className="choice"
                  onPress={() => {
                    setJob({ ...job, operation: op, watch: op === "Backup" });
                    show("");
                  }}
                >
                  <strong>{op === "Backup" ? "Back up" : op}</strong>
                  <small>{help[op][0]}</small>
                </Button>
              ))}
            {dialog === "Choose folder" && (
              <>
                <div className="row">
                  <button
                    aria-pressed={!draft.server}
                    onClick={() => setDraft(emptyLocation())}
                  >
                    Local or mounted
                  </button>
                  <button
                    aria-pressed={!!draft.server}
                    onClick={() =>
                      setDraft({
                        path: "/",
                        server: { host: "", user: "", port: 22, key: "" },
                      })
                    }
                  >
                    SFTP
                  </button>
                </div>
                {draft.server && (
                  <>
                    {(["host", "port", "user", "key"] as const).map((field) => (
                      <label key={field}>
                        {field === "key"
                          ? "Private key file path (blank for agent)"
                          : field}
                        <input
                          type={field === "port" ? "number" : "text"}
                          value={draft.server![field]}
                          onChange={(e) =>
                            setDraft({
                              ...draft,
                              server: {
                                ...draft.server!,
                                [field]:
                                  field === "port"
                                    ? Number(e.target.value)
                                    : e.target.value,
                              },
                            })
                          }
                        />
                      </label>
                    ))}
                    <small>
                      Use a trusted host already verified in ~/.ssh/known_hosts.
                      Never paste a key or password.
                    </small>
                  </>
                )}
                <label>
                  Existing folder path
                  <input
                    value={draft.path}
                    onChange={(e) =>
                      setDraft({ ...draft, path: e.target.value })
                    }
                  />
                </label>
                {!draft.server && (
                  <Button
                    onPress={async () => {
                      try {
                        const path = await open({ directory: true });
                        if (path) setDraft({ path, server: null });
                      } catch (e) {
                        show("");
                        fail(String(e));
                      }
                    }}
                  >
                    <FolderOpen /> Browse folders
                  </Button>
                )}
                <Button
                  className="primary"
                  isDisabled={
                    !draft.path ||
                    (!!draft.server &&
                      (!draft.server.host ||
                        !draft.server.user ||
                        draft.server.port < 1))
                  }
                  onPress={() => {
                    useFolder();
                    setPage("Home");
                  }}
                >
                  Use folder
                </Button>
              </>
            )}
            {dialog === "Options" && (
              <>
                <label>
                  <input
                    type="checkbox"
                    checked={job.verify || job.operation === "Verify"}
                    disabled={["Verify", "Compare"].includes(job.operation)}
                    onChange={(e) =>
                      setJob({ ...job, verify: e.target.checked })
                    }
                  />{" "}
                  Verify new copies by reading them back
                </label>
                <label>
                  Skip names, separated by commas
                  <input
                    defaultValue={job.exclude.join(", ")}
                    onChange={(e) =>
                      setJob({
                        ...job,
                        exclude: e.target.value
                          .split(",")
                          .map((s) => s.trim())
                          .filter(Boolean),
                      })
                    }
                  />
                </label>
                <label>
                  MB/s per route · 0 for automatic
                  <input
                    type="number"
                    min="0"
                    value={job.limit_mbps}
                    onChange={(e) =>
                      setJob({
                        ...job,
                        limit_mbps: Math.max(
                          0,
                          Math.floor(Number(e.target.value)),
                        ),
                      })
                    }
                  />
                </label>
                <Button onPress={() => show("")}>Done</Button>
              </>
            )}
            {dialog === "Review plan" && (
              <>
                <p>
                  {text[0]} {text[4]}
                </p>
                {plan.map((p, i) => (
                  <article key={i}>
                    <b>
                      {label(job.sources[i] || job.sources[0])} →{" "}
                      {label(job.targets[i] || job.targets[0])}
                    </b>
                    <small>
                      {bytes(p.bytes)} · {p.files} files · {p.folders} folders ·{" "}
                      {p.differences} size differences · {p.message}
                    </small>
                  </article>
                ))}
                <p>
                  Content differences are checked during the run. Existing
                  destination-only files are kept.
                </p>
                <Button className="primary" onPress={start}>
                  Start {job.operation.toLowerCase()}
                </Button>
              </>
            )}
          </Dialog>
        </Modal>
      </ModalOverlay>
    </>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
