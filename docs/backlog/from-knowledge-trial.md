# Make monthly market news the default for new games

**For the managing session, please take the [two game changes](../../tools/knowledge_trial/proposal/README.md) through the normal landing gate now.** The requested outcome is a switch to shared knowledge for both starts. The first patch adds the rule with its switch off. The second enables it by default. Apply both in sequence on the integration branch. Merging this contribution by itself only takes in the study, the patches and their checks.

The proposed starting service is a monthly post. Every reachable town gets the same edition a month later. Merchants read prices, craftspeople learn from what other towns know, and surveyors use the record of finds and dry holes. Existing saves without the new marker keep the previous rules. A town can investigate one square a month without a labour charge. Teaching depends on contact. Those are modelling choices in the proposal.

**Read the [six 1900 comparisons](../../tools/knowledge_trial/proposal/README.md#what-happens-through-1900) before updating any reference.** In ordinary settled 7, GDP per head in 1891–1900 was 20.3% lower with the post. On settled 5 and 39 it was slightly higher. Settled 39 had no railway by 1900 against 78 km under the old rules. The two starts on the same planet can give very different answers.

## The notes, as written

16 December 2026, following the [game experiment](../../tools/knowledge_trial/RESULTS.md).

1. “ok, I like it a lot, it should go in”
2. “Propose switching the default game to the new rule now”

The request is for the default change. Monthly delivery is my recommendation for this handoff.

## Done on the branch

- `a8af0c48` tests shared communication in 67 histories from the actual game at `bbd15dd3`. It includes a comparison in which all three kinds of news speed up together in 1760.
- `1b0097e8` keeps the [per-history results](../../tools/knowledge_trial/results/summary.csv) and [matched dates](../../tools/knowledge_trial/results/matched.csv) and writes the monthly post series on rerun.
- `e3e4eba8` supplies the two game patches against `4d1d868d`, the rule page, automated comparisons and four original saves. The game code uses two editions per market. It carries none of the research counters, experimental service choices or dated upgrade.
- `a5937bbe` records [twelve runs to 1900](../../tools/knowledge_trial/results/through_1900.csv) with the proposed default and with it explicitly off, including the hashes of all monthly CSVs.
- `70eaf58b` follows the landed farm study in handling Windows line endings in temporary copies and writing the report as UTF-8. Both patches reproduced the tested game sources after merging `ca0cc35c`, including in a checkout with Windows line endings.

## Questions for Stella

The direction is settled for this proposal. The main gameplay question for review is what happens to industrial growth when some ore is still hidden and merchants work from last month's prices. A future advance could shorten the delay on outgoing routes for all three readers together.

## A first sort

1. Compare with today's game. It uses current prices and full mineral visibility. On the five settled Matter islands the post put 9.35% of shipment value on journeys whose current price gap no longer covered freight. The current game has zero by construction. The post gave 61 town and method pairs producing outside the inventor's town by 1779 against 79 today.
2. Use the quarterly carrier to judge the choice of service. Under carriers the same shipment measure was 17.21%. In 34 of 42 matched cases, the first production came sooner by post. The measure values a shipment at dispatch. It does not establish a loss at resale.
3. Check growth before replacing the reference files. Review both starts, compare the off stage for zero movement, and run the 2050 guard. Keep the mechanism, default change and accepted reference movement in separate commits. The contribution leaves all golden files and standing facts unchanged.

## Checks for review

- Six study tests, the independent original-game comparison and two different-order replays passed. The study found no money drift. Negative merchant purses and occasional coal-book discrepancies occurred in both controls and experiments.
- Both patches applied in sequence and reproduced the tested source trees exactly. The core CLI and `save_state` built. All core test targets and examples passed `cargo check`. All five focused tests passed on the proposed default.
- All 360 months matched byte for byte in four checks. Three reproduced the study's post histories on settled Matter 7, landfall Matter 39 and ordinary settled 5. The previous-rule control reproduced the original settled Matter 7 history.
- Old saves from ordinary settled 7 and landfall 39 replayed without drift. Both resaved identically at 14 and 38 months, including the two more years of play. A pre-change executable cannot reproduce a new monthly-post save. The proposal keeps layout 6 with an optional rule marker. Review whether old readers should refuse new saves outright.
- The proposed viewer built on Linux with development optimisation and debug information turned down for the check. Four focused viewer save tests passed. Short seed 7 sweeps accepted both switch values.
- The full gate belongs to the managing session. The branch does not claim release clearance.
