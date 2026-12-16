# Goods for 300: goods groups as the spine, the chain one step at a time (15 December 2026)

For the managing session, and for Stella with the pictures. Written from `main` at dedcad8f after three readers
(the interface as it is, the goods in the model, precedents in other games) and three designs (families, flows,
attention). Piece 1, the key and the list, landed with this page on 15 December 2026 (the viewer's README, "The
Markets panel"); the pieces after it are listed at the end.

Figures marked *1900* or *1850* are read from a recorded game: planet 7, settled start, six families, the
game's rules, to 1900. It is the same game as the reader's pictures: its ten-year changes and coal's £1.72
match them. Figures at 300 goods are made up, for layout, and are marked so.

## Her words, and what they ask

Stella, 15 December: "As for the goods, I love the idea of 300 goods, it will mean rethinking quite a bit of the UI,
but that is the direction I want to go."

Of the managing session's first idea (the interface shows families and chains, not a list of 300 goods: iron and
what it goes into; open a family to see its goods; prices and shortages summed per family), in her own message:
"Even thoug it is lexis to weigh in on, that does not stop us from working on it at all. Your idea sounds good,
and i would be sad to see it not in because you are leaving it to lexi"

Read plainly: build it now, on today's 30 goods, laid out for 300. Lexi weighs in on the pictures. Nothing waits
for her.

## In short: what I would build, and why

1. **One key, used everywhere.** Every good belongs to one *goods group* by what it is (Iron and steel, Clay
   wares, Coal and charcoal), and the groups sit in nine *sections*. Every place that names goods one by one
   names groups first. This is the families design, kept as the spine. Nothing a design or a reader found shows
   it failing, and two checks on the books show it holds (The choice, below).
2. **Markets › Goods becomes a list of groups** with three numbers each: Price (the change over ten years in the
   group's price index), Output (£, the last closed year) and Unmet (the share of demand's value that sellers did
   not fill). A group opens in place to its goods. At today's goods it is 27 lines; at 300 it is nine section
   rows that open.
3. **A card for each group, and for each good**: the chain one step each way. Its inputs by group, its buyers by
   kind and by group, where its value went (exact to the pound), where it is made, and a walk along the chain with
   a trail back. That is "iron and what it goes into", walked a step at a time, never drawn whole.
4. **The Making chart by group**: ribbons coloured by section and group, one ribbon per group between two boxes,
   a key that never cuts off, small works gathered by what they make, and a budget of ribbons with a foot that
   says what it left out.
5. **Then, in order**: the region's making; the map views by group; a Movers line and the news by group; a Needs
   half; the ideas list by group; matter writing the key; Find and a watch list if play asks for them.
6. **Every figure is the books'** (`accounts.rs`), which every game keeps and every recording carries. Nothing is
   drawn that the model does not hold: no goods abroad, no chain beyond one step, no tonnes added across goods, no
   hardship on a goods group.
7. **Two things the new interface will show at once**, both true of the model and both worth her eye:
   - In 1850 the region filled 57% of the value asked of machinery and 64% of bricks. When a market runs short,
     buyers for the day come first and orders for new works wait.
   - In 1900 the coal that went between towns cost its buyers £2.90M against £1.30M in the towns it left.
     Carriage and the merchants more than doubled its price on the road. That is the game's namesake, read
     straight off the books.

## Scores

1 to 5, 5 best. For cost, 5 is cheapest.

| Design | Reads 300 | True to the model | Look and words | Cost | In a line |
|---|---|---|---|---|---|
| Families (goods groups) | 4 | 5 | 4 | 3 | The spine: a partition that adds up, one step of chain, honest sums. Its row is too wide and one identity is wrong |
| Flows | 3 | 4 | 3 | 3 | The right chart to grow, with gathering rules that scale. A chart cannot be the place a player reads 300 prices |
| Attention (movers first) | 3 | 3 | 3 | 4 | Movers on the observer's own rule is the best single idea of the three. It leads with a list that changes every year, and errs twice about the model |

### Families: 4, 5, 4, 3

What it gets right:
- A partition by what a good is: one home for each good, so sums over groups add up and nothing is counted twice.
  Chains are what you open, not what you add.
- The readers and the precedents agree on the shape: a short shelf of groups (10 to 30), a few numbers each, the
  chain one step around one thing.
- Every figure is from the books. Unmet is counted town by town, never netted. No goods abroad. No colour
  thresholds.
- A group of one good is shown as the good, so the list at 30 reads much as today's.

Where it falls short (each mended in the choice):
- **The row is too wide.** Five columns (sparkline, change, output, unmet, worst good) in a list 347 px wide
  (`ui.rs`, `GOODS_W`) leave a name about 90 px. Today's name column is 161 px and holds 24 letters.
- **One identity is wrong.** It writes "Inputs + Wages + Rent + Profit ≈ Output, carting aside". The books'
  identity is exact and has two more parts, the merchants' cut (6% of value) and the managers. Measured on the
  recorded game: materials + fuel + the land's inputs + transport + wages + rent + managers + profit + the
  merchants' cut = the value of output, to the pound, for every group in 1800, 1850 and 1900.
