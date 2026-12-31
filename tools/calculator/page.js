{
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
const KEEP = 'isostate-calculator-1';

let D, K, web, R, lay, y = 20, picked = null, hover = null, sheet, undo = [], since = null, playing = null, asked = 0;
let st = { targets: [{ key: 'track_metre', build: true, n: 1000 }], year: 1850, picks: {}, stops: [], wheel: null, wear: true, works: false, joint: 'share', noScrap: false, mode: 'chain', width: 'hours', ink: 'kind', least: 0 };
const TRIES = [
  ['A plough, 1750', 'plough', false, 1, 1750], ['A cottage, 1750', 'cottage', true, 1, 1750], ['A kilometre of railway, 1850', 'track_metre', true, 1000, 1850], ['A steamship, 1870', 'steamship', false, 1, 1870],
  ['A tonne of cotton cloth, 1890', 'cotton_cloth', false, 1, 1890], ['A tower block, 1960', 'tower_block', true, 1, 1960], ['A modern car, 2000', 'modern_car', false, 1, 2000],
];

// ---------------------------------------------------------------- words and numbers

function fmt(x) {
  const a = Math.abs(x);
  if (!a) return '0';
  if (a >= 1e6) return (x / 1e6).toLocaleString('en', { maximumFractionDigits: a >= 1e7 ? 0 : 1 }) + ' million';
  if (a >= 100) return x.toLocaleString('en', { maximumFractionDigits: 0 });
  if (a >= 1) return x.toLocaleString('en', { maximumFractionDigits: a >= 10 ? 1 : 2 });
  if (a >= 1e-4) return x.toLocaleString('en', { maximumSignificantDigits: 2, maximumFractionDigits: 6 });
  return 'under 0.0001';
}
const SMALLER = { t: [['t', 1], ['kg', 1e3], ['g', 1e6], ['mg', 1e9]], MWh: [['MWh', 1], ['kWh', 1e3], ['Wh', 1e6]], 'm³': [['m³', 1], ['litres', 1e3], ['ml', 1e6]] };
function measured(x, unit) {
  const all = SMALLER[unit];
  if (all) { const [u, by] = all.find(([, by]) => x * by >= 0.995) || all.at(-1); return `${fmt(x * by)} ${u}`; }
  return unit ? `${fmt(x)} ${unit}` : fmt(x);
}
const hoursOf = h => h >= 1 ? `${fmt(h)} h` : h >= 1 / 60 ? `${fmt(h * 60)} min` : `${fmt(h * 3600)} s`;
const percent = x => x >= 0.0995 ? `${Math.round(x * 100)}%` : x >= 0.001 ? `${fmt(+(x * 100).toPrecision(2))}%` : x > 0 ? 'under 0.1%' : '0%';
const nameOf = n => n === K.WHEEL ? 'Turning and lifting' : n < K.G ? D.goods[n].name : D.builds[K.buildOf(n)].name + (K.isPutUp(n) ? '' : ', kept up');
const amountOf = (n, x) => n === K.WHEEL ? measured(x / 1000, 'MWh') : n < K.G ? measured(x, D.goods[n].unit) : K.isPutUp(n) ? (D.builds[K.buildOf(n)].kind === 'waypiece' ? `${fmt(x)} m` : fmt(x)) : `${fmt(x)} years`;
const tradeOf = t => t < 0 ? 'Anybody' : D.trades[t].name;
const kindOf = n => n >= K.G ? -1 : GROUPS.findIndex(([, f]) => f.includes(D.goods[n].family));
const inkOf = x => st.ink === 'sure' ? (x.one.mark ? SURE[x.one.mark][1] : WORKS_INK) : kindOf(x.id) < 0 ? WORKS_INK : GROUPS[kindOf(x.id)][2];
const yearsSince = s => { const l = s.ideas.at(-1); return l === undefined ? null : D.ideas[l]; };

function wayName(s) {
  let name = s.name;
  if (!name) {
    const [good, ...rest] = s.key.split('.'), what = rest.join('.').replaceAll('_', ' ');
    name = what.endsWith(' kept') || what.endsWith('.kept') ? `Keeping ${what.slice(0, -5)}` : what.endsWith('.killed') ? `Killing ${what.slice(0, -7)}` : what === 'felled' ? 'Felled in a wood' : what === 'picked' ? 'Picked up from door to door' : `A field of ${what || good}`;
  }
  if (name.startsWith('A way of making')) { const rest = s.key.split('+')[0].split('.').slice(1).join(' ').replaceAll('_', ' '); name = rest[0].toUpperCase() + rest.slice(1); }
  if (s.key.includes('_sorting_')) name = `Sorted out of ${D.goods[s.takes[0][0]].name.toLowerCase()}`;
  if (s.lies) name += `, ${fmt(s.lies[0])} to ${fmt(s.lies[1])} m deep`;
  return name;
}
const iconAt = n => n === K.WHEEL ? (R?.of.get(n)?.one.wheel.good ?? K.G + D.builds.length) : n < K.G ? n : K.G + K.buildOf(n);
function pic(n, size) {
  const i = typeof n === 'string' ? K.G + K.B + +n : iconAt(n), { across } = D.icons, by = size * across;
  return `<span class="pic" style="width:${size}px;height:${size}px;background-size:${by}px auto;background-position:-${i % across * size}px -${Math.floor(i / across) * size}px"></span>`;
}

// ---------------------------------------------------------------- what is asked for

const keep = () => { try { localStorage.setItem(KEEP, JSON.stringify(st)); } catch { } };
function change(does, quiet) {
  const before = JSON.stringify(st);
  does(st);
  const after = JSON.stringify(st);
  if (before === after) return;
  if (!quiet) { undo.push(before); if (undo.length > 100) undo.shift(); }
  renew(before);
}
function renew(before) {
  y = Math.max(0, D.years.indexOf(st.year));
  const now = reckon(K, st, y);
  if (now.runsAway && before) {
    st = JSON.parse(before); undo.pop(); y = D.years.indexOf(st.year);
    $('caption').textContent = 'That way goes round in a circle: it takes more of something than it helps to make. Nothing was changed.';
    return;
  }
  R = now;
  if (picked !== null && !R.of.has(picked)) picked = null;
  if (picked === null) picked = R.nodes.find(n => n.goal > 0)?.id ?? null;
  hover = null;
  keep(); drawAll(); place(true); followYears();
}

function drawAll() { goals(); card(); bill(); works(); table(); buttons(); }
function buttons() {
  $('undo').disabled = !undo.length;
  $('fresh').disabled = !Object.keys(st.picks).length && !st.stops.length && st.wheel === null;
  $('m-chain').setAttribute('aria-pressed', st.mode === 'chain'); $('m-web').setAttribute('aria-pressed', st.mode === 'web');
  $('widths').value = st.width; $('inks').value = st.ink; $('least').value = String(st.least);
  for (const o of ['wear', 'noScrap', 'works']) $('o-' + o).checked = st[o];
  $('joint').value = st.joint; $('year').textContent = st.year;
}

const lacks = t => { const line = t.build ? D.builds.find(b => b.key === t.key).year : D.goods.find(g => g.key === t.key).hours; return at(line, y) === null; };
function goals() {
  $('goals').innerHTML = st.targets.map((t, i) => {
    const n = t.build ? K.putUp(D.builds.findIndex(b => b.key === t.key)) : D.goods.findIndex(g => g.key === t.key), unit = !t.build ? D.goods[n].unit : D.builds[K.buildOf(n)].kind === 'waypiece' ? 'm' : '';
    return `<div class="goal">${pic(n, 34)}<input type="number" min="0" step="any" id="goal-${i}" data-i="${i}" value="${t.n}" aria-label="How much of ${esc(nameOf(n))}">${unit ? `<span class="soft">${unit}</span>` : ''}<b>${esc(t.build ? D.builds[K.buildOf(n)].name : nameOf(n))}</b>${lacks(t) ? '<span class="small" style="color:var(--hot)">not known yet</span>' : ''}<button data-off="${i}" aria-label="Take ${esc(nameOf(n))} away"${st.targets.length < 2 ? ' disabled' : ''}>×</button></div>`;
  }).join('');
}
$('goals').addEventListener('change', e => { const n = +e.target.value; if (n > 0) change(s => { s.targets[e.target.dataset.i].n = n; }); else goals(); });
$('goals').addEventListener('click', e => { const i = e.target.closest('[data-off]')?.dataset.off; if (i !== undefined) change(s => { s.targets.splice(+i, 1); }); });

// A year in which it is known, if it is not known now.
const firstYear = t => { const line = t.build ? D.builds.find(b => b.key === t.key).year : D.goods.find(g => g.key === t.key).hours; return D.years[line[0]]; };
function aim(t, alone) {
  change(s => {
    s.targets = alone ? [t] : s.targets.filter(x => x.key !== t.key || x.build !== t.build).concat(t);
    if (s.year < firstYear(t)) s.year = firstYear(t);
  });
  picked = t.build ? K.putUp(D.builds.findIndex(b => b.key === t.key)) : D.goods.findIndex(g => g.key === t.key);
  card(); paint();
}
let hits = [], hit = 0;
function seek() {
  const q = $('seekfor').value.trim().toLowerCase(), all = [];
  D.goods.forEach((g, n) => { if (g.hours[0] < D.years.length) all.push({ n, name: g.name, key: g.key, build: false, from: g.hours[0], what: g.family }); });
  D.builds.forEach((b, n) => { if (b.year[0] < D.years.length) all.push({ n: K.putUp(n), name: b.name, key: b.key, build: true, from: b.year[0], what: b.kind }); });
  const score = x => { const n = x.name.toLowerCase(); return n === q ? 0 : n.startsWith(q) ? 1 : n.includes(' ' + q) ? 2 : n.includes(q) || x.key.includes(q) ? 3 : 9; };
  hits = all.map(x => [score(x), x]).filter(x => x[0] < 9).sort((a, b) => a[0] - b[0] || a[1].name.localeCompare(b[1].name)).slice(0, 60).map(x => x[1]);
  hit = 0; showHits();
}
function showHits() {
  $('found').hidden = false; $('seekfor').setAttribute('aria-expanded', true);
  $('found').innerHTML = hits.map((h, i) => `<div role="option" id="hit-${i}" data-i="${i}" aria-selected="${i === hit}">${pic(h.n, 30)}<span>${esc(h.name)}</span><span class="small soft">${esc(h.build ? 'to build' : h.what)}${h.from ? `<br>from ${D.years[h.from]}` : ''}</span></div>`).join('') || '<p class="small soft" style="padding:8px">Nothing by that name</p>';
  $('seekfor').setAttribute('aria-activedescendant', hits.length ? `hit-${hit}` : '');
}
const shut = () => { $('found').hidden = true; $('seekfor').setAttribute('aria-expanded', false); };
const take = h => { if (!h) return; shut(); $('seekfor').value = ''; aim({ key: h.key, build: h.build, n: 1 }, false); };
$('seekfor').addEventListener('input', seek); $('seekfor').addEventListener('focus', seek);
$('seekfor').addEventListener('blur', () => setTimeout(shut, 150));
$('seekfor').addEventListener('keydown', e => {
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); hit = (hit + (e.key === 'ArrowDown' ? 1 : hits.length - 1)) % (hits.length || 1); showHits(); $('hit-' + hit)?.scrollIntoView({ block: 'nearest' }); }
  if (e.key === 'Enter') take(hits[hit]);
  if (e.key === 'Escape') shut();
});
$('found').addEventListener('pointerdown', e => { const i = e.target.closest('[data-i]')?.dataset.i; if (i !== undefined) { e.preventDefault(); take(hits[+i]); } });

