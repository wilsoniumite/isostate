# Make monthly market news the default for new games

Please take both patches through the normal landing gate. This is a proposal to switch the game now, for both settled and landfall starts. Merging the study alone leaves the game unchanged. The two patches are ordinary Git diffs against `4d1d868d`. They contain the game code, focused tests and rule pages. They do not depend on the research instrumentation.

## What a player would see

A merchant dispatches grain because last month's price in the next town would have paid for the journey. By now the price may have fallen. The same delivery tells local craftspeople what their neighbours know and tells surveyors which kinds of rock have rewarded a search. These readers use the information differently.

* A merchant needs a quote before sending goods. Freight, stocks and settlement keep their existing rules.
* The annual spread of techniques uses the last delivered proficiency, scaled by the number of months with teaching contact. A December discovery has to wait before it can spread overland.
* Each town can test one square per month. Both finds and dry holes change the odds surveyors assign to similar ground. Surveys cover coal and iron ore. Proven deposits are public and each town reports only its own observations, so repeating news cannot multiply the evidence.

The post starts after warm-up. It uses existing travel links with a one-month delay. Both editions, pending and delivered, live in the simulation. The game rebuilds them during replay. Keeping one schedule also leaves one place for a future printing or postal technology to change how news travels. This proposal has no invented postal upgrade, survey labour bill, player interface or foreign news service.

## Why this default deserves review

The existing game has current domestic prices and knows the whole mineral map. The post introduces imperfect information. Across the [five settled Matter cases](../results/summary.csv), the share of shipment value sent without a positive margin at current prices rose from zero to 9.35%. The share would be 17.21% with quarterly carriers. This is a dispatch calculation. Actual resale losses are unknown.

The count of town and method pairs that produced away from the inventor by 1779 went from 79 in the existing game to 61 by post. The post still let 34 of 42 [matched producers](../results/matched.csv) start sooner than under quarterly carriers. Three tied and five were later. The sample of producers changes with the rule. Use the existing game as the baseline for adoption, and the carriers to judge speed.

The proposal favours the one-month delay because it makes new information matter and limits the age of orders. It makes no claim that less information improves living standards. Read the [longer comparison](../results/through_1900.csv) before changing any reference values.

## What happens through 1900?

The follow-up compares the proposed monthly post with the existing game on three ordinary islands, each with a settled and a landfall start. It uses both proposed patches against `4d1d868d` with six families. The control explicitly turns the post off. Each history has 1,812 months. See the [levels and monthly file hashes](../results/through_1900.csv).

Changes are relative to the existing game. GDP per person, real wages, coal and ore compare the 1891–1900 monthly averages. Population and rail length are December 1900 observations. The rail column shows kilometres before and after the switch.

| Island | Start | GDP per person | Real wage | Coal | Iron ore | Population | Rail km |
|---:|---|---:|---:|---:|---:|---:|---:|
| 7 | settled | -20.3% | -16.5% | -19.0% | -37.2% | -5.7% | 1340 → 946 |
| 5 | settled | +1.2% | +4.7% | -4.5% | -20.3% | +3.2% | 1672 → 1466 |
| 39 | settled | +0.3% | +0.5% | -1.0% | +461.5% | -1.3% | 78 → 0 |
| 7 | landfall | -0.9% | +1.2% | -1.7% | +7.0% | +0.9% | 1242 → 1318 |
| 5 | landfall | -6.1% | -5.3% | +4.1% | +14.4% | +4.3% | 1576 → 1472 |
| 39 | landfall | -2.1% | +7.1% | -1.0% | +26.1% | -0.6% | 324 → 274 |

Settled 7 is the clearest warning about growth. Its late GDP per person fell from 11.42 to 9.11. Yet the same island from landfall had a difference below one percent. On settled 39 the two GDP figures differed by just 0.3%, even though the railway disappeared from the 1900 comparison. That island's large relative ore change is from a low base of 216 to 1,214 units a month. Inspect individual industries and transport as well as total output.

