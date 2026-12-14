# The ground's look across every biome

**Parked on 14 December 2026, at Stella's word ("Yes, park it"). Nothing here is agreed and nothing is to be built from it yet.** It records what a ground lab showed her that day, the direction it points to, and what has to settle before the work is taken up. No build brief is written. When it is taken up, the lab makes the pictures again (below) and she decides from them.

## Why there was a lab

The ground is painted per pixel by `crates/isostate-viewer/src/terrain.wesl`. A game's ground is the old ground: each kind of land the simulation keeps (field, pasture, heath, wood, town, works) in the look file's own colours (`[land]` in `assets/look.toml`, `class_colour` in the shader). That palette is England's, and its seasons are the north's. Only the showcase's land of biomes and its real places (Doñana, Tadoba, Hustai, Svalbard and the rest) are painted from their conditions (`conditions_ground`). There each kind of ground (rock, dry, ordinary, damp, wet, shore) is a blend of the covers that grow on it (`[ground_cover]`, `living.rs` `Catalogue::covering`), with soft edges and a mottle over it. The planet's played areas will need ground for many climates.

Lexi's rounds 112 and 113 on `contrib/lexperimental` tried that. Round 112 painted a game's land from its conditions; round 113 picked the covers in random blobs with clean edges. Stella, on 14 December: "i dont like ground texture in either of 112 or 113, donana being the clearest case for me, but it's also clear the original won't work for certain interesting new kinds of biomes (Which i assume we have to solve for the planet climate work). I think it's solvable but I'm going to want to weigh in on it." Her art direction of the same day is on [Lexi's page](../backlog/for-lexi.md): the toy diorama, one level of detail with the houses as the reference, no splotchy ground.

## The lab

It is on the branch `night/ground-lab` (commits `f29f2b7a` and `679ddc45`, cut from `9b40fbd9`). It is not landed and is not meant to be as it stands: the conditions' tests still expect the field's texture without its new row. One switch picks the rule:

    ISOSTATE_GROUND=today|A|B|C|D        the rule for the ground worked out from conditions
    ISOSTATE_GROUND_PLACE=Coalbrookdale  a real place's climate laid over a game's island
                                         (its pasture, heath and woods; fields and towns keep theirs)
    ISOSTATE_GROUND_TONE=0.45            how far B's blobs keep their own colours
    ISOSTATE_NO_CARD=1                   the showcase's card and labels left out of the pictures
    ISOSTATE_GROUND_LIST=1               print each place's covers for each kind of ground
    --look crates/isostate-viewer/looks/ground-lab.toml
                                         round 113's brighter cover colours, used for A to D

For example, `ISOSTATE_NO_CARD=1 ISOSTATE_GROUND=C isostate-viewer --showcase --look crates/isostate-viewer/looks/ground-lab.toml --view donana.png,,9.5,176.5,0,45,10,0.55`. The game's pictures used `--new` (planet 7, Melgate at 72.5, 51.6) with `ISOSTATE_GROUND_PLACE`.

The rules:

- **Today:** main as it is.
- **A:** each kind of ground one colour, the cover most of it is, instead of the blend; soft edges and mottle as today.
- **B:** round 113's blobs, drawn under half strength toward today's blend.
- **C:** a few flat materials laid where the land puts them, with crisp edges and only a fine grain. The kinds of ground come from the lie of the land (`sites.rs`). The woods' floor lies where the trees stand thick over some 300 m, the open ground's cover elsewhere.
- **D:** only on a game's island. The old ground exactly as it is in midsummer (its fields, hedges, per-field greens, heath and woods), its pasture, heath and woods' floor each dyed by how far the climate's cover for it now is from the old ground's own in full leaf. A wet temperate place in summer gives the game as it is, to the pixel.

## What the pictures showed

![Five of the showcase's places, close, under today's rule, A, B and C](../shots/ground-lab/showcase-four-rules.jpg)

- **On the showcase's wild places, A looks like today.** Picking one colour instead of the blend changes little, so the colours were not what made the ground look like a photograph; the soft, mottled shapes were.
- **B is still camouflage.** Its blobs are random, so they cross the land without regard to it, even at half strength.
- **C reads cleanest where it follows the land:** Hustai's scree ridges on green steppe, Svalbard's heath and orange mire on tundra, the Tarim's floodplain cut clean from the sand, and Doñana's pale dune ridges in the straw. Its weak point is open woods. Decided tree by tree, Tadoba came out as polka dots. Decided over 300 m it is better but still patchy.

![A game's island with Doñana's climate in July: the game as it is, then today's rule, A, B and C](../shots/ground-lab/game-donana-four-rules.jpg)

- **In a game, every rule that paints the conditions over the game's land made it worse than the game as it is**, today's rule most of all. Coalbrookdale's ordinary ground is 91 per cent woods' floor in the blend, so the pastures go a muddy olive, and far off the land is one smear with the bluebells' drifts scattered over the fields. In Doñana's July, A and C turn the pastures straw with their hedges green, which reads well.

![D: the same island and cameras in five climates](../shots/ground-lab/game-d-five-climates.jpg)

- **D keeps the game and gives it the climate:** the game itself in Coalbrookdale's summer; straw pastures and a dark pine litter in Doñana's July; red-brown under the woods and pinkish straw in Tadoba's dry April; green in Hustai's August; grey-green with the climate's own snow far off in Svalbard. The trees and the crops are still England's in every climate.

All the pictures, and the single shots, are in `.claude/night/shots/ground-lab/` on Stella's machine, out of the repository.

## What Stella said

- After the showcase's pictures: "I think I'd need to also see some towns and other things, and more trees and stuff to make a call, but I don't really like any of them. I kinda like the today look as it is"
- After the game's: "I looked at those pics, and it's hard to judge but I guess I do like C. There's a decent chance we'll just leave all of this to later, there's a lot of other moving parts right now and perhaps we just wait until other things are more stable and done. I can take a look at D though since you're waiting for it"
- After D: "Yes, park it"

## The direction the lab points to (Claude's, not agreed)

C and D are one design. **Where the land is used** (fields, pasture, the heath that is grazed, the woods), the old ground's shapes stay, and the climate dyes its palette: D. **Where nothing is farmed** (dunes, marsh, scree, tundra, mud flats, the showcase's wild places), the land lays clean zones of flat material: C. **The climate decides the colour everywhere.** This keeps what Stella likes, the game as it is, and gives the new biomes the ground they need without a blend or a mottle over it.

## Before it is taken up

- A game reads its played area's climate (the planet's work); today only the lab lays one over a game.
- The trees of a game's woods follow the climate (Lexi's rounds on `contrib/lexperimental` do this for planets).
- The crops' calendar follows the climate. In D's pictures England's crops stand green in Doñana's July.
- Then the pictures again, with towns, fields and thick woods in each climate (Stella asked for towns and trees to judge by), and her eye on four things:
  - C's crisp edges against today's soft ones;
  - whether a wood's floor is a material of its own or the open ground with the trees alone saying "wood";
  - the colours: the lab used round 113's brighter covers, and Hustai's green is loud;
  - the far view.

Until then the ground's look stays as it is on main, and new work stays off it.
