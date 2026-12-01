// Generates the perennial mark: two versions of one tree. Each root (left: the original, right:
// the updated copy) owns one fresh child, and both point at the same shared subtree — structural
// sharing drawn literally. Colours come from assets/palette.json (SSOT).
// Usage: node scripts/brand-mark.mjs   (writes assets/mark.svg and assets/mark-ondark.svg)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const ASSETS = new URL('../assets/', import.meta.url);
const STROKE = 4;
const NODES = {
  rootA: { x: 20, y: 11, r: 7, tone: 'shared' },
  rootB: { x: 44, y: 11, r: 7, tone: 'fresh' },
  ownA: { x: 9, y: 33, r: 5.5, tone: 'shared' },
  ownB: { x: 55, y: 33, r: 5.5, tone: 'fresh' },
  shared: { x: 32, y: 33, r: 6, tone: 'shared' },
  leafL: { x: 22, y: 54, r: 5.5, tone: 'shared' },
  leafR: { x: 42, y: 54, r: 5.5, tone: 'shared' },
};
const EDGES = [
  ['rootA', 'ownA', 'shared'],
  ['rootA', 'shared', 'shared'],
  ['rootB', 'shared', 'fresh'],
  ['rootB', 'ownB', 'fresh'],
  ['shared', 'leafL', 'shared'],
  ['shared', 'leafR', 'shared'],
];

export function markBody(colors) {
  const lines = EDGES.map(([a, b, tone]) => {
    const [p, q] = [NODES[a], NODES[b]];
    return `<line x1="${p.x}" y1="${p.y}" x2="${q.x}" y2="${q.y}" stroke="${colors[tone]}" stroke-width="${STROKE}" stroke-linecap="round"/>`;
  });
  const dots = Object.values(NODES).map(
    (n) => `<circle cx="${n.x}" cy="${n.y}" r="${n.r}" fill="${colors[n.tone]}"/>`,
  );
  return [...lines, ...dots].join('\n  ');
}

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('palette.json', ASSETS), 'utf8'));
}

function markSvg(colors, name) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colors)}
</svg>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const p = loadPalette();
  writeFileSync(new URL('mark.svg', ASSETS), markSvg(p.mark.light, p.name));
  writeFileSync(new URL('mark-ondark.svg', ASSETS), markSvg(p.mark.dark, p.name));
  console.log('wrote assets/mark.svg, assets/mark-ondark.svg');
}
