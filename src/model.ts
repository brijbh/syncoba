// Serializable contract shared with the headless transfer engine.
export type Server = { host: string; port: number; user: string; key: string };
export type Location = { path: string; server: Server | null };
export const emptyLocation = (): Location => ({ path: "", server: null });
export const operations = ["Copy", "Backup", "Compare", "Verify"] as const;
export type Operation = (typeof operations)[number];
export type Job = {
  operation: Operation;
  sources: Location[];
  targets: Location[];
  watch: boolean;
  verify: boolean;
  exclude: string[];
  limit_mbps: number;
};
export const initialJob: Job = {
  operation: "Backup",
  sources: [emptyLocation()],
  targets: [emptyLocation()],
  watch: true,
  verify: true,
  exclude: [],
  limit_mbps: 0,
};
export type Progress = {
  phase: string;
  files: number;
  folders: number;
  bytes: number;
  processed: number;
  copied: number;
  matched: number;
  differences: number;
  checked: number;
  current: string;
  message: string;
  speed: number;
};
export type Run = {
  id: number;
  job: Job;
  plan: Progress[];
  progress: Progress[];
  active: boolean[];
};
export const label = (loc: Location) =>
  loc.server ? loc.server.host + ":" + loc.path : loc.path;
export function bytes(value: number) {
  const units = ["B", "KB", "MB", "GB", "TB", "PB"];
  let n = 0;
  while (value >= 1000 && n < units.length - 1) {
    value /= 1000;
    n++;
  }
  return (
    value.toLocaleString(undefined, { maximumFractionDigits: 1 }) +
    " " +
    units[n]
  );
}
export function mapping(job: Job, k: number) {
  const from = job.sources[k] ?? job.sources[0];
  const to = job.targets[k] ?? job.targets[0];
  const folder =
    job.sources.length > 1
      ? "/" + from.path.split(/[\\/]/).filter(Boolean).at(-1)
      : "";
  return { from: label(from), to: label(to) + folder };
}
export function totals(job: Job, plan: Progress[]) {
  // One source copied to N destinations should count only once in the selection.
  return plan
    .slice(0, job.sources.length)
    .reduce(
      (sum, p) => ({
        files: sum.files + p.files,
        folders: sum.folders + p.folders,
        bytes: sum.bytes + p.bytes,
      }),
      { bytes: 0, files: 0, folders: 0 },
    );
}
export function percent(p: Progress, plan: Progress) {
  return ["Complete", "Watching", "Differences"].includes(p.phase)
    ? 100
    : Math.min(99, Math.floor((100 * p.processed) / Math.max(plan.bytes, 1)));
}
function field(input: string | number) {
  let text = String(input);
  if (/^\s*[=+@-]/.test(text)) text = "'" + text;
  return '"' + text.replaceAll('"', '""') + '"';
}
export function exportReport(run: Run) {
  const rows = run.progress.map((p, k) => {
    const route = mapping(run.job, k);
    return [
      new Date(run.id).toISOString(),
      run.job.operation,
      route.from,
      route.to,
      p.phase,
      p.files,
      p.folders,
      p.bytes,
      p.copied,
      p.checked,
      p.matched,
      p.differences,
      p.message,
    ];
  });
  const header = [
    "Started UTC",
    "Operation",
    "Source",
    "Destination",
    "State",
    "Files",
    "Folders",
    "Bytes",
    "Copied",
    "Content checked",
    "Identical",
    "Differences",
    "Message",
  ];
  const csv =
    "\uFEFF" +
    [header, ...rows].map((row) => row.map(field).join(",")).join("\r\n") +
    "\r\n";
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    new Blob([csv], { type: "text/csv;charset=utf-8" }),
  );
  a.download = "Syncoba-" + run.id + ".csv";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 3000);
}
