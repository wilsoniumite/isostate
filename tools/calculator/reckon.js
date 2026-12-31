// How much of everything it takes. No page in here: `node tools/calculator/try.js` runs the same sums.
//
// A node is a number. First the goods, then a year of each build (what its walls and machines wear out),
// then each build put up once, then the kilowatt hours that turn a wheel.

const at = (line, y) => line[1][y - line[0]] ?? null;      // [from which year, one value for each year]
const GATHER = 40;                                          // hours a tonne to pick up what is worn out (closing.rs, PICKS)

function openBook(D) {
  const G = D.goods.length, B = D.builds.length;
  const mains = D.goods.map(() => []), besides = D.goods.map(() => []);
  D.steps.forEach((s, n) => s.gives.forEach(([g, q], i) => (i ? besides : mains)[g].push([n, q])));
  return {
    D, G, B, WHEEL: G + 2 * B, mains, besides, cache: new Map(),
    current: D.goods.findIndex(g => g.key === 'electricity'),
    plantYear: b => G + b, putUp: b => G + B + b,
    isGood: n => n < G, buildOf: n => n >= G && n < G + 2 * B ? (n - G) % B : -1, isPutUp: n => n >= G + B && n < G + 2 * B,
  };
}

// The ways to a good in one year, the cheapest first. What only ever falls off beside something else has those ways.
function waysTo(K, g, y) {
  const key = g * 100 + y;
  if (!K.cache.has(key)) {
    const { D } = K;
    const line = beside => ([n, q]) => {
      const s = D.steps[n], whole = at(s.whole, y);
      const bears = s.shares && whole !== null ? at(s.shares, y)[s.gives.findIndex(([x]) => x === g)] : 1;
      return { step: n, out: q, beside, bears, whole: whole === null ? null : beside ? whole * s.gives[0][1] / at(s.shares, y)[0] * bears / q : whole, scrap: s.takes.some(([t]) => D.goods[t].old) };
    };
    let all = K.mains[g].map(line(false)).filter(w => w.whole !== null);
    if (!all.length && !D.goods[g].old) all = K.besides[g].map(line(true)).filter(w => w.whole !== null);
    K.cache.set(key, all.sort((a, b) => a.whole - b.whole));
  }
  return K.cache.get(key);
}

function chosenWay(K, g, y, st) {
  const all = waysTo(K, g, y), want = st.picks[K.D.goods[g].key];
  return (want && all.find(w => K.D.steps[w.step].key === want)) || (st.noScrap && all.find(w => !w.scrap)) || all[0] || null;
}

const cheapestFuel = (K, fuels, y) => {
  let best = -1, least = Infinity;
  for (const f of fuels) { const h = at(K.D.goods[f].hours, y), each = h === null ? Infinity : h / K.D.goods[f].mj; if (each < least) { least = each; best = f; } }
  return best;
};

function chosenWheel(K, y, st) {
  const all = K.D.turners[y];
  return all.find(t => st.wheel !== null && (t.good === null ? 'hands' : K.D.goods[t.good].key) === st.wheel) || all[0];
}

