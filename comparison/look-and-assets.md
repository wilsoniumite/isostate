# The look and the drawn assets: the old game beside the new

Read, not run. Every kind of asset, 454 of them, is in [assets.csv](assets.csv) with its function, line, branch, and the piece of the new program it answers to. "Old" means the branch `consolidated-22dec`, which holds the last version of every `asset-*` set. `main` has the houses, plants, animals and first works, but not the factories by age, new housing, trains, lorries, open pits, wells, aged farms or tunnel mouths.

**In short.** Bring them all over. The old generators know nothing of Bevy. They need only glam, a small library for points in space, which the new program uses too. The new `kit` was built with a socket for them. Two things in it must change first: how a corner carries its colour, and a few missing facts in the list of pieces. And one choice is yours: size.

## 1. Your choice: how large is a house?

This decides more of the look than any asset.

| | Old | New |
|---|---|---|
| A storey as drawn, on the map's own scale | 41 m (`scale.rs:23`, 0.0205 of a 2 km square) | 7 m (2.8 m times `LARGER` 2.5, `scene/src/lib.rs`) |
| Times life size | about 15 (an old comment says five; the numbers do not) | 2.5 |

So the same house is six times smaller against the land. Your picture of the town of 1900 appears only from about six times nearer, and from high up a town is a stain.

Raising the one number is no cure: streets and yards have true lengths now, and would overflow. The new woods already have the answer. From afar they draw fewer trees, up to 4.8 times as wide (`woods.rs`, `drawn`). Houses do not, so from 13 km up one tree is as wide as a row of six. **I would let whatever people built grow in the same steps.** 2.5 times 4.8 is 12, nearly the old toy town, and close by it stays true. Judge it from pictures of both.

## 2. The bridge

One new file implements `Kit`: it calls the old function on level ground and hands back a `kit::Mesh`.

1. **Size.** Multiply by 136.6, which makes the old storey 2.8 m. One number fits nearly everything: the common tree comes out at 15.0 m (the stand-in has 15), a man at 1.6, a church tower at 22, a lorry 2.3 wide. Animals do not fit: the old ones are two to three times too large beside a house. Fit each to the height in the stand-in's table (`living.rs`, `BEASTS`).
2. **Turning.** Old fronts look to +z, new ones to -z: half a turn. Old vehicles and animals look to +x: a quarter turn.
3. **Detail.** Far, play and near are Far, Usual and Near.
4. **Chance.** The piece's `turn`, 0 to 7, becomes the old seed: eight of each kind, where every old house was its own.
5. **What to leave behind.** Old smoke and yards, because `draw` and `scene` make both. Keep the place of each chimney's mouth.
6. **Trees** come in four parts: green all year, leaves, bare limbs, blossom. They become the states Leaf, Autumn and Bare, and one new one, InFlower.

**Colour is the one real obstacle.** The old look file has 923 colours for things (255 without plants and animals), and generators shade and mix them at every corner: darker under the eaves and at the foot of a wall, a roof tinted by moss. The new `Ink` has 50 names and no shade. Pressed into those, six slates become one and 111 animals share three hides.

I would not press them. Let `scene` go on saying Ink, for it only needs to say "red brick, slate". But let each corner carry its own colour and one word for how it behaves: plain, leaf, glass, metal, glowing, never under snow, freezes. That is 20 bytes a corner where it is 16. The old palette already holds the snow part of that word (`palette.rs`, `mark_for_winter`).

**Houses and works need one more step.** An old house chooses its width from its plot and its brick from its street. The new scene has decided both, and better: the brick is what was cheap there. So the old functions must be told. Of the works, take the *parts* and not the whole yards: shed, saw-tooth roof, chimney, furnace, bottle kiln, tank, column, cooling tower, and the seven ages of factory. The new scene sets out a works step by step and has a line for 114 kinds of plant, where the old game had 19 kinds and a general one. That is the better idea.

## 3. What to add to the list of pieces

