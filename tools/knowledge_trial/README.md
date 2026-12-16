# When news travels faster

**For the managing session, [make monthly market news the default for new games](proposal/README.md).** The proposal includes two applicable patches. Introduce the mechanism with the switch off, then turn it on for both starts. Old saves keep their original information rules. The contribution alone leaves the live game unchanged.

The [findings](RESULTS.md), [67 histories](results/summary.csv) and [matched observations](results/matched.csv) come from a research build of Isostate at `bbd15dd3`. One market communication system changes actual orders, the spread and use of production methods, and the search for coal and ore. The build applies [the research hooks](core.patch) only to a private copy under `target`.

The same service delivers evidence to all three readers. A price goes out of date, learning takes practice, and evidence about a patch of ground can remain useful for generations. The teaching and geological assumptions remain open to revision.

## Reproduce

Use a checkout of the study before either proposal patch is applied. For the original measurements use `git worktree add --detach ../knowledge-study a8af0c48`. That revision contains the research tools on the recorded base. Later revisions also write the post series for verification. From the repository root on Linux, with the repository Rust toolchain, Python 3 and `patch` available, run

```sh
python3 tools/knowledge_trial/run.py
python3 tools/knowledge_trial/score.py
```

Open `target/knowledge-trial/runs/knowledge-trial.html` locally. The report is self-contained. To repeat a batch, give `run.py` a new `--out` folder, and pass that path to `score.py` as its positional argument. The runner also takes `--jobs` and `--built`. The latter reuses a previously built example. Set `ISOSTATE_GLOBE_CACHE` to an existing planet cache to reuse it.

The study plays January 1750 through December 1779 using the real monthly game, yearly reviews, six families and the normal warm-up. It uses no harvest shocks, pins or scripted inventions. Within a case it clones the same opening state and random streams for every rule. Endogenous decisions can change the order of subsequent random draws. Each branch is a different history that starts with the same island.

* The main panel uses Matter, settled, seeds 7, 5, 11, 17 and 39. There are ten histories per seed and a mirror check on 7.
* Separate checks cover Matter landfall on 7 and 39 with carriers, post and instant news, plus all five ordinary settled islands with carriers and instant news.
* In total there are 67 histories, two different-order replays and one independent stock CLI run. The report omits the duplicate mirror. It never pools the three different sets of worlds.

## What goes through the network

At the opening of a month each market publishes its prices, its own current levels of technical knowledge and its cumulative record of local surveys. A directed route uses the game's finite town travel cost between active markets. Each receiver stores the date of the newest issue from each reachable origin. A copy in transit can be overtaken. No fresh quotation is invented when a town republishes a report. A disconnected link is cleared. Reports are point to point over the game's existing travel cost matrix, with no simulation of individual messengers, loss, multi-hop gossip or competing uses of bandwidth.

One lookup in [news.rs](news.rs) supplies every reader with the issue, age and contact count. Prices are in money, skills in the game's existing fractions, and ground reports in counts of tests and hits by surface rock. This avoids a separate date or delivery rule per good, recipe and mineral. A seven-issue history suffices for the assumed schedules.

| Rule | Change after the common warm-up |
|---|---|
| `carrier` | Dispatch quarterly. Delay in months is travel cost divided by the existing diffusion distance of 35, rounded up and bounded to 1–4. |
| `post` | Dispatch monthly with a one-month delay. |
| `wire` | Dispatch monthly with immediate delivery on reachable links. |
| `upgrade` | Carriers through 1759, then instant delivery for all topics from January 1760. |
| `prices`, `skills`, `reports` | On carrier routes, give a single reader access to the current edition. The skills comparison also gives monthly teaching contact. |
| `reread` | Carriers, but a received technical report can be studied at full intensity between deliveries. |
| `local` | Carriers for prices and technology. Each surveyor uses only their own field notes. |
| `game` | Unchanged decisions with the diagnostic counters. Deposits are fully visible. |
| `mirror` | Route prices and methods through instant news while retaining the original full visibility of deposits. |

These are hypothetical services. The upgrade is assigned externally and costs nothing. The names describe the schedules, with no historical claim about the telegraph in 1760. A newly connected trader waits for the first quote. A production version could make printing or a post office available locally and change the departure schedule or delay on the links it serves.

### Merchants