// ---------------------------------------------------------------- the chart

const chart = $('chart'), pen = chart.getContext('2d'), small = $('small'), pencil = small.getContext('2d');
let eye = { k: 0.5, x: 0, y: 0 }, goes = null, spots = new Map(), was = new Map(), turn = 1, begun = 0, asking = false, dash = 0, lit = null;
let heaviest = 1;
const radius = x => x.goal > 0 ? 46 : 16 + 22 * Math.sqrt(Math.min(1, x.through / heaviest));
const cssOf = name => getComputedStyle(document.documentElement).getPropertyValue(name).trim();
const INK = '#f6efdf', DEEP = '#0a2024', PLATE = '#f1e8d3', HOT = '#ff7a59', SOFT = '#a9c0bd';

function shown() {
  const least = st.least * R.sum.hours, stays = new Set(R.nodes.filter(n => n.goal > 0 || (n.need > 0 && n.through >= least)).map(n => n.id));
  return { nodes: R.nodes.filter(n => stays.has(n.id)), edges: R.edges.filter(e => stays.has(e.from) && stays.has(e.to)) };
}
function place(smooth) {
  heaviest = Math.max(...R.nodes.map(n => n.goal > 0 ? 0 : n.through), 1e-12);
  const part = shown(), mode = st.mode;
  was = new Map(spots);
  if (mode === 'chain') {
    lay = { mode, ...layChain(part, id => 2 * radius(R.of.get(id)) + 36), part };
    spots = lay.places;
  } else {
    web ||= layWeb(K);
    lay = { mode, part, ...web, places: new Map(web.places) };
    // Plants, builds and the wheel have no kind among the goods: they stand below, in the order of their work.
    part.nodes.filter(n => n.id >= K.G).sort((a, b) => b.through - a.through).forEach((n, i) => lay.places.set(n.id, { x: i * web.W, y: web.high + 70 }));
    spots = lay.places;
    if (since?.y !== y) since = { y, lines: D.goods.flatMap((_, g) => { const w = waysTo(K, g, y)[0]; return w ? D.steps[w.step].takes.map(([t]) => [t, g]) : []; }) };
  }
  const xs = [...spots.values()].map(p => p.x), ys = [...spots.values()].map(p => p.y);
  lay.box = [Math.min(...xs) - 90, Math.min(...ys) - 70, Math.max(...xs) + 110, Math.max(...ys) + 70];
  if (mode === 'web') { lay.box[1] -= 20; lay.box[0] -= 560; lay.box[2] = web.wide + web.W; }
  const most = Math.max(...R.edges.map(e => e.tonnes), 1e-12);
  lay.thick = e => 0.8 + 26 * Math.sqrt(Math.min(1, st.width === 'hours' ? e.hours / heaviest : e.tonnes / most));
  begun = performance.now(); turn = smooth && !still && was.size ? 0 : 1;
  captions(); fit(); light(); paint();
}
function captions() {
  const hid = R.nodes.filter(n => n.need > 0).length - lay.part.nodes.filter(n => n.need > 0).length;
  $('caption').textContent = `${lay.part.nodes.length} things, ${lay.part.edges.length} flows${hid ? `, ${hid} trifles left out` : ''}. ` + (st.mode === 'web' ? 'Across: the year from which each can be made. ' : 'Ground at the left. ') + 'Drag, scroll to zoom, click for the card, double-click to make it the goal.';
}
function fit() {
  const w = chart.clientWidth, h = chart.clientHeight, [a, b, c, d] = lay.box, top = $('tools').offsetHeight + 18, low = $('caption').offsetHeight + 12, k = Math.min(1.25, (w - 24) / (c - a), (h - top - low) / (d - b));
  look({ k, x: w / 2 - (a + c) / 2 * k, y: (top + h - low) / 2 - (b + d) / 2 * k });
}
function look(to) { if (still || !eye.set) { eye = { ...to, set: true }; goes = null; } else goes = { from: { ...eye }, to, begun: performance.now() }; paint(); }
function zoom(by, x = chart.clientWidth / 2, yy = chart.clientHeight / 2) {
  goes = null;
  const k = Math.max(0.04, Math.min(4, eye.k * by));
  eye.x = x - (x - eye.x) * k / eye.k; eye.y = yy - (yy - eye.y) * k / eye.k; eye.k = k; paint();
}
const paint = () => { if (!asking) { asking = true; requestAnimationFrame(frame); } };
const ease = t => 1 - (1 - t) ** 3;
const spot = id => { const p = spots.get(id); if (!p || turn >= 1) return p; const a = was.get(id), t = ease(turn); return a ? { x: a.x + (p.x - a.x) * t, y: a.y + (p.y - a.y) * t } : p; };