// What one of a node takes: goods and other nodes, hours by trade (-1 for anybody), hectares, a share of a plant.
function oneOf(K, n, y, st) {
  const { D } = K, one = { in: new Map(), hours: new Map(), ploughed: 0, rough: 0, beside: [], plant: null, way: null, waste: 0, water: 0, dug: 0, mark: null };
  const takes = (to, q) => { if (q > 0) one.in.set(to, (one.in.get(to) || 0) + q); };
  const works = (list, by) => list.forEach(([t, h]) => one.hours.set(t, (one.hours.get(t) || 0) + h * by));
  const burns = (mj, fuels) => { if (!(mj > 0)) return; const f = cheapestFuel(K, fuels, y); if (f >= 0) { takes(f, mj / D.goods[f].mj); one.fuel = f; } };

  if (n === K.WHEEL) {
    const t = chosenWheel(K, y, st);
    if (t.good !== null && st.wear) takes(t.good, t.wears);
    t.eats.forEach(([g, q]) => takes(g, q));
    burns(t.heat_mj, t.fuels);
    works([[-1, t.minding]], 1);
    one.wheel = t;
    return one;
  }
  const b = K.buildOf(n);
  if (b >= 0) {
    const build = D.builds[b], whole = K.isPutUp(n);
    let longest = 1;
    for (const p of build.parts) {
      const way = p.ways[at(p.chosen, y)];
      if (!way) { one.lacks = true; continue; }
      const by = whole ? 1 : 1 / way.years;
      longest = Math.max(longest, way.years);
      way.goods.forEach(([g, q]) => takes(g, q * by));
      works(way.hours, by);
      takes(K.WHEEL, way.power * by);
    }
    works(build.hours, whole ? 1 : 1 / longest);
    one.mark = build.mark;
    return one;
  }
  if (st.stops.includes(D.goods[n].key)) { one.bought = true; return one; }
  const way = chosenWay(K, n, y, st);
  if (!way) {
    const g = D.goods[n];
    one.heap = true;
    works([[-1, Math.min(at(g.hours, y) ?? Infinity, GATHER * g.tonnes)]], 1);
    return one;
  }
  // Nobody keeps a goat for its hide: what only falls off always answers for no more of the goat than it pays for.
  const s = D.steps[way.step], by = (way.beside || st.joint === 'share' ? way.bears : 1) / way.out;
  one.way = way;
  one.mark = s.mark;
  s.takes.forEach(([g, q]) => takes(g, q * by));
  if (st.wear) s.wears.forEach(([g, q]) => takes(g, q * by));
  works(s.hours, by);
  burns(s.heat_mj * by, s.fuels);
  takes(K.WHEEL, s.power * by);
  if (s.electric > 0 && K.current >= 0) takes(K.current, s.electric / 1000 * by);
  if (s.fodder > 0) {
    let feed = null, least = Infinity;
    for (const [g, q] of D.fodder) { const h = at(D.goods[g].hours, y); if (h !== null && h * q < least) { least = h * q; feed = [g, q]; } }
    if (feed) takes(feed[0], s.fodder * feed[1] * by);
  }
  if (s.plant) {
    one.plant = [s.plant[0], s.plant[1] * by];
    works(D.builds[s.plant[0]].crew, one.plant[1]);
    if (st.works) takes(K.plantYear(s.plant[0]), one.plant[1]);
  }
  one[s.rough ? 'rough' : 'ploughed'] = s.hectares * by;
  one.waste = s.waste_t * by;
  one.water = s.water_m3 * by;
  if (s.digs) one.dug = K.D.goods[n].tonnes + one.waste;
  one.doubt = s.key.includes('_sorting_');
  if (!way.beside && st.joint !== 'share') one.beside = s.gives.filter(([g]) => g !== n).map(([g, q]) => [g, q * by]);
  return one;
}

