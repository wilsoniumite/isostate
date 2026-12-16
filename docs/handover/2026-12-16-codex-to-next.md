# Handover, 16 December 2026, Codex to the next managing session

## 1. Where we are

This replaces my overnight checkpoint. At takeover, `main` and both published branches agreed on `df585475`. The queue was clear. Since the [15 December handover](2026-12-15-claude-to-codex.md) first went up, the goods list, sparse entry, interface tidy, year-end work, diet, railway water and radius, both market experiments and the gathered tests have landed. The market switches remain off. I checked that `entry_sparse`, `flow_stock` and `trade_routes` are all registered in the gathered tests. Ignore my local year-end rehearsal at `70804361`. The real merge landed separately.

**The first part of the hours work landed at `eebb2283` on both published branches.** It changes matter's tools and machinery, the treatment of energy spent on fuel preparation and the generated world. The [workshop table](../worlds/matter.md#the-workshops-16-december-2026) has the figures. The gate passed 752 core tests, with 11 ignored. All 1,279 settled and 1,278 landfall comparisons held and each required growth measure to 2050 was in its band. The separate colony comparison met 14 of 24. I checked the picture of a new game. All 180 matter tests passed separately with the ignored tests included.

**Timber landed at `0614f28c` on both published branches.** The [woodland comparison](../worlds/matter.md#standing-wood-16-december-2026) separates how much timber stands on a square from what a load costs at the road. It includes the trace from the previous checkpoint. The gate passed all nine test programs (752 passed, 11 ignored), both comparisons held, growth passed and the separate colony comparison met 14 of 24. I checked the picture. The 183 matter tests passed separately with the ignored tests included.

**Paper and stone landed at `e9fb9739` on both published branches.** The [comparison](../worlds/matter.md#paper-and-stone-16-december-2026) covers the mill and the mason. The 185 matter tests passed including ignored tests. The gate passed all nine core test programs. All 1,279 and 1,278 comparisons held, growth passed and the separate colony comparison met 14 of 24. I checked the picture.

**Household ware landed at `4ea49992` on both published branches.** The [comparison](../worlds/matter.md#pottery-and-glass-16-december-2026) covers the finished ware and the roof tiles. All 187 matter tests passed, including the extended solver check which needed a fresh basis in 1950. The gate passed all nine test programs. All 1,279 and 1,278 comparisons held, growth passed and the separate colony comparison met 14 of 24. I checked the picture. The gate is clear at this checkpoint.

**Goods and records landed at `39976286` on both published branches.** The goods card shows the makers and buyers. I checked the goods and shortcut hints at three sizes and the twelve pictures from the gate. All nine core test programs passed. Both comparisons held, growth passed and the separate colony comparison met 14 of 24. A 301-year record on 300 goods stayed identical to the byte when written a works and a year at a time. Peak private memory fell by 4,297 MiB. Orders for machines now take space as firms open. Their numbers stay permanent.

**Opening stocks landed at `2f6f5ce1` on both published branches.** The [comparison](../worlds/matter.md#what-a-shop-opens-with-16-december-2026) covers the quotes, opening sales and the space to open works. The game keeps its own limit. The compiled world has room for 500,000 works. All 199 matter tests passed including ignored tests. The sales example passed all four checks and reproduced the table. The gate passed all nine core programs, both comparisons held, growth passed and the separate colony comparison met 14 of 24. I checked the picture.

**Making and fuel landed at `ad3f44ac` on both published branches.** I checked the twelve pictures and the chart on a narrow screen. The gate passed 764 core tests with 13 ignored. All 1,279 and 1,278 comparisons held, growth passed and the separate colony comparison met 14 of 24. [Fuel](../rules/fuel.md) is a trial. The drive which failed with a negative fuel entry in 1904 now passes through 1940. A world can replace a land improvement by name and matter has the cost of a shared pair of harvest machines.

**The compiler pin landed at `e96f77ed` on both published branches.** Rust 1.100.1 passed both golden checks on Windows and Linux. The gate passed all nine programs with 764 tests and 13 ignored. Both reference comparisons held and growth met its bands. The separate colony comparison met 14 of 24. I checked the picture. The [Mac and Linux practice](https://github.com/wilsoniumite/isostate/actions/runs/49802513994) and a Windows practice are running. Check the three golden steps individually even if the jobs succeed. No release has been made at this checkpoint.

**Under way.** Check the gate and the published branches before repeating anything.

| Local branch | State and next step |
|---|---|
| `codex/coke-ovens` | Ready at `4f3e178f`, including `codex/wheat-harvest` and `codex/matter-catalogue`. 211 matter tests passed including ignored tests. The horse reaper leaves food cheaper on fifteen islands. A separate coke trade makes iron dearer on fourteen. The page on the matter world gives both comparisons and the two late falls in population to explain. |
| `codex/firebrick` | At `327ef7ba`, 214 matter tests passed including ignored tests. The kiln can supply five makers of iron and steel and two builders of ovens. Compare to 2050 with firebrick bought and made inside. The separate opening comparison ends at the warm-up. |
| `codex/grain-trace` | At `ca4366a8`. Reassign spare shipments to existing buyers short of a month's requests, off. Cleared Wyrford's nineteen hungry months when started from the same December. Across the whole trial with reapers hungry years fall from 21 to ten on landfall and rise from eleven to sixteen on settled. Compare both contents to 2050. A separate study of forestry asks why one timber sale can take almost every hand in town. |
| `codex/needs-wants` and `codex/feasible-bids` | Bounding work by what the town can provide gets landfall 39 past the April 1964 stop and through 2050. The population still falls. The existing measure of food counts grain for home brewing as fully eaten. Keep the switches off. Check what floor the goods of a builder can put up. When the base content changes, repeat the measurement of opening stocks for the checked-in world. |
| `codex/water-works` | At `e5754495`. Optional water use in kW of the square's power at the works' usual size. Most years of water-driven tools on landfall 7 would be on dry squares without the check. Check the cost of looking at old works when testing a site. |
| `night/g-land-rangefoot` | At `c67b9bf9`. Leave model 4 off. It lost plains on 12 of 14 planets. |

## 2. Where we are going

Separate wrought iron from cast. Today a smith can use pig iron without a finery. The catalogue gives the suppliers and users, and the plant file already covers the forge. Keep the separate coke and firebrick trades as comparisons. On landfalls 5 and 4 with coke bought in, trace the supply of ore and fuel and the markets of the ironworks before the fall in population.

Carry the needs and markets work into the full content. A sudden timber sale can leave the farmers almost without hands. A new town or a canal can leave the former market without grain when it has plenty of buyers and no profitable route for the seller. Follow the individual town through the change. The two faults need separate tests.

The next version is 0.6.0. Its [What's new](../WHATS-NEW.md) section is open. The timing is agreed privately. Check for an existing tag or release in progress, follow [the release steps](../RELEASING.md) and keep the funny lines.

## 3. What Stella has said

On 16 December, “Be ready to take over soon”, “I was hoping you could do a release”, “hiya, you cam get going” and later “you're meant to keep working”. Also on 16 December, “Yes, use subagents for independent work”. On moving to the full content, “If so, sounds like we should be switching to full matter sooner rather than later.” The earlier standing instructions are quoted and dated in [the previous handover, section 3](2026-12-15-claude-to-codex.md#3-what-stella-has-said-her-words-still-binding).

My reading is to continue across landings, bring forward the work that survives the move and reserve time to check the release on all three systems. The stopping point is agreed privately.

## 4. My assessment

The workshop hours exposed two errors in series. Replacing construction hours alone would still have lost smithing when the tasks were divided up. I trust the accounting much more now than I trust any single workshop as a guide to a whole trade. In particular we need independent evidence for the edge-tool works.

I expected delivery to matter more. In the 1840s the price change alone left less than 1% of demand for timber met. Giving each square its stock alone restored 96%. On both starts all sixteen runs now open railways. The old 595 lines ten years unfinished fall to seven. This leaves an earlier decline of the settled population and an enormous amount of stone going into shelter. Check the wage in goods before touching births or the ages.

The hardest case for food is landfall area 39. In the timber run it has 46 years with a town hungry after 1900. In about three quarters of its hungry person-months the grain requested by households would have been enough if supplied. In the other quarter the order itself falls short. The same area has 13 such years after changing paper alone. With paper and masonry together it has one, while area 4 goes from none to 24. A change to a small trade can send an island down a different course. In the household ware run area 39 has 68 hungry years on landfall. It is also one of three runs to exhaust the works table. Look at the runs one by one.

The limit on the number of firms affects even the direction of some conclusions. With new prices and opening stocks, raising the limit from 60,000 to 200,000 took landfall from 176 years with a town hungry after 1900 to 13 across eight areas. Two of those runs still filled the table. The other six have no such years. For area 5 alone the change gives the colony a railway and raises its 2050 population from a hundred thousand to over three million.

Rationing heat according to the fuel on hand cuts the warnings about the books from six to one in the game and from 31 to two in the compiled world. Yet the compiled landfalls have 26 hungry years after 1900 against twelve. Of the 26, area 39 has 25. Keep the switch off while investigating.

In the trial with two new trades, one estimate for a brick in an oven changes the price of gas. This changes opening sales of coal from 1.54 to 2.48 per head before anybody can make gas. Starting gas at its ceiling as the game already does for oil raises them to 52.81. By the tenth year all three are close to 1.3. Treat the first quote as part of the experiment.

## 5. What the next session may get wrong

The implement is sold in years of service inside matter and by weight in the game. Do not divide the hours per kilogram by its lifetime a second time. The machine processes need both a know-how requirement and a named drive in the hand file. Leaving the drive to the cheapest fold gave the steam hammer a water wheel. A heat bill alone did not catch the power spent preparing the fuel.

Grain sold over asked is the whole market's. A works may leave grain unbought for lack of another input. Compare the inventory before the month with the month's requests for a measure of rationing, and use households' receipts for their food. A stock read at the end already includes production and trade.

A large island can run out of places to found firms with thousands of active works and room to employ more people. The table counts every works ever built. A faster late game can be the effect of this limit. Check warnings on standard error.

## 6. What depends on my tools

The test reports, the gate and the paused branches are local. The release check belongs to this device and chat. Check its state before starting another. The checkpoint on the separate handover branch can be newer than the copy in the last landing.