// All that goes into a thing and all that it goes into, as far as it is a hundredth of it.
function light() {
  const on = hover ?? (st.mode === 'chain' && picked !== null && !R.of.get(picked)?.goal ? picked : null);
  lit = null;
  if (on === null) return;
  lit = new Map([[on, 1]]);
  if (st.mode === 'web' && !R.of.has(on)) { since.lines.forEach(([a, b]) => { if (a === on) lit.set(b, 1); if (b === on) lit.set(a, 1); }); return; }
  for (const [here, there] of [['to', 'from'], ['from', 'to']]) {
    const all = new Map(), of = new Map([[on, 1]]), queue = [on];
    lay.part.edges.forEach(e => { if (!all.has(e[here])) all.set(e[here], []); all.get(e[here]).push(e); });
    for (let i = 0; i < queue.length && i < 4000; i++) for (const e of all.get(queue[i]) || []) {
      const whole = here === 'to' ? Math.max(R.of.get(e.to).through, 1e-12) : Math.max(R.of.get(e.from).through, 1e-12);
      const much = of.get(queue[i]) * e.hours / whole;
      if (much > 0.01 && much > (of.get(e[there]) || 0)) { of.set(e[there], much); queue.push(e[there]); }
    }
    of.forEach((v, k) => lit.set(k, Math.max(v, lit.get(k) || 0)));
  }
}
const bright = e => !lit || (lit.has(e.from) && lit.has(e.to));

function frame(now) {
  asking = false;
  const w = chart.clientWidth, h = chart.clientHeight, dpr = Math.min(2, devicePixelRatio || 1);
  if (!lay || !w) return;
  if (chart.width !== Math.round(w * dpr) || chart.height !== Math.round(h * dpr)) { chart.width = Math.round(w * dpr); chart.height = Math.round(h * dpr); }
  if (turn < 1) turn = Math.min(1, (now - begun) / 650);
  if (goes) {
    const t = ease(Math.min(1, (now - goes.begun) / 600)), { from, to } = goes;
    // The zoom goes by the same factor each moment, and the middle in a straight line.
    const k = from.k * (to.k / from.k) ** t, mid = v => [(w / 2 - v.x) / v.k, (h / 2 - v.y) / v.k], [a, b] = [mid(from), mid(to)];
    eye = { k, x: w / 2 - (a[0] + (b[0] - a[0]) * t) * k, y: h / 2 - (a[1] + (b[1] - a[1]) * t) * k, set: true };
    if (t >= 1) goes = null;
  }
  pen.setTransform(dpr, 0, 0, dpr, 0, 0);
  pen.fillStyle = DEEP; pen.fillRect(0, 0, w, h);
  pen.setTransform(dpr * eye.k, 0, 0, dpr * eye.k, dpr * eye.x, dpr * eye.y);
  if (st.mode === 'web') ground(w, h);
  lines();
  dots(w, h, dpr);
  overview(w, h);
  if (turn < 1 || goes || (hover !== null && !still)) { dash -= 0.6; paint(); }
}

function ground(w, h) {
  const { lanes, columns, oldWide, wide, high, W } = lay, k = eye.k;
  lanes.forEach(l => { pen.fillStyle = l.ink + '17'; pen.fillRect(-90, l.y, wide + W + 60, l.high); });
  const c = columns.find(c => c.y > y), edge = c ? c.x - W / 2 : wide;
  pen.fillStyle = '#0a2024a8'; if (c) pen.fillRect(edge, -10, wide + W * 2 - edge, high + 20);
  pen.fillStyle = HOT; pen.fillRect(edge - 1.5 / k, -46, 3 / k, high + 60);
  // The faint web behind: every good by its cheapest way.
  pen.lineWidth = Math.max(0.6, 0.9 / k); pen.strokeStyle = '#a9c0bd';
  const quiet = [], loud = [];
  since.lines.forEach(l => ((lit && !R.of.has(hover) && (l[0] === hover || l[1] === hover)) ? loud : quiet).push(l));
  for (const [some, alpha] of [[quiet, lit ? 0.05 : 0.13], [loud, 0.9]]) {
    pen.globalAlpha = alpha; pen.beginPath();
    some.forEach(([a, b]) => { const p = lay.places.get(a), q = lay.places.get(b); if (p && q) { pen.moveTo(p.x, p.y); bend(p, q); } });
    pen.stroke();
  }
  pen.globalAlpha = 1;
  pen.textAlign = 'center'; pen.textBaseline = 'alphabetic';
  const size = Math.max(15, 13 / k); pen.font = `600 ${size}px Archivo, sans-serif`;
  pen.fillStyle = SOFT; pen.fillText('Known in 1750', oldWide / 2 - 64, -18);
  let last = -1e9;
  columns.forEach(c => { if (c.x - last < size * 2.8) return; last = c.x; pen.fillStyle = c.y <= y ? INK : SOFT; pen.fillText(c.year, c.x, -18); });
  pen.textAlign = 'left';
  pen.textAlign = 'right'; pen.textBaseline = 'middle';
  lanes.forEach(l => { const [a, b, c] = l.name.split(/ (?=and )/); pen.fillStyle = INK; pen.fillText(a, -190, l.y + l.high / 2 - (b ? size * 0.6 : 0)); if (b) pen.fillText(b, -190, l.y + l.high / 2 + size * 0.6); });
  pen.globalAlpha = 1;
}
function bend(p, q) { const d = q.x - p.x, c = Math.abs(d) < 60 ? 70 : Math.sign(d) * Math.max(60, Math.abs(d) * 0.45); pen.bezierCurveTo(p.x + c, p.y, q.x - (Math.abs(d) < 60 ? -70 : c), q.y, q.x, q.y); }

function lines() {
  const fade = ease(turn);
  pen.lineCap = 'butt';
  const stroke = (e, thick, on, go) => {
    pen.strokeStyle = inkOf(R.of.get(e.from)); pen.lineWidth = Math.max(thick, 0.7 / eye.k);
    pen.globalAlpha = fade * (on ? (lit ? 0.85 : 0.5) : 0.07);
    pen.beginPath(); go(); pen.stroke();
    if (on && hover !== null && !still) { pen.strokeStyle = INK; pen.globalAlpha = 0.55; pen.lineWidth = Math.max(1, Math.min(3, thick * 0.3)); pen.setLineDash([5, 17]); pen.lineDashOffset = dash; pen.stroke(); pen.setLineDash([]); }
  };
  if (st.mode === 'chain') {
    const draw = (l, on) => {
      const some = l.edges.filter(e => bright(e) === on);
      if (!some.length) return;
      const all = some.reduce((s, e) => ({ hours: s.hours + e.hours, tonnes: s.tonnes + e.tonnes }), { hours: 0, tonnes: 0 });
      const ax = l.a.x, bx = l.b.x, mid = (ax + bx) / 2;
      stroke(some[0], lay.thick(all), on, () => { pen.moveTo(ax, l.a.y); pen.bezierCurveTo(mid, l.a.y, mid, l.b.y, bx + 0.5, l.b.y); });
    };
    if (lit) lay.links.forEach(l => draw(l, false));
    lay.links.forEach(l => draw(l, true));
    // What goes back to an earlier step leaves to the right as well, and comes round.
    lay.back.forEach(e => { const p = spots.get(e.from), q = spots.get(e.to); if (!p || !q) return; const out = 70 + 0.12 * Math.abs(p.y - q.y); stroke(e, lay.thick(e), bright(e), () => { pen.moveTo(p.x, p.y); pen.bezierCurveTo(p.x + out, p.y, q.x - out, q.y, q.x, q.y); }); });
  } else {
    const go = on => lay.part.edges.forEach(e => { if (bright(e) !== on) return; const p = spot(e.from), q = spot(e.to); stroke(e, lay.thick(e), on, () => { pen.moveTo(p.x, p.y); bend(p, q); }); });
    if (lit) go(false);
    go(true);
  }
  pen.globalAlpha = 1;
}

