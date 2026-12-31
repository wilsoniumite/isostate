// The flowchart. Two ways to lay it out: one chain from the ground at the left to what is wanted at the right,
// and all goods at once, by kind from top to bottom and by the year in which each could first be made.
// What a good sends on runs along one trunk, from which each user branches off.

const GROUPS = [
  ['Ore and stone', ['ore', 'stone'], '#c98500'], ['Fuel', ['fuel'], '#e66767'], ['Metal', ['metal'], '#3987e5'], ['Chemicals', ['chemical'], '#9085e9'],
  ['Food and farm', ['food'], '#008300'], ['Cloth and wood', ['cloth', 'wood'], '#d55181'], ['Machines and vehicles', ['machine', 'vehicle'], '#199e70'], ['Household and services', ['house', 'message', 'service'], '#d95926'],
];
const WORKS_INK = '#b9c4c0';
const SURE = { read: ['Read in a source', '#e8f1ff'], read_before: ['Read for the earlier game', '#b7d3f6'], worked_out: ['Worked out', '#86b6ef'], unchecked: ['From memory', '#3987e5'], chosen: ['A guess', '#d95926'] };

// Places in order, each as near to where it wants to be as those beside it allow.
function settleRow(row, wants, apart) {
  const blocks = [];
  let before = 0;
  row.forEach((n, i) => {
    if (i) before += apart(row[i - 1], n);
    let b = { sum: (wants[i][0] - before) * wants[i][1], weight: wants[i][1], from: i };
    while (blocks.length && blocks.at(-1).sum / blocks.at(-1).weight > b.sum / b.weight) { const a = blocks.pop(); b = { sum: a.sum + b.sum, weight: a.weight + b.weight, from: a.from }; }
    blocks.push(b);
  });
  let at = 0;
  const out = [];
  blocks.forEach((b, k) => { const end = blocks[k + 1]?.from ?? row.length; for (let i = b.from; i < end; i++) { if (i) at += apart(row[i - 1], row[i]); out.push(b.sum / b.weight + at); } });
  return out;
}

function layChain(R, sizeOf) {
  // How far a thing stands from the goal is how many steps its work goes there, one road weighed with another. Were it
  // the longest road, a nail in a pump of a mine would push the ore of the goal itself away into the distance.
  const outs = new Map(R.nodes.map(n => [n.id, []])), goal = new Set(R.nodes.filter(n => n.goal > 0).map(n => n.id));
  R.edges.forEach(e => outs.get(e.from).push(e));
  const all = new Map([...outs].map(([n, l]) => [n, l.reduce((s, e) => s + e.hours, 0) || 1]));
  let deep = new Map(R.nodes.map(n => [n.id, goal.has(n.id) ? 0 : 1]));
  for (let turn = 0; turn < 300; turn++) deep = new Map(R.nodes.map(({ id }) => [id, goal.has(id) ? 0 : 1 + outs.get(id).reduce((s, e) => s + e.hours * deep.get(e.to), 0) / all.get(id)]));
  const rank = new Map(R.nodes.map(({ id }) => [id, Math.round(deep.get(id))]));
  // What mostly goes into one thing stands before it.
  for (let turn = 0; turn < 40; turn++) {
    let moved = false;
    for (const e of R.edges) if (!goal.has(e.from) && e.hours > 0.3 * all.get(e.from) && rank.get(e.from) <= rank.get(e.to) && rank.get(e.to) < Math.round(deep.get(e.from)) + 3) { rank.set(e.from, rank.get(e.to) + 1); moved = true; }
    if (!moved) break;
  }
  const used = [...new Set(rank.values())].sort((a, b) => a - b);
  rank.forEach((v, n) => rank.set(n, used.indexOf(v)));
  const back = new Set(R.edges.filter(e => rank.get(e.from) <= rank.get(e.to)));

  // Trunks: one bend in each column that a good has to pass on its way to its furthest user.
  const cells = new Map(), rows = [], links = [];
  const cell = (key, r, real) => { const c = { key, r, real, y: 0, next: [], prev: [], size: real === null ? 7 : sizeOf(real) }; cells.set(key, c); (rows[r] ||= []).push(c); return c; };
  R.nodes.toSorted((a, b) => b.through - a.through).forEach(({ id }) => cell(id, rank.get(id), id));
  const joined = new Map();
  const join = (a, b, e) => { const key = a.key + '>' + b.key; let l = joined.get(key); if (!l) { l = { a, b, edges: [] }; joined.set(key, l); links.push(l); a.next.push(b); b.prev.push(a); } l.edges.push(e); };
  for (const e of R.edges) {
    if (back.has(e)) continue;
    let from = cells.get(e.from);
    for (let r = from.r - 1; r > rank.get(e.to); r--) { const key = `${e.from}@${r}`, bend = cells.get(key) || cell(key, r, null); join(from, bend, e); from = bend; }
    join(from, cells.get(e.to), e);
  }
  const put = row => row.forEach((c, i) => { c.i = i; });
  rows.forEach(put);
  const middle = (c, side) => side.length ? side.reduce((s, x) => s + x.i, 0) / side.length : c.i;
  const crossings = () => {
    let sum = 0;
    for (let r = 1; r < rows.length; r++) {
      const ends = rows[r].flatMap(c => c.next.map(n => n.i).sort((a, b) => a - b)), tree = new Int32Array(rows[r - 1].length + 2);
      ends.forEach((x, k) => { let s = 0; for (let i = x + 1; i > 0; i -= i & -i) s += tree[i]; sum += k - s; for (let i = x + 1; i < tree.length; i += i & -i) tree[i]++; });
    }
    return sum;
  };
  let best = null, least = Infinity;
  for (let turn = 0; turn < 14; turn++) {
    const down = turn % 2 === 0;
    for (let k = 0; k < rows.length; k++) {
      const row = rows[down ? k : rows.length - 1 - k];
      row.forEach(c => { c.wish = middle(c, down ? c.next : c.prev); });
      row.sort((a, b) => a.wish - b.wish || a.i - b.i); put(row);
    }
    const now = crossings();
    if (now < least) { least = now; best = rows.map(r => r.slice()); }
  }
  best?.forEach((r, k) => { rows[k] = r; put(r); });
  const apart = (a, b) => (a.size + b.size) / 2 + (a.real === null && b.real === null ? 4 : a.real === null || b.real === null ? 8 : 12);
  rows.forEach(row => { let y = 0; row.forEach((c, i) => { if (i) y += apart(row[i - 1], c); c.y = y; }); row.forEach(c => { c.y -= y / 2; }); });
  for (let turn = 0; turn < 24; turn++) {
    for (let k = 0; k < rows.length; k++) {
      const row = rows[turn % 2 ? k : rows.length - 1 - k];
      const wants = row.map(c => {
        const near = turn % 2 ? c.next : c.prev, all = near.length ? near : c.next.concat(c.prev);
        // Trunks would rather be straight than anything else.
        const weight = c.real === null ? 6 : 1;
        return all.length ? [all.reduce((s, x) => s + x.y * (x.real === null ? 3 : 1), 0) / all.reduce((s, x) => s + (x.real === null ? 3 : 1), 0), weight] : [c.y, weight];
      });
      settleRow(row, wants, apart).forEach((y, i) => { row[i].y = y; });
    }
  }
  const high = Math.max(...rows.map(r => r.at(-1).y - r[0].y + 90)), wide = Math.max(190, Math.min(760, high * 1.6 / rows.length)), places = new Map();
  // A crowded column stands in two, three or four files, so that there is room for the names.
  rows.forEach(row => { const some = row.filter(c => c.real !== null), files = Math.min(4, Math.floor(wide / 170), Math.ceil(some.length / 9)); some.forEach((c, i) => { c.aside = files > 1 ? ((i % files) / (files - 1) - 0.5) * wide * 0.68 : 0; }); });
  cells.forEach(c => { c.x = -c.r * wide + (c.aside || 0); if (c.real !== null) places.set(c.real, { x: c.x, y: c.y }); });
  return { places, links: links.map(l => ({ from: l.a.key, to: l.b.key, a: l.a, b: l.b, edges: l.edges })), back: [...back] };
}