// Everything it takes to have the targets in the year y. Amounts are followed round until they no longer move,
// since coal takes steel and steel takes coal.
function reckon(K, st, y) {
  const goal = new Map();
  for (const t of st.targets) {
    const n = t.build ? K.putUp(K.D.builds.findIndex(b => b.key === t.key)) : K.D.goods.findIndex(g => g.key === t.key);
    goal.set(n, (goal.get(n) || 0) + t.n);
  }
  const ids = [...goal.keys()], place = new Map(ids.map((n, i) => [n, i])), ones = [];
  for (let i = 0; i < ids.length; i++) {
    ones[i] = oneOf(K, ids[i], y, st);
    for (const n of ones[i].in.keys()) if (!place.has(n)) { place.set(n, ids.length); ids.push(n); }
  }
  const N = ids.length, want = Float64Array.from(ids, n => goal.get(n) || 0);
  const list = ones.map(o => [...o.in].map(([n, q]) => [place.get(n), q]));
  const off = ones.map(o => o.beside.filter(([g]) => place.has(g)).map(([g, q]) => [place.get(g), q]));
  let need = want.slice(), credit = new Float64Array(N), made = need.slice(), rounds = 0, stirs = Infinity;
  while (rounds < 900 && stirs > 1e-9) {
    const next = want.slice(), fell = new Float64Array(N);
    for (let i = 0; i < N; i++) {
      made[i] = Math.max(0, need[i] - credit[i]);
      for (const [j, q] of list[i]) next[j] += q * made[i];
      if (st.joint === 'back') for (const [j, q] of off[i]) fell[j] += q * made[i];
    }
    stirs = 0;
    for (let i = 0; i < N; i++) {
      if (st.joint === 'back') { const c = 0.5 * credit[i] + 0.5 * Math.min(fell[i], next[i]); stirs = Math.max(stirs, Math.abs(c - credit[i]) / (next[i] || 1)); credit[i] = c; }
      if (next[i] > 0) stirs = Math.max(stirs, Math.abs(next[i] - need[i]) / next[i]);
      need[i] = next[i];
    }
    rounds++;
    if (need.some(x => !(x < 1e15))) return { runsAway: true, y };
  }
  if (stirs > 1e-3) return { runsAway: true, y };

  // Hours in one of each, everything before it counted. What fell off beside something else carries none of its own.
  const own = ones.map(o => { let h = 0; for (const x of o.hours.values()) h += x; return h; });
  const share = Float64Array.from(need, (x, i) => x > 0 ? made[i] / x : 1);
  let each = Float64Array.from(own);
  for (let r = 0; r < 900; r++) {
    let moved = 0;
    const next = new Float64Array(N);
    for (let i = 0; i < N; i++) {
      let h = own[i];
      for (const [j, q] of list[i]) h += q * each[j] * share[j];
      moved = Math.max(moved, Math.abs(h - each[i]) / (h || 1));
      next[i] = h;
    }
    each = next;
    if (moved < 1e-9) break;
  }

  const nodes = ids.map((id, i) => ({ id, need: need[i], made: made[i], credit: credit[i], each: each[i] * share[i], fresh: each[i], own: own[i] * made[i], through: need[i] * each[i] * share[i], goal: want[i], one: ones[i] }));
  const edges = [];
  list.forEach((l, i) => l.forEach(([j, q]) => { const amount = q * made[i]; if (amount > 0) edges.push({ from: ids[j], to: ids[i], amount, hours: amount * each[j] * share[j], tonnes: ids[j] < K.G ? amount * K.D.goods[ids[j]].tonnes : 0 }); }));

  const trades = new Map(), marks = new Map(), plants = new Map(), over = new Map(), dug = [], bought = [];
  const sum = { hours: 0, ploughed: 0, rough: 0, waste: 0, water: 0, dug: 0, kwh: 0 };
  nodes.forEach(({ id, made, need, one, own }) => {
    for (const [t, h] of one.hours) trades.set(t, (trades.get(t) || 0) + h * made);
    if (own > 0) marks.set(one.mark, (marks.get(one.mark) || 0) + own);
    if (one.plant) plants.set(one.plant[0], (plants.get(one.plant[0]) || 0) + one.plant[1] * made);
    for (const [g, q] of one.beside) if (q * made > 0) over.set(g, (over.get(g) || 0) + q * made);
    sum.hours += own;
    for (const k of ['ploughed', 'rough', 'waste', 'water', 'dug']) sum[k] += one[k] * made;
    if (one.dug > 0) dug.push([id, made]);
    if (one.bought) bought.push([id, need]);
    if (id === K.WHEEL) sum.kwh = need;
  });
  // What was taken back is no longer over.
  nodes.forEach(({ id, credit }) => { if (credit > 0 && over.has(id)) over.set(id, Math.max(0, over.get(id) - credit)); });
  return { y, nodes, edges, sum, trades, marks, plants, over, dug, bought, rounds, of: new Map(nodes.map(n => [n.id, n])) };
}

if (typeof module !== 'undefined') module.exports = { openBook, waysTo, chosenWay, chosenWheel, reckon, at };
