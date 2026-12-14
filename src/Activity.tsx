import { invoke } from "@tauri-apps/api/core";
import { Pause, Play, Square } from "lucide-react";
import { bytes, label, mapping, percent, totals, type Run } from "./model";
import styles from "./activity.module.css";

function Tiles({ value }: { value: number }) {
  return (
    <div aria-hidden className={styles.tiles}>
      {Array.from({ length: 100 }, (_, i) => (
        <i
          key={i}
          className={
            90 - 10 * Math.floor(i / 10) + (i % 10) < value ? styles.full : ""
          }
        />
      ))}
    </div>
  );
}
export function Activity({
  run,
  fail,
}: {
  run: Run;
  fail: (s: string) => void;
}) {
  const { job, progress, plan } = run;
  const incoming = job.sources.length > 1;
  const total = totals(job, plan);
  const count = plan.length;
  const overall = progress.every((p, i) => percent(p, plan[i]) === 100)
    ? 100
    : Math.min(
        99,
        Math.floor(
          (progress.reduce((a, p) => a + p.processed, 0) * 100) /
            Math.max(1, total.bytes),
        ),
      );
  const center = incoming ? job.targets[0] : job.sources[0];
  const command = (index: number, command: string) =>
    invoke("action", { id: run.id, index, command }).catch((e) =>
      fail(String(e)),
    );
  const reading = ["Verify", "Compare"].includes(job.operation);
  return (
    <section>
      <h1>
        {job.operation} · {count}{" "}
        {incoming ? "sources" : count === 1 ? "destination" : "destinations"}
      </h1>
      <div className={styles.metrics}>
        <div>
          Selected<b>{bytes(total.bytes)}</b>
        </div>
        <div>
          Files<b>{total.files.toLocaleString()}</b>
        </div>
        <div>
          Folders<b>{total.folders.toLocaleString()}</b>
        </div>
      </div>
      <div className={styles.map + " " + (incoming ? styles.reverse : "")}>
        <div className={styles.center}>
          <strong>{center.server?.host || "This computer"}</strong>
          <Tiles value={incoming ? overall : 100} />
          <small>{incoming ? overall + "%" : bytes(total.bytes)}</small>
        </div>
        <div className={styles.links}>
          <svg aria-hidden viewBox="0 0 100 100" preserveAspectRatio="none">
            <path d="M0 50 H16" />
            {incoming && <polygon points="0,50 5,48 5,52" />}
            {progress.map((p, i) => {
              const y = (100 * (i + 0.5)) / count;
              const line = "M16 50 C34 50 38 " + y + " 67 " + y + " H96";
              const moving =
                run.active[i] &&
                p.speed > 0 &&
                ["Backup", "Copy"].includes(p.phase);
              return (
                <g key={i}>
                  <path d={line} />
                  {!incoming && (
                    <polygon
                      points={`95,${y - 6 / count} 100,${y} 95,${y + 6 / count}`}
                    />
                  )}
                  {moving && (
                    <path
                      d={line}
                      className={styles.stream}
                      style={{
                        animationDuration:
                          Math.max(
                            0.35,
                            2 / Math.sqrt(p.speed / 1000000),
                          ).toFixed(2) + "s",
                      }}
                    />
                  )}
                </g>
              );
            })}
          </svg>
        </div>
        <div>
          {progress.map((p, i) => {
            const endpoint = incoming ? job.sources[i] : job.targets[i];
            const ratio = percent(p, plan[i]);
            return (
              <div className={styles.destination} key={i}>
                <Tiles value={incoming ? 100 : ratio} />
                <div>
                  <strong>
                    {endpoint.server?.host ||
                      endpoint.path.split(/[\\/]/).filter(Boolean).at(-1) ||
                      label(endpoint)}
                  </strong>
                  <b>{ratio}%</b>
                  <small>{p.phase || "Starting"}</small>
                </div>
              </div>
            );
          })}
        </div>
      </div>
      <p className="muted">
        {reading ? "Read-only checks" : "Originals stay on the source."} Closing
        the window during an active job keeps Syncoba in the tray.
      </p>
      {progress.map((p, k) => {
        const route = mapping(job, k);
        return (
          <article key={k}>
            <div className="row">
              <b className="path">
                {route.from} → {route.to}
              </b>
              {run.active[k] && (
                <>
                  <button
                    onClick={() =>
                      command(k, p.phase === "Paused" ? "resume" : "pause")
                    }
                  >
                    {p.phase === "Paused" ? <Play /> : <Pause />}
                    {p.phase === "Paused" ? "Resume" : "Pause"}
                  </button>
                  <button onClick={() => command(k, "stop")}>
                    <Square /> Stop
                  </button>
                </>
              )}
            </div>
            <small>
              {p.phase} · {p.copied} copied · {p.checked} checked ·{" "}
              {p.differences} differences{" "}
              {p.speed > 0 &&
              run.active[k] &&
              ["Copy", "Backup"].includes(p.phase)
                ? " · " + bytes(p.speed) + "/s"
                : ""}
            </small>
            {p.current && <small>{p.current}</small>}
            {p.message && <p role="alert">{p.message}</p>}
          </article>
        );
      })}
    </section>
  );
}