function dots(w, h, dpr) {
  const { across, dots } = D.icons, k = eye.k, inside = p => p.x * k + eye.x > -80 && p.x * k + eye.x < w + 80 && p.y * k + eye.y > -80 && p.y * k + eye.y < h + 80;
  const face = (id, p, r, ink, alpha, ring) => {
    pen.globalAlpha = alpha;
    pen.beginPath(); pen.arc(p.x, p.y, r, 0, 7); pen.fillStyle = PLATE; pen.fill();
    pen.lineWidth = Math.max(ring, 1.2 / k); pen.strokeStyle = ink; pen.stroke();
    if (sheet && r * k > 3.5) { const i = iconAt(id), s = r * 1.62; pen.drawImage(sheet, i % across * dots, Math.floor(i / across) * dots, dots, dots, p.x - s / 2, p.y - s / 2, s, s); }
  };
  const words = [];
  if (st.mode === 'web') D.goods.forEach((g, n) => {
    const p = spot(n);
    if (!p || !inside(p) || lay.part.nodes.some(x => x.id === n)) return;
    const known = at(g.hours, y) !== null, on = !lit || lit.has(n);
    face(n, p, Math.max(17, 3.6 / k), GROUPS[kindOf(n)][2], (known ? (lit && on ? 1 : 0.8) : 0.28) * (on ? 1 : 0.3), 2);
    if (known || k > 0.8) words.push({ id: n, p, r: 17, first: lit?.has(n) ? 0.5 : 0, faint: true, on });
  });
  lay.part.nodes.forEach(x => {
    const p = spot(x.id);
    if (!p || !inside(p)) return;
    const r = Math.max(radius(x), 5 / k), on = !lit || lit.has(x.id);
    face(x.id, p, r, inkOf(x), on ? 1 : 0.2, 3);
    if (x.goal > 0 || x.id === picked) { pen.beginPath(); pen.arc(p.x, p.y, r + 5, 0, 7); pen.lineWidth = 2.5; pen.strokeStyle = x.id === picked ? HOT : INK; pen.stroke(); }
    words.push({ id: x.id, p, r, first: (x.id === picked || x.id === hover ? 9 : 0) + (x.goal > 0 ? 5 : 0) + (lit && on ? 2 : 0) + x.through / (R.sum.hours || 1), heavy: x.through > 0.12 * heaviest, amount: amountOf(x.id, x.need), on });
  });
  pen.globalAlpha = 1;
  // Names in the size of the screen, the weightiest first, and none on another.
  pen.setTransform(dpr, 0, 0, dpr, 0, 0);
  pen.textAlign = 'center'; pen.textBaseline = 'top'; pen.lineJoin = 'round';
  const size = Math.max(11.5, Math.min(17, 13 * k)), taken = [], round = o => { const x = o.p.x * k + eye.x, yy = o.p.y * k + eye.y, r = o.r * k * 0.8; return [x - r, yy - r, x + r, yy + r]; };
  if (st.mode === 'chain') words.filter(o => o.on).forEach(o => taken.push(Object.assign(round(o), { id: o.id })));
  words.sort((a, b) => b.first - a.first).forEach(o => {
    if (!o.on && lit) return;
    const name = nameOf(o.id), x = o.p.x * k + eye.x, top = (o.p.y + o.r) * k + eye.y + 6, two = o.amount && k > 0.42;
    pen.font = `600 ${size}px Archivo, sans-serif`;
    const wide = Math.max(pen.measureText(name).width, two ? o.amount.length * size * 0.5 : 0) + 6, box = [x - wide / 2, top, x + wide / 2, top + size * (two ? 2.25 : 1.15)];
    if (o.first < 5 && taken.some(b => b.id !== o.id && !(o.heavy && b.id !== undefined) && box[0] < b[2] && box[2] > b[0] && box[1] < b[3] && box[3] > b[1])) return;
    taken.push(box);
    pen.globalAlpha = o.faint ? 0.75 : 1;
    pen.lineWidth = 4; pen.strokeStyle = DEEP + 'd8'; pen.strokeText(name, x, top); pen.fillStyle = INK; pen.fillText(name, x, top);
    if (two) { pen.font = `400 ${size * 0.92}px Archivo, sans-serif`; pen.strokeText(o.amount, x, top + size * 1.12); pen.fillStyle = SOFT; pen.fillText(o.amount, x, top + size * 1.12); }
  });
  pen.globalAlpha = 1;
}

let mini = null;
function overview(w, h) {
  const mw = small.clientWidth, mh = small.clientHeight; if (!mw) return;
  const dpr = Math.min(2, devicePixelRatio || 1); if (small.width !== mw * dpr) { small.width = mw * dpr; small.height = mh * dpr; }
  const [a, b, c, d] = lay.box, s = Math.min((mw - 12) / (c - a), (mh - 12) / (d - b)); mini = { s, x: mw / 2 - (a + c) / 2 * s, y: mh / 2 - (b + d) / 2 * s };
  pencil.setTransform(dpr, 0, 0, dpr, 0, 0); pencil.clearRect(0, 0, mw, mh);
  const seen = new Set(lay.part.nodes.map(n => n.id));
  spots.forEach((p, id) => { const on = seen.has(id); pencil.globalAlpha = on ? 1 : 0.3; pencil.fillStyle = on ? inkOf(R.of.get(id)) : SOFT; const r = on ? 1.6 + 3 * Math.sqrt(R.of.get(id).through / (R.sum.hours || 1)) : 1; pencil.beginPath(); pencil.arc(p.x * s + mini.x, p.y * s + mini.y, r, 0, 7); pencil.fill(); });
  pencil.globalAlpha = 1; pencil.strokeStyle = HOT; pencil.lineWidth = 1.5;
  const l = Math.max(1, -eye.x / eye.k * s + mini.x), t = Math.max(1, -eye.y / eye.k * s + mini.y), r = Math.min(mw - 1, (w - eye.x) / eye.k * s + mini.x), u = Math.min(mh - 1, (h - eye.y) / eye.k * s + mini.y);
  if (r > l && u > t) pencil.strokeRect(l, t, r - l, u - t);
}
const jump = e => { const b = small.getBoundingClientRect(), wx = (e.clientX - b.left - mini.x) / mini.s, wy = (e.clientY - b.top - mini.y) / mini.s; goes = null; eye.x = chart.clientWidth / 2 - wx * eye.k; eye.y = chart.clientHeight / 2 - wy * eye.k; paint(); };
small.addEventListener('pointerdown', e => { small.setPointerCapture(e.pointerId); jump(e); });
small.addEventListener('pointermove', e => { if (e.buttons) jump(e); });