- **Output valued as made × the year's mean town price.** The books' own value (each method's and each land
  use's, month by month) differs from it by about 1%, up to 7% for timber, which is partly cleared at the year's
  end. Use the books' value, so that the card's parts add up to the list's Output.
- **Rails in Made goods.** Rails are iron and steel products (SITC 677). With them in Iron and steel, "iron and
  what it goes into" reads in one group: ore, iron, steel, rails.
- **"Wood and fibre"** joins timber to wool and cloth. That is neither one material nor one trade, and at 300
  goods textiles alone are some twenty goods. Nine sections, with Textiles on its own.
- **"Not made yet"** uses a word the glossary keeps out of labels (output, not made). "No output yet".
- **Its fold rule depends on the window's height**, so the list would change shape when the window is resized.
  Fold by count instead.

### Flows: 3, 4, 3, 3

What it gets right:
- The Making chart exists, Stella asked for it, and its gathering rules are what make it read at 300: colour by
  group, boxes gathered by what they make past the cap, a ribbon budget with an honest foot, own use taken out of
  a gathered box. All of them go into piece 3.
- The region's making as the sum of the towns' charts, with trade between towns going in at the sellers' prices
  and out at the buyers', the difference being transport and the merchants. True, and coal shows it matters
  (+122% on the road in 1900).
- It is right about the record: every recording carries `asked` and the uses table.

Where it falls short:
- A chart explains; it does not index. No chart lets a player read 300 prices or find the one short good. The
  design says so itself ("the group strip is the index").
- **Transport bands on every box.** Measured on the recorded game, transport paid is 2.1% of the region's output
  in 1900 (4.1% in 1760). A band of 2 px on a box of 100 px says nothing. Between towns it is large for heavy goods,
  and the card's "Between towns" line shows that better.
- Many new marks to learn: boxes that open into groups and kinds, loops inside boxes, bow ties, rings on the map.

### Attention: 3, 3, 3, 4

What it gets right:
- **Movers**: the observer's boom, glut, shortage and slump rule applied to every good, ranked in £ a year, as one
  core function that the news and the panel both call, so that the two can never disagree. It goes into piece 6.
- The trail (Iron ore › Iron › Rails) and the walk; the price in £ and its change in one place, which ends the
  double number (Coal 0.43 on the row, £1.72 in its chart); testing at 300 from the first piece.
- Cheap pieces that each improve today's game.

Where it falls short:
- **Two errors about the model.** Its good's page has "Abroad" as a final buyer, and its movers "understate goods
  bought from abroad": no good crosses the sea in this model (`abroad.rs`: only technology does). And it says
  `asked` and the uses are kept only in a live game: both are in every recording (`acct_goods`' column `asked`,
  `acct_use_*`).
- **A front page that changes every year** is a news feed, not a place to learn. A shelf in a fixed order is
  learnt; Movers belongs on it as one line.
- **The rule was set on nine chosen goods.** On all goods its counts are unknown; the design guesses "about 0 to
  4" a year. Measure it before it leads anything.
- Watched and Find help a player who already knows what to look for. Useful later; not the answer to reading 300.
- "Industry" for a group: the news's "Shortages in N industries" counts goods, and the six trades are what a
  family runs. A third meaning would break rule 3. "Goods group" is the standard term (SITC) and is new to the
  game.

## The choice

**Families, as the spine, kept whole**, with these grafts:

- **From flows:** the Making chart's gathering rules (piece 3); the region's making with trade between towns
  (piece 4); the card's "Between towns" line, sent at the senders' prices and received at the buyers' (piece 2).
- **From attention:** Movers as one shared core function, with the news by group (piece 6); the trail on the card
  (piece 2); a good's price in £ beside its change (piece 1); a made-up content of 300 goods from the first piece;
  G stepping groups and Shift+G goods in the map views (piece 5); Find and a watch list later, if play asks.
- **My corrections:** four columns; the exact parts with the merchants' cut and the managers; Output as the books'
  value; a basket of output at the observer's prices; nine sections; rails with iron and steel; "No output yet";
  a fold rule by count; the key written into the record.

Why the spine holds (the readers' worry was that a group's average hides the one short good):

1. **Unmet by group is not flat, and a group row would have flagged each case.** Over 1750 to 1900 on the
   recorded game, years in which a group's unmet share reached 2%, and its highest:

   | Group | Years at 2% or more | Highest |
   |---|---|---|
   | Clay wares | 81 of 151 | 46% in 1846 |
   | Wood | 53 | 35% in 1888 |
   | Machinery | 49 | 66% in 1828 |
   | Tools | 43 | 30% in 1797 |
   | Iron and steel | 42 | 30% in 1836 |
   | Stone and lime | 15 | 7% in 1829 |
   | Gas and oil | 9 | 26% in 1857 |
   | Coal and charcoal | 4 | 3% in 1881 |
   | Grain | 0 | 0.3% |

   The worst good is one hover away, in the Unmet tooltip.
2. **Sums by group are exact.** The books' parts add to the value of output to the pound for every group (1800,
   1850, 1900), and the uses table equals the goods table's works columns to the pound (worst gap 0.0000%). A group's
   inputs and buyers by group are read, not estimated.
3. **At 30 goods it reads as today's list.** Thirteen of the twenty groups hold one good and show as that good.

## The key

### Today's 30 goods: nine sections, twenty groups

| Section | Hue: today's colour of | Groups (goods) |
|---|---|---|
| Farm goods | grain `#d6b85a` | Grain · Beer |
| Wood and paper | timber `#7a5a32` | Wood (timber, sawn timber) · Paper |
| Textiles | cloth `#a8476b` | Wool and cloth (wool, cloth) |
| Stone and clay | bricks `#a4492f` | Stone and lime (stone, lime and cement) · Clay wares (clay, bricks, pottery) · Glass |
| Metals | iron `#5b6670` | Iron and steel (iron ore, iron, steel, rails) |
| Fuel and power | coal `#2e2b28` | Coal and charcoal (coal, charcoal) · Gas and oil (town gas, oil) · Electricity |
| Chemicals | soap and chemicals `#c9c23a` | Soap and chemicals · Fertiliser |
| Made goods | machinery `#2f4b3c` | Tools · Machinery · Electrical goods |
| Services | the good now labelled Services `#8a6fa8` | Building work · Shops and offices (that good, relabelled) · Care |

