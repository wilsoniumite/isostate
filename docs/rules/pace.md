# Pace: works whose plant comes in over a year

A works that orders plant takes about a year on the mean to get it, as a real works takes time to build.

The code is `crates/isostate-core/src/pace.rs`, with one hook in `econ::step_month`: `capacity_orders`, marked "pace". It has no switch.

## How it works

1. A works that is founded or grows puts its plant on order: `f_order_K` (the capacity to come) and `f_order` (the goods still owed for it).
2. Each month `econ::capacity_orders` asks the merchants, for each works with an order, for `pace::share` of every good still owed. The asks join the month's trade as the works' plant line (`Buyer::WorksOrders, Trade::Plant` in the ledger).
3. `pace::share` is `1 / months` from `pace::FROM` (1750, the first year of the recorded run) and `PORT_SHARE` (a quarter) before it. The warm-up's months carry no year (`engel.year_now` is below 1750), so the warm-up is never paced, and the make of 1750 that the ideas' thresholds read does not move.
4. With `months` 12, half of an order is in by the eighth month, a third is still to come after a year and a twentieth after nearly three. The mean wait is a year. With a quarter it is four months.
5. A works' first plant, where its method has a least size and nothing is built yet, asks for `share` of the original bill each month, capped at what is still owed (`works::first_instalment`). A share of what remains alone would never finish.
6. What is delivered is paid for, and capacity arrives as its plant does (`works::first_ready`, `works::plant_ready`, or the share of the order's value paid). A works counts as building while more than `works.built_share` of its capacity is still on order, so a slower pace also delays its next order.

Nothing else is touched: what each works orders and when, the year's room, the review and its hurdle, the merchants' prices, the woods.

The machines for tasks have three orders for plant of their own (the works', the land's and the lorries', in `tasks.rs`). They ask `PORT_SHARE` a month and are not paced.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `pace.months` | 12 | each month a works asks for one part in this many of the plant still to come | picked by hand: a mean wait of a year, near the time to build a works |
| `pace::FROM` | 1750 | first year whose months are paced | the recorded run's first year |
| `pace::PORT_SHARE` | 0.25 | the share asked in the warm-up, and by the machines for tasks always | the old rule, kept |
| `works.built_share` | 0.05 | a works is building while more than this share of its capacity is on order | picked by hand ([works.md](works.md)) |

`--set pace.months=6,12,24` plays other paces. A `months` below 1 falls back to the quarter.

## What must stay true

- `tests/pace.rs`: the game's `PaceParams` is the default with `months` 12; `FROM` is 1750; `share` is `PORT_SHARE` with no year and in 1749, and a twelfth in 1750.
- **The mean wait is what cures, not the season.** The timber-and-brick cycle came from works asking for most of a year's plant in a few months. Once the works' orders were nearly all of the timber and bricks bought, one year's orders could exceed a year's cut, asked for in a season, and the prices swung threefold to fivefold every four or five years. Plant brought in evenly within one year did almost nothing for timber. Plant brought in evenly over two years, whose mean wait is also a year, did what this rule does. So a building season of twelve even parts is the wrong cure; keep the geometric share of what remains.
- **A slower pace calms more and costs more.** At 24 months the swings fall further but the wage and building a head fall too. Twelve is kept.
- **The first instalment must finish.** Without `works::first_instalment` a works with a least size can wait for ever for its last trace of a part, and the review sees it as never built.
- **Pay by class is settled over five years** ([pay.md](pay.md)) because the works' hiring lurches with their building. Pace makes the lurch smaller, not small enough for one year's reckoning.
- `RULES.md` does not count `pace::FROM` among the rules' dates: it is the first year of every game.

### With each works in its own month

Each works is reviewed in its own month (`by_month.rs`), so the December spike in orders is gone. That spike was a cause the cycle's trace could not rule out, so the rule was written before the measure: if the review by month without pace swung timber and bricks no more than the game with pace, pace would go. It swung them more, on both starts, on the gate's eight areas and islands 17 to 32. Pace stays, as the time to build. Orders spread over the months of a year took about a tenth off bricks' swing and nothing off timber's, which agrees with the lesson above.

## What is wrong with it

- **One number for every capital good.** A cottage and a power station take a year on the mean alike. The months could be a column of each capital good, a line of data.
- **The machines' plant is not paced.** A builder's pace is the builder's whoever orders, so it should reach all four orders (`ledger.rs` says so). They are electrical goods and machinery, not timber or bricks, so they were left.
- **It does not end timber's cycle.** It takes about three tenths off timber's swing and nearly half off bricks'. The rest is the woodmen, who hire on a price they expect months late and move a seventh of the way a month. That wants a woodman's own pace in the labour market.
- **The warm-up's quarter** is a second rule kept only so that 1750's make does not move.

[ROADMAP.md](../ROADMAP.md) replaces it with W3, plant at its real size ([works.md](../designs/works.md)): bills, least size and life from matter, a large works taking months or years to build and paid for as it rises.