function under(e) {
  const b = chart.getBoundingClientRect(), x = (e.clientX - b.left - eye.x) / eye.k, yy = (e.clientY - b.top - eye.y) / eye.k;
  let best = null, least = Infinity;
  spots.forEach((p, id) => { const n = R.of.get(id), r = Math.max(n && n.need > 0 ? radius(n) : 17, 12 / eye.k) + 5, d = Math.hypot(p.x - x, p.y - yy); if (d < r && d < least && (st.mode === 'web' || n)) { least = d; best = id; } });
  return best;
}
const fingers = new Map(); let moved = 0, spread = 0;
const point = e => { const b = chart.getBoundingClientRect(); return [e.clientX - b.left, e.clientY - b.top]; };
chart.addEventListener('pointerdown', e => { chart.setPointerCapture(e.pointerId); fingers.set(e.pointerId, point(e)); moved = 0; spread = 0; goes = null; chart.classList.add('held'); });
chart.addEventListener('pointermove', e => {
  if (!lay) return;
  if (!fingers.has(e.pointerId)) {
    const on = under(e);
    if (on !== hover) { hover = on; chart.classList.toggle('over', on !== null); light(); paint(); }
    return tip(e, on);
  }
  const p = point(e), q = fingers.get(e.pointerId);
  moved += Math.hypot(p[0] - q[0], p[1] - q[1]);
  if (fingers.size === 1) { eye.x += p[0] - q[0]; eye.y += p[1] - q[1]; paint(); }
  fingers.set(e.pointerId, p);
  if (fingers.size === 2) {
    const [a, b] = [...fingers.values()], d = Math.hypot(a[0] - b[0], a[1] - b[1]);
    if (spread) zoom(d / spread, (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
    spread = d;
  }
});
const lift = e => { fingers.delete(e.pointerId); spread = 0; chart.classList.remove('held'); };
chart.addEventListener('pointerup', e => { const click = fingers.size === 1 && moved < 6; lift(e); if (click && lay) { const on = under(e); if (on !== null) { choose(on); } } });
chart.addEventListener('pointercancel', lift);
chart.addEventListener('pointerleave', () => { $('tip').hidden = true; if (hover !== null) { hover = null; light(); paint(); } });
chart.addEventListener('dblclick', e => { const on = under(e); if (on !== null && on < K.G && at(D.goods[on].hours, y) !== null) aim({ key: D.goods[on].key, build: false, n: 1 }, true); });
chart.addEventListener('wheel', e => { e.preventDefault(); const p = point(e); zoom(Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.0016)), p[0], p[1]); }, { passive: false });
chart.addEventListener('keydown', e => {
  const by = { ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] }[e.key];
  if (by) { e.preventDefault(); goes = null; eye.x += by[0]; eye.y += by[1]; paint(); }
  if (e.key === '+' || e.key === '=') zoom(1.25); if (e.key === '-') zoom(0.8); if (e.key === '0') fit();
});
function tip(e, on) {
  const t = $('tip');
  if (on === null) { t.hidden = true; return; }
  const x = R.of.get(on), g = D.goods[on];
  t.innerHTML = x && x.need > 0 ? `<b>${esc(nameOf(on))}</b><br>${esc(amountOf(on, x.need))}, ${hoursOf(x.through)} of work in it${x.one.way ? `<br>${esc(wayName(D.steps[x.one.way.step]))}` : ''}` : `<b>${esc(g.name)}</b><br>${at(g.hours, y) === null ? (g.hours[0] < D.years.length ? `Can be made from ${D.years[g.hours[0]]}` : 'Cannot be made') : 'Not in this chain'}`;
  t.hidden = false;
  const [px, py] = point(e), w = chart.clientWidth;
  t.style.left = Math.max(4, Math.min(w - t.offsetWidth - 6, px + 16)) + 'px'; t.style.top = Math.max(4, Math.min(chart.clientHeight - t.offsetHeight - 6, py + 16)) + 'px';
}
function choose(n) { picked = n; card(); light(); paint(); }
function goTo(n) { choose(n); const p = spots.get(n); if (p) { const k = Math.max(eye.k, 0.85); look({ k, x: chart.clientWidth / 2 - p.x * k, y: chart.clientHeight / 2 - p.y * k }); } }

// ---------------------------------------------------------------- the card of one thing

function rowOf(n, right) { return `<button class="part" data-go="${n}">${pic(n, 28)}<span>${esc(nameOf(n))}</span><span class="num soft">${esc(right)}</span></button>`; }
let more = false;
function card() {
  const n = picked, x = n === null ? null : R.of.get(n);
  if (n === null) { $('card').innerHTML = ''; return; }
  const g = n < K.G ? D.goods[n] : null, b = K.buildOf(n), out = [];
  const say = g ? g.tip : n === K.WHEEL ? 'All that turns, lifts and crushes in this chain, by the kilowatt hour.' : 'Its walls, roof and machines, each part by the way that is cheapest to own.';
  out.push(`<div class="top">${pic(n, 58)}<div><h2 style="font-size:23px">${esc(nameOf(n))}</h2><span class="small soft">${esc(g ? GROUPS[kindOf(n)][0] : n === K.WHEEL ? 'Power' : D.builds[b].kind === 'waypiece' ? 'A way, by the metre' : 'Something to build')}</span></div></div>`);
  if (say) out.push(`<p class="small">${esc(say)}</p>`);
  if (x && x.need > 0) {
    const facts = [['This chain needs', amountOf(n, x.need)]];
    if (x.credit > 1e-9 * x.need) facts.push(['Of that fell off beside', amountOf(n, x.credit)]);
    facts.push(['Work in all of it', hoursOf(x.through)], ['Share of the chain', percent(x.through / R.sum.hours)], ['Work in this step', hoursOf(x.own)]);
    if (g || n === K.WHEEL) facts.push([n === K.WHEEL ? 'Work in one kWh' : `Work in one ${g.unit || 'piece'}`, hoursOf(x.fresh)]);
    if (x.one.plant) facts.push([D.builds[x.one.plant[0]].name, `${fmt(x.one.plant[1] * x.made)} of one`]);
    if (x.one.bought) facts.push(['By the game’s sums', `${hoursOf(at(g.hours, y) * x.need)}, not counted`]);
    out.push(`<dl class="facts small">${facts.map(([a, c]) => `<dt>${esc(a)}</dt><dd class="num">${esc(c)}</dd>`).join('')}</dl>`);
  } else out.push(`<p class="small soft" style="margin-top:8px">${at(g.hours, y) === null ? (g.hours[0] < D.years.length ? `Nobody can make it before ${D.years[g.hours[0]]}.` : 'Nothing in the facts makes it.') : 'Not part of this chain.'}</p>`);
  const does = [];
  if (g && !(st.targets.length === 1 && st.targets[0].key === g.key) && g.hours[0] < D.years.length) does.push('<button data-do="goal">Make this the goal</button>');
  if (g && x && !x.goal) does.push(st.stops.includes(g.key) ? '<button data-do="stop">Make it here again</button>' : '<button data-do="stop">Buy it in, stop here</button>');
  if (does.length) out.push(`<div class="does">${does.join('')}</div>`);

  if (n === K.WHEEL) {
    const all = D.turners[y], most = all.at(-1).whole, now = chosenWheel(K, y, st);
    out.push('<h3>What turns it</h3>' + all.map(t => `<button class="way small" data-wheel="${t.good === null ? 'hands' : D.goods[t.good].key}" aria-pressed="${t === now}"><span><span>${esc(t.good === null ? 'Bare hands' : D.goods[t.good].name)}</span><span class="num">${hoursOf(t.whole)}</span></span><span class="track"><i style="width:${100 * Math.sqrt(t.whole / most)}%"></i></span></button>`).join(''));
  }
  if (x && x.one.way) {
    const s = D.steps[x.one.way.step], idea = yearsSince(s);
    out.push(`<h3>How it is made</h3><p class="small">${esc(wayName(s))}${idea ? `. Waits for: ${esc(idea.name)}, ${idea.year}` : ''}${s.heat_c > 0 && s.heat_mj > 0 ? `. At ${fmt(s.heat_c)} °C` : ''}</p>`);
    if (x.one.doubt) out.push('<p class="small" style="margin-top:6px;color:var(--hot)">Known to be wrong in the facts: sorting takes one tonne in for each tonne out, however little the ore holds (open/goods.md).</p>');
    out.push(`<p class="small soft" style="margin-top:6px">${esc(s.mark ? SURE[s.mark][0] : 'From the tables of fields and herds')}${s.source !== null && D.sources[s.source] ? `: ${esc(D.sources[s.source])}` : ''}</p>`);
  }
  if (x && x.one.in.size && x.made > 0) out.push('<h3>What goes in</h3>' + [...x.one.in].map(([m, q]) => [m, q * x.made]).sort((a, c) => R.of.get(c[0]).each * c[1] - R.of.get(a[0]).each * a[1]).map(([m, q]) => rowOf(m, amountOf(m, q))).join(''));
  if (x && x.one.beside.length && x.made > 0) out.push('<h3>What falls off beside</h3>' + x.one.beside.map(([m, q]) => rowOf(m, amountOf(m, q * x.made))).join(''));
  const into = R.edges.filter(e => e.from === n).sort((a, c) => c.amount - a.amount);
  if (into.length) out.push('<h3>Where it goes</h3>' + into.slice(0, 12).map(e => rowOf(e.to, amountOf(n, e.amount))).join('') + (into.length > 12 ? `<p class="small soft">and to ${into.length - 12} more</p>` : ''));
  if (g) {
    const ways = waysTo(K, n, y), many = more ? ways.length : 7;
    if (ways.length) {
      const now = chosenWay(K, n, y, st), some = ways.slice(0, many), most = Math.max(...some.map(w => w.whole));
      if (!some.includes(now)) some.push(now);
      out.push(`<h3>${ways.length === 1 ? 'The only way' : `${ways.length} ways`} in ${st.year}</h3><p class="small soft" style="margin-bottom:8px">By the game’s own hours for one ${esc(g.unit || 'piece')}, wages by skill, rent and waiting counted.</p>`);
      out.push(some.map(w => `<button class="way small" data-way="${esc(D.steps[w.step].key)}" aria-pressed="${w === now}"><span><span>${esc(wayName(D.steps[w.step]))}${w.beside ? ` (beside ${esc(D.goods[D.steps[w.step].gives[0][0]].name.toLowerCase())})` : ''}</span><span class="num">${hoursOf(w.whole)}</span></span><span class="track"><i style="width:${100 * w.whole / most}%"></i></span></button>`).join(''));
      if (ways.length > many) out.push(`<button data-do="more">All ${ways.length} ways</button>`);
    }
    if (g.wikipedia) out.push(`<p class="small" style="margin-top:14px"><a href="https://en.wikipedia.org/wiki/${encodeURIComponent(g.wikipedia.replaceAll(' ', '_'))}">${esc(g.wikipedia)} on Wikipedia</a></p>`);
  }
  if (card.of !== n) { card.of = n; more = false; $('card').scrollTop = 0; }
  $('card').innerHTML = out.join('');
}
$('card').addEventListener('click', e => {
  const t = e.target.closest('button'); if (!t) return;
  const g = picked < K.G ? D.goods[picked] : null, d = t.dataset;
  if (d.go) goTo(+d.go);
  if (d.wheel) change(s => { s.wheel = D.turners[y][0].good !== null && D.goods[D.turners[y][0].good].key === d.wheel ? null : d.wheel; });
  if (d.way) change(s => { const first = chosenWay(K, picked, y, { ...s, picks: {} }); if (D.steps[first.step].key === d.way) delete s.picks[g.key]; else s.picks[g.key] = d.way; });
  if (d.do === 'goal') aim({ key: g.key, build: false, n: 1 }, true);
  if (d.do === 'stop') change(s => { s.stops = s.stops.includes(g.key) ? s.stops.filter(k => k !== g.key) : s.stops.concat(g.key); });
  if (d.do === 'more') { more = true; card(); }
});

