# Household demand and the next bad harvest

For the managing session, please consider `contrib/food-trial` for the
normal landing gate as research. The branch carries two reproducible
experiments and their findings. It leaves the game, its defaults and
the golden hashes unchanged. It stands on its own alongside the earlier
`contrib/agent-trial` study.

**Start with [What keeps farmers growing?](../probes/farm-trial.md)**
and the [five population comparisons](../../tools/farm_trial/results/population.csv).
The strongest household proposal passed all the checks together on
one of twenty histories. It is worth developing, with the population
effects addressed before adopting a rule.

## The notes, as written

There are no new playtest notes. These are measurements from an economy
experiment.

## Done on the branch

- `a6877c6c`, `a907aaea` — [A separate food market](../probes/food-trial.md)
  with five incomes, finite appetites, storage, spoilage and competing
  uses of grain. Giving everyone the town mean can hide hunger entirely.
- `cbb37240`, `91ac197b` — [The game trial](../probes/farm-trial.md)
  leaves farm hiring, production and trade running. In all twenty cases
  the option of costlier meals sustained more farm employment, production
  and merchant stocks per head than cupboards alone. The extra grain is a
  hypothetical cost. Matter still prices the whole diet as one good.
- `523abee8` — [Reproduction instructions](../../tools/farm_trial/README.md)
  distinguish the measured game at `aca89ca3` from the later
  [room and meal trials](../rules/wants.md). The research patch can
  be applied to either in a disposable copy.

## Questions for Stella

No decision is needed to read the studies. The adoption decision can
wait for a comparison against the current household experiments.

## A first sort

1. Build on the separation of eating and brewing in `wants.meals`.
   Follow orders through actual deliveries. Account separately for
   meals, other uses, cupboard stocks and decay.
2. Check the link to population first. The consumer may choose slightly
   less than a ration, but the worst town month below one already affects
   deaths and departures. On five ordinary settled starts the late
   population ratios ranged from 79.4% to 91.5% with those responses
   and 99.6% to 100.2% without them. The diagnostic turns both off to
   isolate their effect. Keep them on for a gameplay comparison.
3. Compare a distribution of meals and deficits with town averages.
   Separate a change of appetite from a physical shortage. Check the
   poorest fifth, other basics and the recovery as well as hunger counts.
4. Retest on current content, including the longer landfall 39 case.
   The original study runs through 1769. It leaves the after-1900
   question open. A competing use with real inputs and a delay would
   test whether people can free enough grain in time.

The recorded runs kept the household food accounts in balance. The
[watcher's warnings](../../tools/farm_trial/results/warnings.csv)
include negative merchant balances and coal book errors in controls
as well as treatments, plus a small iron ore discrepancy in one
meals-only case.

## Checks for review

On `bbd15dd3`, all eleven standalone tests and both focused farm tests
passed. The standalone rerun and a fresh scoring of the archived game
histories reproduced all eleven saved tables. On the recorded revision
the adjusted patch reproduced the three modified core files byte for byte.

Fresh runs on `bbd15dd3` covered Matter 7 settled, Matter 39 landfall
and ordinary 5 settled with the control, five budgets, richer meals and
the two late switches. The food balances and money drift checks passed.
The coal book and merchant warnings persisted. Ordinary 5 again gave a
late population ratio of 79.4%, rising to 99.6% with both dearth responses
off. These are compatibility checks. The full twenty histories in the
report are still those measured on `aca89ca3`.