These are six comparisons chosen to check the switch, with no attempt to estimate a population average. A shipment changes prices, which in turn affect whether a new method or a mine pays. The histories cannot assign the long-run differences to one reader alone. Repeat the gate comparisons before accepting a new baseline.

## Apply in two stages

Work in a clean integration checkout with the contribution available. Keep the two changes separate so that the effect of introducing the switch can be distinguished from the effect of turning it on. Start with the unmodified game's reference sweeps.

```sh
git apply --index tools/knowledge_trial/proposal/01-market-news.patch
git diff --cached --check
cargo test --locked --profile work -p isostate-core --lib market_news::
git commit -m "Market news: carry prices, techniques and survey reports in the same post"
```

Check the off stage against the unchanged game on both starts. All facts should match. The switch is fixed at the start. In this stage a sweep can opt in with `--set market_news.enabled=true`.

```sh
git apply --index tools/knowledge_trial/proposal/02-default-on.patch
git diff --cached --check
cargo test --locked --profile work -p isostate-core --lib market_news::
cargo build --locked --profile work -p isostate-core --bin isostate-core --example save_state
python3 tools/knowledge_trial/proposal/verify.py target/work/isostate-core
git commit -m "New games: use the monthly post for markets, teaching and prospecting"
```

Use the executable's actual path on Windows. The previous rule is still available in a sweep with `--set market_news.enabled=false` or in a single run with a `--params` TOML overlay containing `[market_news]` and `enabled=false`.

The two patches apply in order to the unmodified contribution and to the named base. The experiment's separate `core.patch` belongs only in its private build. Never layer those research hooks onto these changes.

## Recheck the evidence

* [verify.py](verify.py) plays through 1779 with six families, checks the effective switch in each run, and compares all 360 monthly rows with the [recorded SHA-256 digests](references.csv). The three default cases use the trial's `post` series on Matter 7 settled, Matter 39 landfall and ordinary 5 settled. The last case switches news off and uses the original Matter 7 series. The references come from `bbd15dd3`. Reassess them if unrelated changes move the game.
* [through_1900.py](through_1900.py) plays ordinary seeds 7, 5 and 39 with six families from both starts under both rules. Run `python3 tools/knowledge_trial/proposal/through_1900.py target/work/isostate-core`. It checks dates and settings and writes a CSV under `target/knowledge-trial/through-1900`. Use a fresh `--out` for a repeat. The final population, town count and railway length are December observations. The other columns average the 120 monthly observations from January 1891 through December 1900. These few islands do not replace the gate.
* [save_check.rs](save_check.rs) reads the [original saves](legacy/) from the unmodified game at `bbd15dd3` on ordinary settled 7 and landfall 39. In a disposable checkout with both stages applied, copy it into `crates/isostate-core/examples/save_check.rs` and run the command below. It checks for drift and refused orders, compares the entire resaved file at month 14, plays another 24 months, compares against the old executable's month 38 save and replays again. To make fresh controls, run the same example against the original build with `write` and an empty directory.

```sh
cargo run --locked --profile work -p isostate-core --example save_check -- read tools/knowledge_trial/proposal/legacy
```

The proposed reader treats a missing `rules.market_news` as off, including on subsequent saves. The active default differs from the old fingerprint, so an older game can show a rules-change warning even when it replays exactly. The proposed marker is optional within layout 6. An older executable cannot reproduce a new monthly-post save. Consider reserving a new layout for those saves if old readers should refuse them outright.

## Before landing

Run the [normal gate](../../../docs/backlog/handover-11-december.md) on the current base. Include the full suites and examples, both starts across the gate areas, the 2050 guard and the viewer opening. Compare the changes in methods used, coal and ore, wages, population and production. Keep the existing purse and coal-book warnings visible. The proposal supplies no new golden hashes or standing facts. Once the intended differences have been reviewed, record their reason and update the references in a separate commit.
