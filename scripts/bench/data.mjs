// Loads benchmark JSON lines and reduces them to medians per cell. The single source for the
// README table, the charts and every number quoted elsewhere.
import { readFileSync } from 'node:fs';

export function loadRecords(files) {
  const records = files.flatMap((file) =>
    readFileSync(file, 'utf8')
      .split('\n')
      .filter((line) => line.trim() !== '')
      .map((line) => JSON.parse(line)),
  );
  const machines = new Set(records.map((r) => `${r.cpu}, ${r.cores} cores, ${r.ramGB} GB, ${r.os}, ${r.rustc}`));
  if (machines.size !== 1) throw new Error(`results mix machines: ${[...machines].join(' | ')}`);
  return { records, machine: [...machines][0] };
}

export function median(values) {
  if (values.length === 0) return null;
  const s = [...values].sort((a, b) => a - b);
  const mid = Math.floor(s.length / 2);
  return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
}

/** Median ns/op of one cell over its repetitions, or null when the cell was not measured. */
export function cell(records, family, contender, workload, n) {
  const values = records
    .filter((r) => r.family === family && r.contender === contender && r.workload === workload && r.n === n)
    .map((r) => r.nsPerOp);
  return median(values);
}

export function reps(records) {
  const counts = new Map();
  for (const r of records) {
    const key = `${r.family}/${r.contender}/${r.workload}/${r.n}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return Math.min(...counts.values());
}

export const fmtNs = (v) => (v === null ? '–' : v >= 1000 ? `${(v / 1000).toFixed(v >= 1e4 ? 1 : 2)} µs` : `${v.toFixed(v >= 100 ? 0 : v >= 10 ? 1 : 2)} ns`);
export const fmtRatio = (ours, theirs) => (ours === null || theirs === null ? '–' : `${(theirs / ours).toFixed(2)}×`);