Rules of the key:
- **By what a good is**, its material or its kind, never by who makes or buys it. Ores go with their metal, fuels
  with fuel and power.
- **One home each.** The content's order is the order shown.
- **Labels of one to three words**, sentence case (words.md, labels rule 1). "Stone, clay and glass", the readers'
  name, is four words; "Stone and clay" holds glass in its tooltip ("stone, sand and clay").
- **A group holds 1 to about 20 goods, a section 1 to about 8 groups.** The compile's check reports anything
  outside that as a ruler, not a gate.
- **Two labels are shared with the family game's six trades** (Iron and steel, Textiles), and they mean the same
  goods there. The other trades differ: Coal and mining holds the alkali works, for one. From piece 8 the ideas
  list sorts methods by the group of what they make, which ends that misfiling without touching the trades.
  Making the trades follow the groups would move numbers. That is a core decision with its own sweep, and needs
  her yes.

### Where the key lives

- **`data/content.toml`**, two new tables in the form of `[[news.group]]`: `[[goods_section]]` (name, label, hue)
  and `[[goods_group]]` (name, label, section, members in the order shown). They are read with stage 0 and kept
  by every stage laid over it, as the news's are. The goods' own lines do not change, so matter's compile, which
  writes goods by name and leaves their labels as they are, needs nothing for it.
- **The record's header** carries the key, as it carries the news's `share_groups`. A recording of another
  content then reads its own key. A recording made before falls back to the game's key by good name, and a good
  no group names goes under "Other goods". Today a recording has no heads at all, since `GoodKind` comes only
  from a live game's content.
- **No rule of the game reads it.** The core's new `goods_groups.rs` reads it (a reader, like `linked.rs`), and
  so does the viewer.

### Colours

- Each section's hue is today's colour of its leading good, so nothing new is invented. A group is a shade of its
  section's hue, by its order, lighter and darker in turn so that neighbours differ. Each good keeps its own colour
  for its own price chart and for the atlas.
- **The look is Stella's.** The colours reach her as before-and-after pictures of the Making chart (piece 3).
  The hues are nine lines of content, changed in one place.

### At 300 goods

Matter writes the key once its compile owns the content: raw goods by the metal of their deposit, materials by
their material family (`materials.toml`), products by their template's class, and the hand file overriding.
Each family on the route arrives as one new group, or as goods in an existing one:

| Family on the route | Where it goes |
|---|---|
| Copper with sulphur | Metals › Copper; Chemicals › Alkali and acids |
| Tin, lead and zinc | Metals › Tin; Metals › Lead and zinc |
| Salt, soda and the acids | Chemicals › Alkali and acids |
| Oil's fractions | Fuel and power › Gas and oil grows, or Oil products |
| Cement | Stone and clay › Stone and lime |
| Aluminium | Metals › Aluminium |
| Rubber and plastics | Chemicals › Rubber and plastics |

That makes about 30 groups at 300 goods.

## The figures, and what each is in the model

### Price

The change over ten years in the group's price index: ▲ or ▼ and a whole %, "steady" within 3% (today's rule).

- **Prices:** the observer's island price of each good, `price_X` (each town's price weighted by its people).
  It is the series today's list reads.
- **Basket:** each good's output over the five years before the link (`out_X`), with `linked.rs`'s link and
  window (5 and 5) and its join. So a group's basket changes in the same years as the cost of living's, at the
  same prices as `made_linked`.
- **A good with no output in the window** has no weight and enters at the next link. A group's index begins the
  first year one of its goods has output, and its change goes back no further than that, as a late good's does
  today (`late_note`).
- **A group of one good gives that good's change exactly** (the basket cancels), so today's rows read the same.
- **By month:** the same index month by month on the link's basket, and the change over twelve months.
- **The £ level of one good** sits in its line under the row, in its tooltip and in its chart. The index against
  1750 on today's row goes.

Checked on the recorded game: Iron and steel ▼ 38% from 1890 to 1900. Its basket from 1895 to 1899 was steel
62%, iron 34%, rails 3% and ore 1%, and steel fell 55%. Every group of one equals today's row.

### Output

The value of what the group's firms and farms made in the year, at the prices of the towns they sold in: the
books' own value (each method's and each land use's `value`, month by month), plus timber cleared at the year's
price.
- Gross: iron made into steel counts in both. The tooltip gives own use and net, and the change at constant
  prices.
- It is not made × the year's mean price. That differs from the books' value by about 1% (7% for timber), and the
  card's parts would not add up to it.

### Unmet

Over the group's goods and the towns, Σ max(asked − bought, 0) × the town's price, divided by Σ asked × price.
- Each town's term is at least 0, so one town's surplus never hides another's lack.
- It is counted month by month, since `asked` and the buyers' columns are months added up. An order that waits
  is asked again the next month and counts again (the builder checks this in `ledger.rs` and words the term to
  match).
- Shown to one decimal. Blank under 0.05%: that is rounding, not a threshold.
- The tooltip gives the demand, what was not filled, the most unmet good and the towns.

What it shows on the recorded game:

| | 1850 | 1900 |
|---|---|---|
| Machinery | 42.8% (Mallowthorpe 61%, Sandley 57%) | 0.2% |
| Clay wares | 30.9% (bricks 35.8%) | 2.1% (bricks 3.6%; Sandley £44k, Kelside £43k) |
| Wood | 19.7% (timber 29.2%) | 1.2% |
| Tools | 3.4% | 1.0% |
| Iron and steel | 1.5% | 0.1% |
| Grain, Wool and cloth, Coal and charcoal | under 1% | blank |

