// The page's sums without the page: node tools/calculator/try.js FOLDER [KEY AMOUNT YEAR]
const fs = require('fs'), path = require('path');
const R = require('./reckon.js'), C = require('./chart.js');
Object.assign(global, { waysTo: R.waysTo });
const [folder, key = 'steam_locomotive', n = '1', year = '1850'] = process.argv.slice(2);
const D = JSON.parse(fs.readFileSync(path.join(folder, 'matter.json'))), K = R.openBook(D);
const plain = { targets: [], picks: {}, stops: [], wheel: null, wear: true, works: false, joint: 'share', noScrap: false };
const name = id => id === K.WHEEL ? 'turning' : id < K.G ? D.goods[id].key : D.builds[K.buildOf(id)].key;
const build = !D.goods.some(g => g.key === key), y = D.years.indexOf(+year);
const one = R.reckon(K, { ...plain, targets: [{ key, build, n: +n }] }, y);
console.log(key, year, one.runsAway ? 'runs away' : `${one.nodes.length} nodes, ${one.edges.length} edges, ${one.rounds} rounds, ${one.sum.hours.toFixed(1)} hours; the book says ${(build ? '-' : R.at(D.goods.find(g => g.key === key).hours, y)?.toFixed(1))}`);
if (!one.runsAway) {
  const goals = one.nodes.filter(x => x.goal).reduce((s, x) => s + x.goal * x.each, 0);
  console.log('hours by the chain and by the sum agree:', Math.abs(goals / one.sum.hours - 1) < 1e-6, goals.toFixed(2));
  one.nodes.toSorted((a, b) => b.through - a.through).slice(0, 14).forEach(x => console.log('  ', name(x.id).padEnd(26), x.need.toPrecision(4).padStart(11), x.through.toFixed(1).padStart(9), 'h', x.one.way ? D.steps[x.one.way.step].key : x.one.heap ? 'heap' : ''));
}
// Hands' hours beside the game's own figure: where the two lie far apart, something is counted oddly.
{
  const far = [];
  for (const y of [0, 20, 34, 50]) D.goods.forEach(g => { const book = R.at(g.hours, y); if (book > 0 && !g.old) far.push([R.reckon(K, { ...plain, targets: [{ key: g.key, n: 1 }] }, y).sum.hours / book, g.key, D.years[y]]); });
  far.sort((a, b) => a[0] - b[0]);
  const show = l => l.map(([x, k, y]) => `${k} ${y} ${x.toPrecision(2)}`).join(', ');
  console.log(`hours of hands beside the book: a tenth lie under ${far[far.length / 10 | 0][0].toFixed(2)}, half under ${far[far.length / 2 | 0][0].toFixed(2)}, nine tenths under ${far[far.length * 0.9 | 0][0].toFixed(2)}\n  least: ${show(far.slice(0, 6))}\n  most: ${show(far.slice(-14))}`);
}
// Everything that can be had, in some years, with and without each switch: does it end, and do the hours agree?
for (const with_ of [{}, { works: true }, { joint: 'left' }, { joint: 'back' }, { works: true, joint: 'back', noScrap: true }]) {
  let ran = 0, away = [], off = [], most = 0, none = [];
  const from = process.hrtime.bigint();
  for (const y of [0, 20, 34, 50]) D.goods.forEach(g => {
    if (R.at(g.hours, y) === null) return;
    const r = R.reckon(K, { ...plain, ...with_, targets: [{ key: g.key, n: 1 }] }, y); ran++;
    if (r.runsAway) return away.push(`${g.key} ${D.years[y]}`);
    if (r.nodes.some(x => x.one.heap && !D.goods[x.id].old)) none.push(`${g.key} ${D.years[y]}`);
    most = Math.max(most, r.nodes.length);
    const goals = r.nodes.reduce((s, x) => s + x.goal * x.each, 0);
    if (with_.joint !== 'back' && Math.abs(goals - r.sum.hours) > 1e-5 * r.sum.hours) off.push(`${g.key} ${D.years[y]} ${goals} ${r.sum.hours}`);
  });
  console.log(JSON.stringify(with_), `${ran} chains, ${(Number(process.hrtime.bigint() - from) / 1e6 / ran).toFixed(1)} ms each, at most ${most} nodes; run away: ${away.length} ${away.slice(0, 6)}; hours off: ${off.length} ${off.slice(0, 3)}; no way and no scrap: ${none.length} ${none.slice(0, 4)}`);
}