// ---------------------------------------------------------------- the bill, the works, the table

const bars = (rows, many = 10) => {
  const all = rows.filter(r => r.much > 0).sort((a, b) => b.much - a.much), some = all.slice(0, many), rest = all.slice(many), most = some[0]?.much || 1;
  return (some.map(r => `<div class="bar"><span>${r.pic || ''}${esc(r.name)}</span><span class="num soft">${esc(r.right)}</span><i style="width:${100 * r.much / most}%;background:${r.ink || '#a9c0bd'}"></i></div>`).join('') || '<p class="soft small">Nothing</p>') + (rest.length ? `<p class="soft small">and ${rest.length} more</p>` : '');
};
const goalWords = () => st.targets.map(t => { const g = t.build ? D.builds.find(b => b.key === t.key) : D.goods.find(g => g.key === t.key); const way = t.build && g.kind === 'waypiece'; return `${t.build ? fmt(t.n) + (way ? ' m of' : '') : measured(t.n, g.unit)}${!t.build && g.unit ? ' of' : ''} ${g.name.toLowerCase()}`; }).join(' and ');
function bill() {
  const s = R.sum, people = s.hours / D.year_hours;
  $('billhead').textContent = `The bill for ${goalWords()}, ${st.year}`;
  const sums = [[fmt(s.hours), 'hours of work'], [people >= 1 ? fmt(people) : fmt(people * 52), people >= 1 ? 'people for a year' : 'weeks for one person'], [measured(s.dug, 't'), 'dug and broken'], [fmt(s.ploughed + s.rough), 'hectares for a year'], [measured(s.kwh / 1000, 'MWh'), 'of turning and lifting'], [String(R.nodes.filter(n => n.need > 0).length), 'different things']];
  $('sums').innerHTML = sums.map(([a, b]) => `<div><b class="num">${esc(a)}</b><span class="soft">${esc(b)}</span></div>`).join('');
  $('trades').innerHTML = bars([...R.trades].map(([t, h]) => ({ name: tradeOf(t), much: h, right: `${hoursOf(h)}, ${percent(h / s.hours)}`, pic: t < 0 ? '' : pic(String(t), 26) })));
  $('dug').innerHTML = bars(R.dug.map(([g, q]) => ({ name: D.goods[g].name, much: q * D.goods[g].tonnes, right: measured(q * D.goods[g].tonnes, 't'), pic: pic(g, 26), ink: GROUPS[kindOf(g)][2] })));
  $('over').innerHTML = st.joint === 'share' ? '<p class="soft small">Where one run gives several goods, each answers for its own part, so nothing is left. Count whole runs to see what falls off.</p>' : bars([...R.over].map(([g, q]) => ({ name: D.goods[g].name, much: q * D.goods[g].tonnes, right: amountOf(g, q), pic: pic(g, 26), ink: GROUPS[kindOf(g)][2] })));
  const marks = Object.keys(SURE).filter(m => R.marks.has(m)).map(m => [SURE[m][0], SURE[m][1], R.marks.get(m)]);
  if (R.marks.has(null)) marks.push(['Fields, herds, engines and scrap', WORKS_INK, R.marks.get(null)]);
  $('sure').innerHTML = `<p class="soft small">Hours of work, by the mark on the recipe behind them</p><div class="stack-bar">${marks.map(([, c, h]) => `<i style="flex:${h / s.hours} 0 0;background:${c}"></i>`).join('')}</div>` + marks.map(([n, c, h]) => `<div class="key"><i style="background:${c}"></i>${n}<span class="num soft">${percent(h / s.hours)}</span></div>`).join('');
}