Why it is so high mid-century: under the game's rules (`plant_waits`), when a market runs short, buyers for the
day are served first, and orders for new works, railways and canals share what is left. Bricks, machinery and
timber are what new works are built of. Whether that rationing is too hard is the core's question (step 5,
capital), not the interface's. The interface makes it visible for the first time.

What it is not: hardship. A household short of food is measured against subsistence on the Needs half (piece
7), never on a goods group.

### No output yet

A good listed today (begun, by `replay::begun`) that the region has never made: it sits in one line at the foot,
not in its group's sums. In 1900 that is Fertiliser, Electricity, Electrical goods and Oil. Care is not listed,
since its idea has not come. A good made before but not this year keeps its row with Output £0. Charcoal in 1900
is one: nothing made, and 11% of what its buyers asked not filled, the rest drawn from store.

### The card

Iron and steel, *1900*, its value by part, exact to the pound:

| Part | £ |
|---|---|
| Materials | 1,287,201 |
| Fuel | 73,995 |
| The land's inputs (the mines') | 5,791 |
| Transport (materials in, output out) | 18,655 |
| Wages | 954,309 |
| Rent | 42,363 |
| Managers | 39,148 |
| Profit | 1,466,440 |
| Merchants' cut | 248,164 |
| **Sum = Output** | **4,136,066** |

The rest of the card:
- **Inputs by group**, from the uses table at the works' delivered cost: Iron and steel (own) £967k, Coal and
  charcoal £397k, and the mines' machinery £6k. The delivered cost includes the carting in; the builder reconciles
  it with materials + fuel.
- **Buyers by kind**, at the buyers' towns' prices, with the works split by the group of the buying method:
  Households £2.46M (steel bought for implements), Iron and steel (own) £953k, Machinery £336k, Into store £205k,
  Equipment (works being built) £106k, Farms and pits £73k, Tools £29k.
- **Between towns** reconciles the two: what buyers paid, with what went into store and what spoiled, is
  Output plus the value goods gained between towns. For coal in 1900, 1.54M units were sent: £1.30M at the
  senders' prices, £2.90M at the receivers'. So Coal and charcoal's buyers paid £5.65M, store included, for an
  output of £4.08M. The tooltip splits the gain into transport paid and the merchants' margin (`acct_trade_*`).
  What is left over (stock moved with districts, goods oversold, prices that moved within the year) is its own
  row: £41k on Iron and steel's £4.14M in 1900.
- **Store** goes on the side its sign puts it. In 1850 clay wares drew £674k from store, which is supply, not a
  negative buyer.

### Never drawn

- Goods abroad (`abroad.rs`: only technology crosses the sea).
- A chain beyond one step.
- Tonnes added across goods. Tonnes stay on the traffic view, where carts carry them.
- A line from a good to a need: the books do not hold that cross.
- Who bought from whom inside a town. A town's market pools each good (`making.rs`'s header).

## Screens

### 1. Markets › Goods at today's goods (*1900*, January 1901, planet 7)

```
 Markets                                                        Close
 [Goods]  The region  Work                        [By year]  By month
 Goods groups in 1900. Price is the change over 10 yr.
                                       Price      Output    Unmet
 Farm goods                            ▼ 18%      £9.57M
   Grain                               ▼ 20%      £6.87M
   Beer                                ▼ 12%      £2.69M
 Wood and paper                        steady     £2.18M     0.9%
   ▸ Wood                        2     ▲ 6%       £1.32M     1.2%
   Paper                               ▼ 15%       £854k
 Textiles
   ▸ Wool and cloth              2     steady     £15.8M
 Stone and clay                        ▼ 17%      £10.7M     1.6%
   ▸ Stone and lime              2     ▼ 13%      £2.00M     0.1%
   ▸ Clay wares                  3     ▼ 15%      £7.99M     2.1%
   Glass                               ▼ 39%       £729k
 Metals
   ▸ Iron and steel              4     ▼ 38%      £4.14M     0.1%
 Fuel and power                        ▼ 16%      £6.56M
   ▸ Coal and charcoal           2     ▼ 14%      £4.08M
   ▸ Gas and oil                 2     ▼ 23%      £2.48M
 Chemicals
   Soap and chemicals                  ▼ 19%       £926k
 Made goods                            ▼ 32%       £908k     0.2%
   Tools                               ▼ 35%        £88k     1.0%
   Machinery                           ▼ 31%       £820k     0.2%
 Services                              ▼ 13%      £20.8M
   Building work                       ▼ 9%       £8.82M
   Shops and offices                   ▼ 16%      £11.9M
 No output yet   Fertiliser · Electricity · Electrical goods · Oil
```

- **27 lines**, against today's 29 rows and three heads. Every figure above is the recorded game's.
- **Four columns**: name about 165 px, Price 52, Output 56, Unmet 44, in today's 347 px.
- **A section's line carries sums only when it holds two or more groups.** Textiles, Metals and Chemicals are
  headings.
- **A count after a group's name** says how many goods it holds. A group of one good shows as the good.
- **No red, no green.** ▲ and ▼ give direction. Unmet is plain.
- **The fold rule:** when the whole list, open, is at most 40 lines, everything is open, as now, and the wheel
  reaches the rest. Past 40, sections start shut and the last one opened stays open. The rule never depends on
  the window's height.
- **Clicks:** a section's line folds it; a group's row opens its goods; a good's row opens its line and chart, as
  today.

The same list in 1851 (*1850*), where the shortages show:

```
                                       Price      Output    Unmet
 Wood and paper                        ▲ 12%      £1.58M    17.5%
   ▸ Wood                        2     ▲ 16%      £1.35M    19.7%
   Paper                               ▼ 6%        £230k
 Stone and clay                        steady     £3.88M    23.9%
   ▸ Stone and lime              2     ▲ 10%      £1.16M     2.3%
   ▸ Clay wares                  3     ▼ 6%       £2.46M    30.9%
   Glass                               ▼ 15%       £262k
 Metals
   ▸ Iron and steel              4     ▼ 13%      £1.43M     1.5%
 Made goods                            ▼ 6%        £366k    35.7%
   Tools                               ▼ 10%       £116k     3.4%
   Machinery                           ▼ 4%        £250k    42.8%
```

### 2. A group opened, and a good (*1900*)

```
 Metals
   ▾ Iron and steel              4     ▼ 38%      £4.14M     0.1%
       Iron ore                        ▼ 15%        £52k
       Iron                            steady     £1.34M     0.2%
       Steel                           ▼ 55%      £2.67M
       Rails                           ▼ 30%        £77k

 Fuel and power                        ▼ 16%      £6.56M
   ▾ Coal and charcoal           2     ▼ 14%      £4.08M
       ▾ Coal                          ▼ 14%      £4.08M
           Price £1.72 · unit 29 kg · lowest Glenwick, highest Mallowthorpe
           [price chart, 1750 to 1900, £]
       Charcoal                        ▼ 6%           £0    11.0%
```

A good's line gives its price in £, its unit, and the lowest and highest towns (today's `good_tip`). The town
names above are placeholders for the builder's picture. There is one number for the level, the £, in the line and
in the chart, and one for the change, on the row.

### 3. Three tooltips (*1900*)

```
 Unmet demand  2.1%
 Demand that sellers did not fill, counted town by town and month by month.
   Demand                    £8.11M
   Not filled                 £169k
   Most unmet good           Bricks 3.6%
   Most unmet towns          Sandley £44k · Kelside £43k · Melbeck £31k
   Goods group · Unmet demand · Shortage ↗

 Price index  ▼ 38% in 10 yr
 The cost of iron and steel's basket against its cost ten years before.
   Basket                    output 1895 to 1899
   Steel           62%       ▼ 55%
   Iron            34%       steady
   Rails            3%       ▼ 30%
   Iron ore         1%       ▼ 15%
   Price index · Goods group

 Output  £15.8M
 What the goods group's firms and farms made in 1900, at their towns' prices.
   Used by its own firms     £6.68M
   Net                       £9.15M
   At constant prices        ▲ 15% in 10 yr
   Own use · Constant prices
```

(Iron and steel's output at constant prices rose 198% in the same ten years, and Clay wares' 66%.)

### 4. The list at 300 goods (made up, January 2050)

```
 Goods groups in 2049. Price is the change over 10 yr.    Made-up goods
                                       Price      Output    Unmet
 ▸ Farm goods                          ▲ 4%       £31.0M     0.2%
 ▸ Wood and paper                      ▼ 2%       £14.2M     0.1%
 ▸ Textiles                            ▲ 1%        £9.8M
 ▸ Stone and clay                      ▲ 6%       £20.5M     0.9%
 ▾ Metals                              ▲ 11%      £48.0M     1.6%
     ▸ Iron and steel           14     ▲ 3%       £23.1M     0.4%
     ▾ Copper                    9     ▲ 38%      £11.2M     4.1%
         Copper ore                    ▲ 30%       £2.1M
         Copper matte                  ▲ 33%       £1.8M     0.2%
         Refined copper                ▲ 41%       £3.0M     1.1%
         Copper wire                   ▲ 52%       £2.6M    12.4%
         Copper sheet                  ▲ 29%       £0.7M     0.8%
         Brass                         ▲ 22%       £0.6M     0.3%
         Copper sulphate               ▼ 4%        £0.4M
         and 2 with no output yet
     ▸ Lead and zinc             8     ▼ 5%        £3.1M     0.2%
     ▸ Tin                       4     ▼ 2%        £1.0M
     ▸ Aluminium                 7     ▼ 9%        £7.0M
     ▸ Alloys                    6     ▲ 2%        £1.9M     0.3%
     ▸ Precious metals           4     ▲ 12%       £0.7M
 ▸ Fuel and power                      ▲ 7%       £56.0M     0.4%
 ▸ Chemicals                           ▼ 3%       £29.0M     0.6%
 ▸ Made goods                          ▼ 12%      £94.0M     0.8%
 ▸ Services                            ▲ 21%       £142M
 No output yet   31 goods ›
```

- Shut, it is nine lines and a foot. Any good is three clicks from the panel, and one from any brown link.
- "Made-up goods" stands in the head while the made-up content is on, so that no picture of it can pass for
  the game.

### 5. A group's card

At today's goods (Iron and steel, *1900*). It opens on the right, where a town's card opens, from any brown
group link:

```
 Iron and steel                                              Close
 Goods group · Metals                          ‹ Coal and charcoal
 Price      ▼ 38% in 10 yr        [index chart, 1750 to 1900]
 Output     £4.14M                ▲ 198% in 10 yr at constant prices
 Unmet      0.1%                  Iron 0.2%
 Goods                            Price      Output    Unmet
   Iron ore                       ▼ 15%        £52k
   Iron                           steady     £1.34M     0.2%
   Steel                          ▼ 55%      £2.67M
   Rails                          ▼ 30%        £77k
 Inputs                £1.37M     Buyers                £4.17M
   Iron and steel       £967k       Households          £2.46M
   Coal and charcoal    £397k       Iron and steel       £953k
   The mines' machinery   £6k       Machinery            £336k
                                    Into store           £205k
                                    Equipment            £106k
                                    Farms and pits        £73k
                                    Tools                 £29k
                                  Between towns          +£83k
 Value of output       £4.14M
   Materials and fuel £1.37M    Wages £954k    Profit £1.47M
   Transport            £19k    Rent   £42k    Merchants' cut £248k
                                Managers £39k
 Output by town   Glenwick 41% · Mallowthorpe 19% · Bramham 9% · Sandley 9% · Melbeck 9%
 Methods          Air-blown converter · Coke blast furnace · Hot-blast furnace · Rolling mill · Iron mine
```