- **Tree: which plant it is.** It now says "broadleaf, 15 m". Of the 156 plants in the new facts 68 have a model of their own and 53 more a near relation; of the 115 animals 67 and 22. Without the key they collapse into twelve shapes. `woods.rs` has it in hand already.
- **Engine: what drives it.** The old game never knew. The new facts do (steam, diesel, electric), and the piece drops it.
- **Animal:** male, and flying. Your birds are to take off, and the old models can.
- **A decade** for the university, the tunnel mouth and the shed of a railway, and a **stone** for tunnels and bridges.
- **New kinds:** fronted terrace, back-to-backs, tenement (these need entries in the facts too), high-bay store, water tower, charcoal clamp, stacks of goods, dredge, haul truck, granary, aqueduct, winding house, engine shed.
- **Nobody places** the mill turned to flats, the car park, the bridge pier or the crop row. The scene should, or they should go.

**The old game never drew** cattle or sheep, people in the street, buses, trams, ships larger than one small sailing boat, windmills, gasholders, dams, schools, hospitals, lamps, pylons or signals. There the stand-ins are all there is. Its cart and boat are coarser than the stand-ins: keep the new ones.

## 4. How the old look is made, and what the new drawing does

| | Old | New | I would |
|---|---|---|---|
| **Drawing many** | Every house and tree its own; 320 to 450 MB sent to the card each year (0.6.0), later 842 | Equal pieces made once, drawn many times | Keep new. The old way froze the picture for 0.37 seconds at each turn of the year, until the sending was spread out |
| **Light** | Low warm sun from the south-west, blue sky light | The same, by latitude and month | Keep new |
| **Colours** | Passed through a film-like curve | Shown as written | Keep new, and judge the old colours again on one sheet |
| **Soft dark corners** | Baked under eaves, and worked out on screen besides | Only at the foot of things | Bring the baked part with the colour. It is much of the softness, and costs next to nothing |
| **Snow on roofs** | Lies in patches with an edge, drawn 1.7 times brighter, and lit as if it lay flat | Fades in evenly | Lift the last two. Without them a roof turned from the low sun stayed dark and did not read as snow |
| **Fields** | Painted, with furrows, strips and crop rows | Real outlines in plain colours, real hedges near by | Keep new, add the rows. They are half of "farmland" in your pictures |
| **Woods from afar** | Single trees fade into a ground painted from those very trees | Fewer, larger trees, then plain green | Watch it. The old game had crawling specks, brown winter noise and a wrong green before it got there |
| **Wild ground** | Mixed from climate, with flowers. You turned it down on 14 December and took it in on the 20th | A few flat materials, your "C" | Keep new |

Small things the old game learned by looking: a pale factory roof reads as litter from afar, so it was given its trade's colour; an idle works fades and its yard goes to weeds; at the fastest speeds the trees must keep their leaves, or whole forests blink.

## 5. In what order

1. Licence and credit.
2. Colour by corner, in `kit` and `draw`, tried on the stand-ins.
3. The bridge with houses only, on the showroom sheet, then in one town. **You look here.**
4. Trees and animals, with their keys. Biggest gain for least work. The common tree has 23 triangles; the stand-in, by my count, 43.
5. Trains, lorries, cars, tractors.
6. Parts of works, by age; then mines and wells; then farms.
7. Churches, station, bridges, the faces of tunnels.
8. Far-off sizes, snow, field rows.

My guess is some days for one AI builder; steps 4 to 7 can be shared out. The only test I would bring now is a small one: every piece can be made at all three details and has no broken triangle.

## 6. Whose it is

- **Lexi** made the living things with Claude, in her rounds: all 111 wild plants and 111 wild animals (`flora.rs`, `fauna.rs`), their colours, and the catalogue `living.toml`. The trains that bend, the passenger carriage and the fade of the far woods came from her notes.
- **Your side**, with Claude and Codex, made the rest.
- **Licence.** MIT or Apache 2.0, whichever one prefers. Both allow this. MIT asks that its text and the line "Copyright (c) 2026 The Isolated State authors" travel with the code. **The new folder has no licence file and does not name Lexi.** Add both licence texts, and a line in the credits: "Plants, animals and the living land: Lexi". The old credits named her for the menu picture and otherwise said "contributors", which was too little. The licence asks nobody's leave, but I would tell her.

**One more thing of hers to lift.** `living.toml` gives 202 plants and 138 animals their climates, with notes on where they are really found (the GBIF records, named 236 times). The new `facts/living` says of itself that it is from memory and nothing was looked up.

*Not seen:* any picture of the new program. Its look is read from its shaders. Plants and animals are matched by name, and "near relation" is my judgement.