// All goods. Those of 1750 stand in a block at the left, the others in the column of their five years.
function layWeb(K) {
  const { D } = K, W = 128, H = 92, places = new Map(), lanes = [], columns = [];
  const groupOf = D.goods.map(g => GROUPS.findIndex(([, f]) => f.includes(g.family)));
  const born = D.goods.map(g => g.hours[0]);
  const late = [...new Set(born.filter(b => b > 0 && b < D.years.length))].sort((a, b) => a - b);
  // How many steps from the ground, so that the old ones stand in some order.
  const deep = new Map();
  const depth = (g, on = new Set()) => {
    if (deep.has(g)) return deep.get(g);
    if (on.has(g)) return 0;
    on.add(g);
    const w = waysTo(K, g, Math.min(born[g], D.years.length - 1))[0];
    const d = w ? 1 + Math.max(0, ...D.steps[w.step].takes.map(([t]) => depth(t, on))) : 0;
    on.delete(g); deep.set(g, d);
    return d;
  };
  D.goods.forEach((_, g) => depth(g));
  const lists = GROUPS.map((_, l) => D.goods.map((_, g) => g).filter(g => groupOf[g] === l));
  const rowsIn = lists.map(l => Math.max(2, Math.ceil(l.filter(g => born[g] === 0).length / 9), ...late.map(b => l.filter(g => born[g] === b).length)));
  const oldWide = Math.max(...lists.map((l, k) => Math.ceil(l.filter(g => born[g] === 0).length / rowsIn[k])));
  let x = oldWide * W + 60;
  const columnAt = new Map();
  late.forEach(b => { columnAt.set(b, x); columns.push({ x, year: D.years[b], y: b }); x += W; });
  let y = 0;
  lists.forEach((l, k) => {
    const high = rowsIn[k] * H;
    lanes.push({ name: GROUPS[k][0], ink: GROUPS[k][2], y, high });
    l.filter(g => born[g] === 0).sort((a, b) => deep.get(a) - deep.get(b) || a - b).forEach((g, i) => places.set(g, { x: Math.floor(i / rowsIn[k]) * W, y: y + (i % rowsIn[k] + 0.5) * H }));
    late.forEach(b => { const some = l.filter(g => born[g] === b); some.forEach((g, i) => places.set(g, { x: columnAt.get(b), y: y + (i + 0.5 + (rowsIn[k] - some.length) / 2) * H })); });
    l.filter(g => born[g] >= D.years.length).forEach((g, i) => places.set(g, { x: x + W * (1 + Math.floor(i / rowsIn[k])), y: y + (i % rowsIn[k] + 0.5) * H }));
    y += high + 26;
  });
  return { places, lanes, columns, oldWide: oldWide * W, wide: x, high: y, W };
}

if (typeof module !== 'undefined') module.exports = { layChain, layWeb, GROUPS };