- **Inputs and Buyers** name groups as brown links. A click walks the card one step, and the trail (‹ Coal and
  charcoal) walks back. Six rows each, then "and N more".
- **Own use appears in both columns**, since it is both. Its tooltip says so.
- **Between towns** is a line under Buyers, with its parts in the tooltip. For iron and steel in 1900 it is small
  (+£83k: sent £740k, received £823k). For Coal and charcoal it is the story:

```
 Coal and charcoal                                           Close
 Goods group · Fuel and power
 Output     £4.08M                Unmet   blank · Charcoal 11.0%
 Inputs                 £90k      Buyers                £5.65M
   The colliery's machines £90k    Households          £2.10M
                                    Gas and oil         £1.43M
                                    Clay wares           £467k
                                    Iron and steel       £395k
                                    Beer                 £346k
                                    Soap and chemicals   £290k
                                    and 8 more           £629k
                                  Between towns        +£1.60M
                                    sent £1.30M · received £2.90M
 Value of output       £4.08M
   Wages £2.74M · Rent £923k · Merchants' cut £245k · Transport £81k · Machines £90k
 Output by town   Glenwick 50% · Mallowthorpe 15% · Kelside 13% · Melbeck 12% · Garside 8%
 Methods          Colliery
```

- The land's inputs are one row ("The colliery's machines"). The books keep them by land use, not by good, so they
  are not split by group. The tooltip says so.
- A card for a single good (Steel, Coal) is the same card over one good, reached by a click on a good in a
  card's Goods or in the list.

In 1850 the walk from Coal and charcoal to Iron and steel shows Crucible steel among the methods, and Clay wares'
card shows "From store £674k" on the side of supply.

At 300 goods (Copper, made up), the same card. Inputs and Buyers each show six rows and "and N more", and Goods
shows its nine rows. Nothing else changes shape.

### 6. The Making chart by group

What is there now (Garside, 1900, `making-1900.png`): 26 goods in the key and, by the flows design's count, 188
ribbons, one per good between two boxes.
Six browns cannot be told apart (clay, bricks, beer, pottery, sawn timber, building work). The key stops after
16 goods with "and 10 more goods".

After piece 3:
- **One ribbon per group between two boxes**, in its section's hue and its group's shade. The browns part by
  section: wood brown, clay red, building violet, beer wheat.
- **Hovering a ribbon lists its goods and £.**
- **The key lists every group drawn, under its section:**

```
 Farm goods ■ Grain ■ Beer     Wood and paper ■ Wood ■ Paper     Textiles ■ Wool and cloth
 Stone and clay ■ Stone and lime ■ Clay wares ■ Glass     Metals ■ Iron and steel
 Fuel and power ■ Coal and charcoal ■ Gas and oil     Chemicals ■ Soap and chemicals
 Made goods ■ Tools ■ Machinery     Services ■ Building work ■ Shops and offices
 Drawn 58 of 96 flows · 97% of the value                                  (counts illustrative)
```

- **Past the box cap**, small works are gathered by the section of what they make ("Metals, 3 kinds"), not by
  size into "Other works". What a gathered box uses of its own group is not drawn as a ribbon: it is a row of the
  box's tooltip, Own use.
- **A budget:** the largest ribbons first, up to about 60 or 97% of the value. The rest of each pair becomes one
  thin neutral ribbon, or nothing under half a pixel. The foot counts what was left out. A box's height always
  holds its whole value.
- **At 300 goods** the ribbons are per group (about 30, not 300), so a large town's 2,000 ribbons by good become
  a few hundred by group before the budget.
- **The chart's own words** move to the glossary's: workers, not hands; output, not made. The long subtitle goes
  into the head's tooltip.

### 7. Later screens, one line each

- **The region's making** (piece 4): the same chart summed over the towns. Trade between towns is one box in the
  middle, in at the senders' prices and out at the buyers', with transport and the merchants' margin as its rows.
  Transport for the whole region goes in the head as a share of output, with rows for land, works and between
  towns.
- **Map views by group** (piece 5): `Prices [Metals › Copper ▾] ‹ ›`, G for the next group, Shift+G for the next
  good. A town's colour for a group is a place price index, the region's basket at that town's prices. Output by
  group per town. Lexi's notes 18 and 33 meet this piece.
