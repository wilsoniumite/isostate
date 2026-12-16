# Operating works and shipping goods in the preview

Two decisions from the [agent study](agent-trial.md) can be tried independently in a running island. Both start off. In the Rules tab set `agents.works` and `agents.trade` to true. A settings file can also turn them on from the start, including the ten warm-up years.

```toml
[agents]
works = true
trade = true
```

A works already knows the price of its output and what it expects to spend on materials, fuel and wages. With `agents.works`, it runs another fraction of its capacity while the marginal return covers that cost. At the target margin it chooses half capacity. Its response to a small change in cost there matches the old rule. Further out, it can decide to stop entirely or run flat out. It still faces delays in hiring, the supply of inputs and the amount merchants will take. This is the matched operating rule used in the study's Bridge comparison. The study's separate Works example used a different elasticity.

A merchant has one stock of a good to offer several towns. With `agents.trade`, destinations compete for the same export allowance, at most 30% of that stock under the usual rules. The value of the next shipment falls with the amount sent along that route. With 100 sacks at the source, a cost of 1.20 including carriage and destinations offering 3.00 and 3.25, the rule sends 12 and 18 sacks. At those amounts, each route values the next sack at 2.50. Freight and stock settlement use the actual shipments. Leave `trade.routes` and `trade.local_first` off. Both rely on plans made before dividing a stock among the destinations.

## How to compare it

To give the island the same warm-up as the study, save the following as a list of edits, then pass its path to `run --edits`.

```json
[
  {"before":[1750,1],"edit":{"what":"rule","name":"agents.trade","value":true}},
  {"before":[1750,1],"edit":{"what":"rule","name":"agents.works","value":true}}
]
```

For example, from the repository root with this list at `edits.json`, run

```sh
cargo run --profile work -p isostate-core --bin isostate-core -- run --rules game --seed 7 --families 6 --start settled --end-year 1769 --params data/worlds/matter/params.toml --edits edits.json --lite --out target/agent-preview
```

## What the choices leave out

These are decisions by the existing works and merchants. Land demand already uses the equivalent curve. The household rule is a separate choice. No individual shopper, new credit account, remembered expectation, investment planner or family strategy is added here. The merchant divides physical goods without checking whether the buyer can finance them. A merchant purse can still run negative.

The two switches together with ordinary household decisions are closest to Bridge. Turning on different household tastes changes the experiment. The [study](agent-trial.md#two-fresh-planets) found that preserving preferences mattered for food production and hunger. A destination that can pay well can win a shipment while a poorer town goes hungry. Check deliveries and meals in poor towns, changes in farm employment, and the recovery after bad harvests before drawing a policy conclusion from extra trade. The early island trials give no assurance about an industrial economy or about turning every experiment on together.