Only the destination price used to choose shipments changes. Current stock, export caps, freight, settlement, the accounts and actual market prices remain in the game. The observer values shipments at the source price after scaling orders and checks that this adds up to the game's own trade measure. It flags a shipment if the current destination price minus source price and freight is zero or negative. This is a contemporaneous margin check. Resale profit is unknown. A zero rate with instant prices is a mechanical check on the rule.

### Teachers and producers

Local invention, learning by doing, port contact with the outside world and entry decisions remain in the game. Each December the year's inventions are included in the closing edition before diffusion. The usual domestic weights read the latest delivered proficiency. Each sender's contribution is scaled by the fraction of this year's months in which a fresh issue arrived. This teaching assumption is material. The rereading comparison removes the frequency penalty while preserving delay. A newly learned skill can subsequently be taught elsewhere.

A town clears the knowledge condition for a production method at proficiency above 0.02. Profitability, inputs, capital and entry still matter. The adoption records cover methods discovered domestically during play and towns other than the inventor's. A recipe year is one such eligible town and method pair at one year end. A first production requires positive recorded output from a works. The matched file compares only events with the same seed, origin, invention year, method and receiving town name in both histories. These matches select for survival and spread. Read them alongside the counts of all methods put to use.

### Surveyors and mine owners

Initial leases and any surface show are public for the whole economic square and mineral. The experiment clears remembered bids for unopened coal and ore heads. The mine review can use a deposit only when public. The world still contains all of its original geological fields. Earlier warm-up decisions can reflect the full map and a disused working can be rediscovered. The measured output test requires extraction **after** the find.

Each active market can test one untested, non-urban land square per month in its catchment. Either mineral must still be unknown. Choose the highest score, with ties going to the first square in map order.

```text
score = (1 + hits) / (2 + tests) / (1 + local cartage cost / 10)
```

The relevant count is for the most common dry surface rock on the square. A town adds its own observations to each other source's latest totals exactly once. Dry holes count. Only after selecting the square does a probe inspect the actual fine-grid nodes. A positive economic field with a workable node down to 150 m reveals the square's original grade for that mineral. The next mine review may lease it. Survey results first go into the next edition. A dry hole stays tested and proof is public island-wide, even when detailed field notes travel slowly.

The observer also ranks a second square using only local notes on exactly the same day. It checks what that choice would have revealed without changing the map, the records or future choices. An unchosen square can recur. These within-day comparisons ask whether incoming reports helped today's choice. The `local` history instead asks what would happen after years of learning entirely from one's own surveys.

This is a deliberately small search rule. It has no survey labour bill, owner, detailed charting frontier, uncertainty about proofs, resampling, mineral-specific targets, value-of-information calculation or spatial correlation beyond surface rock. It exercises the real deposit and mine machinery without implementing the full [prospecting design](../../docs/designs/prospecting.md).

## Output and checks

* `summary.csv` contains one row per history. `matched.csv` pairs eligibility and production dates with the carrier baseline. A positive difference means earlier adoption.
* Per-case `annual.csv` records year-end population and active towns, annual mean real income and GDP per person, annual coal and ore output, and annual trade value. Divide `wrong` or `age_value` by `trade` for the flagged share or value-weighted quote age. Ratios in the report pool numerators and denominators. Group income means give equal weight to islands.
* `discoveries`, `eligible` and `made` count domestic methods found, eligible remote pairs at year end and pairs ever in production. `crossed` counts newly crossed method thresholds during diffusion, including imported methods. `needed` counts those that would not have crossed that year without the domestic contribution, holding all earlier learning fixed. `methods.csv` records first dates and town names.
* A survey `hit` counts once even when both minerals are revealed. `found_coal` and `found_ore` count mineral-square pairs separately. `old_sites` counts those with previous extraction. `leased` is the current number of discovered pairs under lease. `dug` counts pairs with subsequent output cumulatively. `redirected`, `gained` and `missed` compare the chosen site against the same-day local choice.
* `faults.csv` preserves purse, goods-book and money-drift findings from the game's watcher. The build runs six focused tests. The runner compares the full monthly CSV from a separate unmodified CLI run to both the control and the instant mirror on seed 7. It replays two rules in reverse order, checks all ten pre-upgrade years, validates shipment and survey accounting and stops on a money drift.

For the results and decision see [RESULTS.md](RESULTS.md).

The one-month post check compares two different summation orders, one over individual shipments and one over the game's pairwise totals. Exact floating-point equality failed at a relative difference below seven parts in 10¹⁵. The check now uses a relative tolerance of 10⁻¹². The replay and unmodified-game comparisons still require byte equality.