- **Movers and news by group** (piece 6): one line at the head of Goods ("Moved far from trend in 1900: Glass,
  slump · Steel, glut", illustrative), from the shared function the news calls. The news gathers by group. Its
  hashes move, and the rule is measured on all goods before it is switched on.
- **Needs** (piece 7): spending by need (`acct_needs`, kept), and the need delivered per head against
  subsistence once a yearly series of it is recorded.

## Words

### New terms (`data/words.toml`, in its form)

```toml
[term.goods_group]
name = "Goods group"
says = "Goods of one material or one kind, such as iron and steel. Every good belongs to exactly one goods group."
also = ["goods groups"]
see = ["section", "output", "price_index", "unmet_demand"]
wiki = ["Standard International Trade Classification"]

[term.section]
name = "Section"
says = "Goods groups of one broad kind, such as metals or fuel and power."
see = ["goods_group"]

[term.price_index]
name = "Price index"
says = "The cost of a fixed basket of goods against its cost at an earlier date. A goods group's basket is its output over the five years before the basket begins. A new basket begins every five years."
see = ["price", "goods_group", "constant_prices"]
wiki = ["Price index"]

[term.unmet_demand]
name = "Unmet demand"
says = "Demand that sellers did not fill, counted town by town and month by month. When a market runs short, buyers for the day come first. Orders for equipment, railways and canals wait, and count again each month they wait."
also = ["unmet"]
see = ["on_order", "equipment", "goods_group"]
wiki = ["Shortage"]

[term.no_output_yet]
name = "No output yet"
says = "A good no firm or farm in the region has made so far. Its figures join its goods group with its first output."
see = ["output", "goods_group"]

[term.constant_prices]
name = "Constant prices"
says = "Values counted at the prices of one period. A change at constant prices is a change in quantity alone."
see = ["price_index", "output"]
wiki = ["Real versus nominal value (economics)"]

[term.own_use]
name = "Own use"
says = "What a goods group's firms buy of the group's own goods, such as iron for making steel."
see = ["goods_group", "output"]
```

(Piece 2 adds `inputs` to own use's `see` once that term exists, since the glossary's test wants every link to
lead somewhere.)

With the card (piece 2):

```toml
[term.inputs]
name = "Inputs"
says = "The goods firms and farms use up in making their output, as materials and fuel. A goods group's inputs are shown by the goods group they come from."
see = ["materials", "heat", "goods_group"]
wiki = ["Intermediate consumption"]

[term.buyers]
name = "Buyers"
says = "Those who bought a good, by kind. Firms are shown by the goods group they make. Equipment is what firms being built or enlarged bought."
see = ["inputs", "goods_group", "equipment"]

[term.trade_between_towns]
name = "Trade between towns"
says = "Goods merchants buy in one town and sell in another. The price rises on the way by transport and the merchants' margin."
see = ["transport", "market_town"]

[term.merchants_cut]
name = "Merchants' cut"
says = "The share of each sale the town's merchants take for dealing in it. It is 6% of the sale's value."
see = ["price", "trade_between_towns"]

[term.managers]
name = "Managers"
says = "The share of a firm's profit paid to the managers a family hires to run it."
see = ["profit", "owner"]
```

Every sentence is 18 words or fewer and three to a term at most, and none uses a word kept out. Each must be true
of the code: the builders check unmet's third sentence against `ledger.rs`, the merchants' 6% against the params,
and the managers against `accounts.rs`, and change the words, not the code, where they differ. Wikipedia titles go
in only where the builder can confirm the article exists.

### Labels

- **Markets › Goods:** the head "Goods groups in 1900"; the note "Price is the change over 10 yr."; columns Price,
  Output, Unmet; the foot No output yet; changes as ▲ 4%, ▼ 20%, steady (words.md, labels rule 6).
- **The card:** "Goods group · Metals"; Price, Output, Unmet, Goods, Inputs, Buyers, Between towns, Value of
  output, Output by town, Methods; buyers' kinds Households, Farms and pits, Equipment, Railways and canals, Into
  store, From store, Spoiled (only over 1%).

### Renamed

- The good Services becomes **Shops and offices** (its `no_mass`: "a hand-month of shop, trade and office work").
  Otherwise the section Services would hold a good called Services. *Not done in piece 1:* the news prints goods'
  labels, so the rename moves the news's golden hashes too, not run.bin's alone. Piece 1 labels the goods group
  "Shops and offices" instead, and the list shows a group of one good by its group's label. The good's own label
  waits for a piece that re-anchors the news with it.
- The map view chip Markets (market areas) becomes **Market areas**, the glossary's own term, so "Markets" has one
  meaning.
- The map view chip Made here becomes **Output**.
- "not made yet" becomes **No output yet**; "up 4%" and "down 20%" become ▲ 4% and ▼ 20%.

### Kept out

- *Family* for goods: it is the great families'.
- *Industry* for a group: it is the news's count and the trades' sense.
- *Asked*, *dear*, *made* as a label, *the island's*, *a head*, *per cent*.

One sentence to look at, not this work's to change: the glossary's Frontier says "trade with the world goes by
sea". No good goes abroad in this model. If that sentence means boats between the region's own towns, it should
say so.

## The made-up 300 goods, without changing the game

- **A file of the viewer's tests**, `crates/isostate-viewer/tests/fixtures/goods300.toml`. It holds nine
  sections and about 32 groups in the content's form, and about 300 goods, each with a label, a group, `like`
  (one of today's goods whose figures it borrows), `scale` (on output and demand) and `from` (its first year of
  output, spread from 1750 to 2045, with about 30 still without output in 2049). Today's 30 goods are in it under
  their own names. Labels come from matter's names (`materials.toml`, the route's families): plausible, not the
  game's.
- **The viewer reads it only when `ISOSTATE_GOODS_FIXTURE` names it**, and only for a recorded game, as
  `ISOSTATE_LOOK` is read. It then replaces the recording's key with the file's and gives each made-up good the
  yearly figures of the good it is like: price changed by a fixed factor and a small seeded drift of its own,
  output and demand scaled, nothing before its first year. Same pictures on every run.
- **The head says "Made-up goods"** while it is on.
- **Nothing outside the viewer reads it**: not the core, not the content, not a saved game, and no game test.
- **The layouts at 300 are also pure tests** with no window: the list's lines and the fold rule, the card's rows,
  and the Making chart's `plan` and `paint` on a made-up town of about 150 kinds of works, painted to a picture.

A padded run.bin was the other way. It was put aside: the record is the core's to write, and a header of 300
goods would need a content of 300 goods behind it.