// What stands in a plant of size 1, by good.
function standsIn(b) {
  const all = new Map(); let hours = 0;
  const build = D.builds[b]; build.hours.forEach(([, h]) => { hours += h; });
  build.parts.forEach(p => { const w = p.ways[at(p.chosen, y)]; if (w) { w.goods.forEach(([g, q]) => all.set(g, (all.get(g) || 0) + q)); w.hours.forEach(([, h]) => { hours += h; }); } });
  return { all, hours };
}
function works() {
  const all = new Map(); let hours = 0;
  const plants = [...R.plants].map(([b, share]) => { const s = standsIn(b); s.all.forEach((q, g) => all.set(g, (all.get(g) || 0) + q * share)); hours += s.hours * share; return { b, share, tonnes: [...s.all].reduce((x, [g, q]) => x + q * share * D.goods[g].tonnes, 0) }; });
  const tonnes = plants.reduce((s, p) => s + p.tonnes, 0);
  $('workshead').textContent = plants.length ? `${plants.length} kinds of plant stand behind it, with ${measured(tonnes, 't')} of building in them` : 'No plant is needed for it';
  $('plants').innerHTML = bars(plants.map(p => ({ name: D.builds[p.b].name, much: p.tonnes, right: `${fmt(p.share)} of one, ${measured(p.tonnes, 't')}`, pic: pic(K.plantYear(p.b), 30) })), 14);
  $('stands').innerHTML = bars([...all].map(([g, q]) => ({ name: D.goods[g].name, much: q * D.goods[g].tonnes, right: amountOf(g, q), pic: pic(g, 30), ink: GROUPS[kindOf(g)][2] })), 14) + (hours > 0 ? `<p class="small soft" style="margin-top:8px">And ${hoursOf(hours)} of builders’ work to put it up.</p>` : '');
}

let by = 'through', upward = false;
const COLUMNS = [
  ['name', 'What', x => nameOf(x.id), x => pic(x.id, 26) + esc(nameOf(x.id)), 'name'],
  ['need', 'How much', x => x.need * (x.id < K.G ? D.goods[x.id].tonnes : 1), x => esc(amountOf(x.id, x.need)), 'r'],
  ['way', 'How', x => madeBy(x), x => esc(madeBy(x))],
  ['plant', 'Where', x => x.one.plant ? D.builds[x.one.plant[0]].name : '', x => x.one.plant ? `${esc(D.builds[x.one.plant[0]].name)} <span class="soft num">× ${fmt(x.one.plant[1] * x.made)}</span>` : ''],
  ['own', 'Work here', x => x.own, x => hoursOf(x.own), 'r'],
  ['through', 'Work in it', x => x.through, x => `${hoursOf(x.through)}<span class="track"><i style="width:${100 * x.through / R.sum.hours}%"></i></span>`, 'r'],
  ['since', 'Known since', x => sinceOf(x), x => sinceOf(x) || '', 'r'],
];
const madeBy = x => x.one.way ? wayName(D.steps[x.one.way.step]) : x.one.wheel ? (x.one.wheel.good === null ? 'Bare hands' : D.goods[x.one.wheel.good].name) : x.one.bought ? 'Bought in' : x.one.heap ? 'Picked up' : 'Built';
const sinceOf = x => x.one.way ? yearsSince(D.steps[x.one.way.step])?.year ?? 0 : 0;
function rows() {
  const f = COLUMNS.find(c => c[0] === by)[2], q = $('sift').value.trim().toLowerCase();
  return R.nodes.filter(x => x.need > 0 && (!q || (nameOf(x.id) + ' ' + madeBy(x)).toLowerCase().includes(q))).sort((a, b) => { const [p, r] = [f(a), f(b)]; return (typeof p === 'string' ? p.localeCompare(r) : p - r) * (upward ? 1 : -1); });
}
function table() {
  $('all').tHead.innerHTML = '<tr>' + COLUMNS.map(c => `<th class="${c[4] || ''}" aria-sort="${c[0] === by ? (upward ? 'ascending' : 'descending') : 'none'}"><button data-by="${c[0]}">${c[1]}${c[0] === by ? (upward ? ' ↑' : ' ↓') : ''}</button></th>`).join('') + '</tr>';
  const all = rows();
  $('all').tBodies[0].innerHTML = all.map(x => `<tr data-n="${x.id}">${COLUMNS.map(c => `<td class="${c[4] || ''}">${c[3](x)}</td>`).join('')}</tr>`).join('');
  const doubt = R.nodes.filter(x => x.one.doubt && x.need > 0).length;
  $('tableword').textContent = `${all.length} of them. Click a row to see it in the chart.${doubt ? ` ${doubt} sort one ore out of another, by a rule that is known to be wrong; their cards say so.` : ''}`;
}
$('all').addEventListener('click', e => {
  const c = e.target.closest('[data-by]')?.dataset.by, n = e.target.closest('tr')?.dataset.n;
  if (c) { upward = by === c ? !upward : ['name', 'way', 'plant'].includes(c); by = c; table(); } else if (n) { goTo(+n); $('stage').scrollIntoView({ behavior: still ? 'auto' : 'smooth', block: 'start' }); }
});
$('sift').addEventListener('input', table);
$('copy').addEventListener('click', async () => {
  const text = [['What', 'Amount', 'Unit', 'How', 'Plant', 'Plants', 'Hours here', 'Hours in it', 'Known since'].join('\t')].concat(rows().map(x => [nameOf(x.id), x.need, x.id === K.WHEEL ? 'kWh' : x.id < K.G ? D.goods[x.id].unit || 'pieces' : 'of one', madeBy(x), x.one.plant ? D.builds[x.one.plant[0]].name : '', x.one.plant ? x.one.plant[1] * x.made : '', x.own, x.through, sinceOf(x) || ''].join('\t'))).join('\n');
  try { await navigator.clipboard.writeText(text); $('copy').textContent = 'Copied'; } catch { $('copy').textContent = 'Could not copy'; }
  setTimeout(() => { $('copy').textContent = 'Copy table'; }, 1600);
});

// ---------------------------------------------------------------- the years

