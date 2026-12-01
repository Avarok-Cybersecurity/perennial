// Runs every benchmark cell in 5 fresh processes, in random order, and appends one JSON line
// per process to bench/results/<date>-<machine>.jsonl with the machine recorded on each line.
// Waits while the 1-minute load is >= MAX_LOAD or another benchmark is running.
// Usage: node bench/drive.mjs [--n 1000,100000] [--family vector,hashmap] [--reps 5]
import { execFileSync, spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync } from 'node:fs';
import os from 'node:os';

const MAX_LOAD = 6;
const FOREIGN_BENCH = 'bench/whole/run.mjs';
const arg = (name, fallback) => {
  const i = process.argv.indexOf(`--${name}`);
  return i < 0 ? fallback : process.argv[i + 1];
};
const sizes = arg('n', '1000,100000,1000000').split(',').map(Number);
const families = arg('family', 'ordmap,hashmap,vector,resolver').split(',');
const reps = Number(arg('reps', '5'));
const root = new URL('..', import.meta.url).pathname;
const bin = `${root}bench/target/release/perennial-bench`;

execFileSync('cargo', ['build', '--release', '--manifest-path', `${root}bench/Cargo.toml`], {
  stdio: 'inherit',
  env: { ...process.env, CARGO_BUILD_JOBS: '4' },
});

const sh = (cmd, args) => execFileSync(cmd, args, { encoding: 'utf8' }).trim();
const machine = {
  cpu: os.cpus()[0].model,
  cores: os.cpus().length,
  ramGB: Math.round(os.totalmem() / 2 ** 30),
  os: `${os.type()} ${os.release()} ${os.arch()}`,
  rustc: sh('rustc', ['--version']),
};
const cells = sh(bin, ['list', sizes.join(',')])
  .split('\n')
  .map((l) => l.split(' '))
  .filter(([family]) => families.includes(family))
  .map(([family, contender, workload, n]) => [family, contender, workload, Number(n)]);

function quiet() {
  const busy = spawnSync('pgrep', ['-f', FOREIGN_BENCH]).status === 0;
  return !busy && os.loadavg()[0] < MAX_LOAD;
}
function waitQuiet() {
  while (!quiet()) spawnSync('sleep', ['30']);
}
function shuffle(a) {
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

const stamp = new Date().toISOString().slice(0, 10);
const host = machine.cpu.replace(/[^A-Za-z0-9]+/g, '-').toLowerCase();
mkdirSync(`${root}bench/results`, { recursive: true });
const out = `${root}bench/results/${stamp}-${host}.jsonl`;
const plan = [];
for (let rep = 1; rep <= reps; rep++) {
  plan.push(...shuffle(cells.map((c) => [...c, rep])));
}
let done = 0;
for (const [family, contender, workload, n, rep] of plan) {
  waitQuiet();
  const load1 = Number(os.loadavg()[0].toFixed(2));
  const line = sh(bin, [family, contender, workload, String(n)]);
  appendFileSync(out, JSON.stringify({ ...JSON.parse(line), rep, load1, ...machine }) + '\n');
  done += 1;
  if (done % 50 === 0) console.log(`${done}/${plan.length}`);
}
console.log(`wrote ${out}`);