## The pieces, in order

| # | Piece | Needs | Size | Brief |
|---|---|---|---|---|
| 1 | The key in the content and the record; Markets › Goods by group; the terms; the made-up 300 | nothing | large | landed 15 December 2026 |
| 2 | A card for each group and good, and the walk | 1 | medium to large | briefed |
| 3 | The Making chart by group | 1 | medium | briefed |
| 4 | The region's making, with trade between towns | 3 | medium | later |
| 5 | Map views by group: the picker, G and Shift+G, a place price index, output by group | 1 | medium | later; Lexi's notes 18 and 33 |
| 6 | Movers, and the news by group | 1, 2 | medium; the news's hashes move | later; the rule measured first |
| 7 | A Needs half | 1 | medium; run.bin moves | later |
| 8 | Methods listed by group (a town's ideas, the Works tool) | 1 | small | later |
| 9 | Matter writes the key | 1, and matter's compile of a first new family | small to medium | later |
| 10 | Find and Watched | if play asks | medium | later |

**Order:** piece 1 alone. Then 2 and 3 side by side (no shared file but `data/words.toml`, where each adds its
own terms). Then 4, 5 and 6 as wanted, and 7 to 10 as their causes come. Each lands with pictures to Stella, and
a line on Lexi's page names the pictures.

## What Lexi is told

The text filed on `docs/backlog/for-lexi.md`, newest first, as its own section.

> ## 15 December 2026: goods, for when there are 300 of them
>
> Stella, on the goods to come and on who builds their interface. Her words are in quotation marks, as she wrote
> them; the rest is Claude's.
>
> "As for the goods, I love the idea of 300 goods, it will mean rethinking quite a bit of the UI, but that is the
> direction I want to go."
>
> Of the idea that the interface shows groups of goods and their chains rather than a list of 300: "Even thoug it
> is lexis to weigh in on, that does not stop us from working on it at all. Your idea sounds good, and i would be
> sad to see it not in because you are leaving it to lexi"
>
> *What is being built.* Claude builds it on main, in pieces, each landing with pictures. Every good belongs to
> one goods group by what it is (Iron and steel, Clay wares, Coal and charcoal), and the groups sit in nine
> sections (Farm goods, Wood and paper, Textiles, Stone and clay, Metals, Fuel and power, Chemicals, Made goods,
> Services). The first three pieces:
>
> 1. The Markets panel's Goods half lists groups, each with its price change over ten years, its output and its
>    unmet demand. A group opens to its goods.
> 2. A card for each goods group: its inputs and its buyers one step each way, where its value went, and where it
>    is made. Clicking a neighbour walks along the chain.
> 3. The Making chart coloured by group, with a key that lists every group and a foot that says what was left
>    out.
>
> Later: the region's making, the map views by group, the news by group, and a Needs half.
>
> *Where you come in.* Weigh in on the pictures at each landing: what reads badly, and what you would lay out
> another way. A variant of your own on contrib/lexperimental is welcome, and it will be looked at beside ours.
> Nothing waits for you, and nothing of yours waits for this.
>
> *Files.* These pieces work in the viewer's `ui.rs` (the Markets panel), `town_flow.rs` (Making), `live.rs`,
> `replay.rs`, `words.rs`, `tips.rs` and `firm_card.rs`, two labels in `overlay.rs`, and a new file for the card;
> in `data/content.toml` (the groups and sections) and `data/words.toml` (new terms); and in the core's new
> `goods_groups.rs`, `making.rs`, `inspect.rs` and `record.rs`. If you start work in any of these, say so here
> or on your page, so that both sides merge cleanly.
>
> *Words.* Goods are in a goods group, never a family: family stays the great families. The map views Markets
> and Made here become Market areas and Output, so the Markets panel's name has one meaning. The good Services
> becomes Shops and offices.
>
> *Where your notes meet it.* Your notes 18 and 33 (the map view following what you change) meet this work at
> the map views' piece, after the first three. That piece is open to your ideas before it is briefed. Your note
> 49 (more shown by hovering) runs through all of it: every number has a tooltip with its parts.

## Risks, heaviest first

1. **The made-up pictures pass for the game.** Hence "Made-up goods" in the head while the file is on, and every
   caption saying so.
2. **The 1850 shortages may be read as a fault of the interface.** The tooltip says what unmet is and why orders
   for equipment wait. Whether 43% of machinery's demand unfilled in 1850 is credible is the core's question for
   step 5. This work only shows it.
3. **The record at 300 goods.** The books' tables grow with towns × goods × years: 300 goods, 60 towns and 300
   years is about 475 MB of `acct_goods` alone. Measure it when matter's first family lands. A later piece may
   keep per-good region rows and only made and price by town.
4. **Two branches moving the golden hashes.** The rename moves run.bin, and core-speed moves them too. The gate's
   re-anchor on the merged tree settles it; whichever lands second takes the hashes again.
5. **The colours are Stella's.** Before-and-after pictures go to her; the hues are nine lines.
6. **Lexi's branches.** None touches these files today: contrib/lexi touches none of them, and contrib/lexperimental
   adds two lines to `ui.rs` and one to `replay.rs` since its last merge. The note on her page asks her to say if
   that changes.

## Open, for Stella

- The nine sections and their names, and "Shops and offices" for the good Services. They are hers to strike: each
  is one line of content.
- The colours, on the pictures of piece 3.
- Output gross on the row, with net in its tooltip. Chosen; she may prefer net.
- Whether the six trades should one day follow the groups. That moves numbers, needs its own sweep, and needs her
  yes.
- Movers: its rule is measured on every good before it leads anything (piece 6).
