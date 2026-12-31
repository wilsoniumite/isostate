# What a thing is worth to whoever uses it

31 December 2026. Rules and facts change, so lane B. It goes before the third change of shape, before the second fleet and before the long lives: a century lived with these faults tells little about iron and steel.

**How it was seen.** In Stella's new land of 1883, 81 in 100 of all tools were made of stone and wood. Read `.claude/reports/day-31-dec/the-same-thing-by-two-ways.md` first, the first two reports of it: every find below stands there with file, line, cost by the year and how sure it is.

**What is wrong.** A good is one number, its amount. Two ways to it compete by cost alone, and no buyer sees a difference. Whatever is worse or better about the thing made one way has to stand somewhere, or it is lost. In some thirty goods the note under the entry says so ("three to a proper one", "they break under an engine", "washes off sooner") and the number does not.

**The rule, to stand in `facts/README.md` and as a treaty.** Whoever writes a second way to a good asks: is it the same thing to whoever uses it?

1. **It does the same work, only less of it or for a shorter time, and is bought again and again:** `makes` says how much of the good thing it is worth (`machinery.wooden` 0.45, `pumps.elm` 0.3). A shorter life is a lesser amount for whatever is used up by the year.
2. **It lasts longer or shorter in something that is built once and stands for decades** (rails, mains, hulls): `makes` would overcharge the first purchase, and a store mixes what lies in it, so no life can be written on a recipe and still be known to whoever builds. The builder asks by what it must do (`asks`, facts/ask), which gives each material its own life already (`cost::lasts`, `bill::life`), or the two are two goods.
3. **It cannot do the job at all:** no number helps. It is a good of its own that does only what it can. The test: does it still win at the honest number?
4. **It saves its user hours or fuel:** a helper, `turns`, or a good of its own.

Scale the lesser way down and not the better one up, or matter comes out of nothing (`iso-run matter --made-of`).

**Two pieces, side by side, each with its own files.**

## A. Hard goods (machine, metal, stone, wood, vehicle; builds; helpers)

* **Tools.** Stone and wood, and the hearth in the yard without steel, are both mended, or the trade only goes from the one to the other: about 0.25 (its own note says a third, the reader a fifth) and 0.6 beside a smith's tool with a steel edge. A land without iron can still make a first tool. Look a source up for each if there is one.
* **Rails.** Cast rails do not carry engines, and steel ones lie five to ten times as long as iron ones. Today every railway takes the cheapest, which is cast iron until after 1875, and all of them lie 28 years. By rule 2.
* **Pipes.** Elm in water mains lies 80 years like iron, and serves for steam and oil. By rule 2: `boiler_pipe_water` and its kin stand in `facts/ask/parts.toml` and nobody asks for them.
* **Ships.** A wooden paddler carries what an iron screw steamer does once the idea is known (carriers in `facts/ways.toml` hang on the idea, not on the ship); an iron sailing ship gets nothing for its longer life and its larger hold.
* Ploughs, pottery fired at home, furniture made at home, the wooden press, the oak wheel and the turbine, the windmill, machinery from a shop with lathes, slate, pressed baths, plastic and copper pipes, alnico: numbers in the report, sections A and B.
* Engines: later ones burn a third of the coal by the note of the good, and `turns` has one number for 1784 to 1950. Say what the smallest true way is; do it if it is small.
* **A list by the program:** `iso-run matter --beside`: every good with two ways or more, what each makes, what each costs in 1750, 1800, 1850, 1900 and 1950, which is cheapest, and the note of the lesser one where it holds a word such as sooner, weaker, coarser, less, poor, break, "not counted", "does not show". The next reader begins there.

## B. Soft goods (chemical, cloth, food, fuel, house, message, service; ideas of health)

* **Fertiliser** gives nitrogen, phosphorus and potash alike, whatever it is made of (`FERT_N`, `FERT_P`, `FERT_K` in `fields/given.rs`): 80 kg of nitrogen come out of a tonne of ground rock from 1750 on. What a field gets must be what is in the sack.
* **Medicines and vaccines.** Insulin, sulfa and serum act through any `medicines`, garden herbs too; polio is prevented by cowpox. What an idea gives has to come through the thing that this idea makes possible.
* **Paint** is whitewash on ships and engines. A good of its own that serves walls and homes.
* **Straw rope** rigs ships since the spinning machines of its craft do its hours too. Look whether a helper of a craft helps hand ways elsewhere that it cannot help (the report names two), and mend the rule if it is one.
* Hemp yarn as fine as linen, the ring scanner and the first X-ray tube, the dame school, stainless pots, the tiled stove, farm soap, spirit as petrol (and spirit at 40 in 100 taken as pure in two ways), stearin candles, brown briquettes, coke of gasworks in a blast furnace: numbers in the report.

**Not wanted.** A quality on every store and every offer: it would touch all that is bought and sold, for a few dozen goods. More kinds of hand tools: what industry needs (lathes, saws, edges for steel) has its own goods and asks. Numbers bent until iron comes out right: each is what a source or the note says, and what comes of it is told and not aimed at. The entries for saltpetre and explosives are Stella's: leave them and whatever would need them changed.

**Keep in mind.** A new good needs words, a picture, a place in the lists that are held together by tests, and somebody who can make it on the first day where history had it. Old countries' first day must still stand (rails and pipes of 1900). If games of 0.18.35 and 0.18.36 cannot be opened any more, that is allowed; say so in the first line.

**How it is held.** Smoke tests; `iso-run matter --strict`, `--ledger`, `--made-of`. Three countries (a new land, the half settled one, one from 1850 with a railway) before and after, three lucks each: which ways tools, rails, pipes and ships are made by, and what iron and steel are asked for. Six worlds lived to 1881 with and without the mend of stone tools alone lie in `D:/WS/isostate-work/scratch/tools-look`.