let line = [];
// The same goal in every other year, a few years at a time so that the page stays awake.
function followYears() {
  const me = ++asked, all = []; line = []; curve();
  const some = () => {
    if (me !== asked) return;
    const until = performance.now() + 14;
    while (all.length < D.years.length && performance.now() < until) {
      const n = all.length;
      all.push(st.targets.some(t => at(t.build ? D.builds.find(b => b.key === t.key).year : D.goods.find(g => g.key === t.key).hours, n) === null) ? null : reckon(K, st, n));
      if (all[n]?.runsAway) all[n] = null;
    }
    if (all.length < D.years.length) return setTimeout(some, 0);
    line = all.map(r => r && r.sum.hours); turns(all); curve();
  };
  setTimeout(some, playing ? 0 : 60);
}
let events = [];
function turns(all) {
  events = [];
  for (let n = 1; n < all.length; n++) {
    const [a, b] = [all[n - 1], all[n]]; if (!a || !b) continue;
    for (const x of b.nodes) {
      const o = a.of.get(x.id), big = Math.max(x.through / b.sum.hours, o ? o.through / a.sum.hours : 0);
      if (!o || big < 0.02 || madeBy(x) === madeBy(o)) continue;
      events.push({ n, id: x.id, was: madeBy(o), now: madeBy(x), much: big * Math.abs(Math.log(x.fresh / o.fresh) || 0), by: x.fresh / o.fresh });
    }
  }
  events = events.filter(e => e.much > 0.002 && Math.abs(Math.log(e.by)) > 0.03).sort((a, b) => b.much - a.much).slice(0, 24).sort((a, b) => a.n - b.n || b.much - a.much);
  $('turns').innerHTML = events.map(e => `<button class="small" data-year="${D.years[e.n]}" data-on="${e.id}"><b>${D.years[e.n]}</b> ${esc(nameOf(e.id))}<br><span class="soft">${esc(e.now)} instead of ${esc(e.was[0].toLowerCase() + e.was.slice(1))}: ${e.by < 1 ? percent(1 - e.by) + ' less' : percent(e.by - 1) + ' more'} work in it</span></button>`).join('');
}
$('turns').addEventListener('click', e => { const t = e.target.closest('button'); if (t) { const n = +t.dataset.on; change(s => { s.year = +t.dataset.year; }, true); if (R.of.has(n)) choose(n); } });
function curve() {
  const svg = $('curve'), w = svg.clientWidth, h = 112, top = 16, low = 84, X = n => 34 + (w - 68) * n / (D.years.length - 1);
  const good = line.filter(x => x > 0), hi = Math.log(Math.max(...good, 1)), lo = Math.log(Math.min(...good, Math.max(...good, 1) * 0.9)), Y = v => low - (low - top) * (Math.log(v) - lo) / (hi - lo || 1);
  svg.setAttribute('viewBox', `0 0 ${w} ${h}`); svg.setAttribute('aria-valuenow', st.year); svg.setAttribute('aria-valuetext', `${st.year}, ${hoursOf(R.sum.hours)}`);
  const path = line.map((v, n) => v ? `${line[n - 1] ? 'L' : 'M'}${X(n).toFixed(1)} ${Y(v).toFixed(1)}` : '').join('');
  const step = w < 560 ? 10 : 5, marks = events.map(e => line.length && line[e.n] ? `<circle cx="${X(e.n)}" cy="${Y(line[e.n])}" r="4" fill="#f6efdf"/>` : '').join('');
  const here = line[y], right = X(y) > w - 150;
  svg.innerHTML = `<line x1="34" x2="${w - 34}" y1="${low + 8}" y2="${low + 8}" stroke="#2c555a"/>` + D.years.map((v, n) => n % (step * 2) === 0 ? `<text x="${X(n)}" y="${h - 3}" fill="#a9c0bd" font-size="13" text-anchor="middle">${v}</text>` : '').join('')
    + `<path d="${path}" fill="none" stroke="#a9c0bd" stroke-width="2" stroke-linejoin="round"/>${marks}<line x1="${X(y)}" x2="${X(y)}" y1="4" y2="${low + 14}" stroke="#ff7a59" stroke-width="2.5"/>`
    + (here ? `<circle cx="${X(y)}" cy="${Y(here)}" r="6" fill="#ff7a59" stroke="#163a3f" stroke-width="2"/><text x="${X(y) + (right ? -10 : 10)}" y="14" fill="#f6efdf" font-size="14" font-weight="600" text-anchor="${right ? 'end' : 'start'}">${hoursOf(here)}</text>` : '');
  const first = line.findIndex(x => x > 0);
  $('yearword').textContent = !line.length ? 'Reckoning the other years' : first < 0 ? '' : `Hours of work for the same goal, each year by its cheapest ways${Object.keys(st.picks).length ? ' and by yours' : ''}. From ${fmt(line[first])} in ${D.years[first]} to ${fmt(line.at(-1))} in ${D.years.at(-1)}${first ? `; before ${D.years[first]} it cannot be made` : ''}. Drag to any year.`;
}
const setYear = v => { const least = Math.max(...st.targets.map(firstYear)); v = Math.max(least, Math.min(D.years.at(-1), v)); if (v !== st.year) change(s => { s.year = v; }, true); };
const yearAt = e => { const b = $('curve').getBoundingClientRect(), n = Math.round((e.clientX - b.left - 34) / (b.width - 68) * (D.years.length - 1)); return D.years[Math.max(0, Math.min(D.years.length - 1, n))]; };
$('curve').addEventListener('pointerdown', e => { stop(); $('curve').setPointerCapture(e.pointerId); setYear(yearAt(e)); });
$('curve').addEventListener('pointermove', e => { if (e.buttons) setYear(yearAt(e)); });
$('curve').addEventListener('keydown', e => { const d = { ArrowLeft: -5, ArrowRight: 5, PageDown: -25, PageUp: 25 }[e.key]; if (d) { e.preventDefault(); setYear(st.year + d); } });
function stop() { clearInterval(playing); playing = null; $('play').textContent = 'Play history'; }
$('play').addEventListener('click', () => {
  if (playing) return stop();
  if (st.year >= D.years.at(-1)) setYear(0);
  $('play').textContent = 'Stop';
  playing = setInterval(() => { if (st.year >= D.years.at(-1)) stop(); else setYear(st.year + 5); }, 900);
});

// ---------------------------------------------------------------- the rest of the buttons

const view = (id, does) => $(id).addEventListener('click', () => { does(st); keep(); buttons(); place(true); });
view('m-chain', s => { s.mode = 'chain'; }); view('m-web', s => { s.mode = 'web'; });
for (const [id, key] of [['widths', 'width'], ['inks', 'ink'], ['least', 'least']]) $(id).addEventListener('change', e => { st[key] = key === 'least' ? +e.target.value : e.target.value; keep(); place(true); });
for (const o of ['wear', 'noScrap', 'works']) $('o-' + o).addEventListener('change', e => change(s => { s[o] = e.target.checked; }));
$('joint').addEventListener('change', e => change(s => { s.joint = e.target.value; }));
$('in').addEventListener('click', () => zoom(1.3)); $('out').addEventListener('click', () => zoom(1 / 1.3)); $('fit').addEventListener('click', fit);
$('full').addEventListener('click', () => { if (document.fullscreenElement) document.exitFullscreen(); else $('stage').requestFullscreen?.().catch(() => { $('full').disabled = true; }); });
$('undo').addEventListener('click', () => { const s = undo.pop(); if (s) { st = JSON.parse(s); renew(null); } });
$('fresh').addEventListener('click', () => change(s => { s.picks = {}; s.stops = []; s.wheel = null; }));
$('tries').addEventListener('click', e => { const i = e.target.dataset.i; if (i !== undefined) { stop(); picked = null; change(s => { const [, key, build, n, year] = TRIES[i]; s.targets = [{ key, build, n }]; s.year = year; s.picks = {}; s.stops = []; s.wheel = null; }); } });
addEventListener('keydown', e => {
  const typing = /INPUT|SELECT|TEXTAREA/.test(document.activeElement?.tagName);
  if (e.key === '/' && !typing) { e.preventDefault(); $('seekfor').focus(); }
  if ((e.ctrlKey || e.metaKey) && e.key === 'z' && !typing) { e.preventDefault(); $('undo').click(); }
});

// ---------------------------------------------------------------- beginning

async function fetched() {
  const r = await fetch('matter.json'); if (!r.ok) throw new Error(`matter.json: ${r.status}`);
  const read = r.body.getReader(), parts = []; let got = 0;
  for (;;) { const { done, value } = await read.read(); if (done) break; parts.push(value); got += value.length; $('loadword').textContent = `Fetching what everything is made of: ${(got / 1e6).toFixed(1)} MB`; }
  return JSON.parse(await new Blob(parts).text());
}
async function begin(kept) {
  try { D = await fetched(); } catch (e) { $('loadword').textContent = `The numbers could not be fetched (${e.message}). Open this page through a server, not as a file.`; $('loadbar').hidden = true; return; }
  K = openBook(D);
  sheet = new Image(); sheet.src = 'icons.png'; sheet.onload = paint;
  try { const s = kept || JSON.parse(localStorage.getItem(KEEP)); const there = t => (t.build ? D.builds : D.goods).some(x => x.key === t.key); if (s?.targets?.length && s.targets.every(there) && D.years.includes(s.year)) st = { ...st, ...s }; } catch { }
  $('version').textContent = `Out of the facts of Isolated State ${D.version}.`;
  $('tries').innerHTML = TRIES.map((t, i) => `<button data-i="${i}">${t[0]}</button>`).join('');
  $('curve').setAttribute('aria-valuemax', D.years.at(-1));
  $('loading').hidden = true;
  renew(null);
  if (R.runsAway) { st.picks = {}; renew(null); }
  let wide = 0;
  new ResizeObserver(() => { if (Math.abs(chart.clientWidth - wide) > 40) { wide = chart.clientWidth; fit(); } else paint(); curve(); }).observe($('board'));
  document.fonts?.ready.then(paint);
}
const hot = window.claude?.hot;
hot?.snapshot?.(() => st);
if (hot?.ready) hot.ready(d => begin(d?.targets ? d : null)); else begin(null);
}
