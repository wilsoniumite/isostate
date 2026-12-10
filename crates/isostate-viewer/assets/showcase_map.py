"""Make the showcase island's built-in map (crates/isostate-viewer/assets/showcase.txt).

usage: python crates/isostate-viewer/assets/showcase_map.py [--check] [--out PATH]

The map is plain text, one character to a node of the simulation's grid (500 m, four to a cell),
and can be drawn on by hand; this script is how the built-in one was drawn, so that it can be
changed by changing a number here rather than a hundred lines of characters. Every part of the
island is set below, in nodes (x across, y down), with what it is for:

  the fair's ground (D)      FAIR, where everything is set out (showcase/fair.rs lays it out; the
                             fair test says if it no longer fits, and by how much)
  the island's body          BODY, an ellipse with a ragged coast round the fair
  the water bay              COAST, the straight south coast west of BAY_EAST, and the creeks cut
                             into it north of it, each a case of narrow water, named; at its east
                             end a tideway with saltmarsh at its mouth and above it a river through
                             a lake (TIDEWAY), a stream joining it and fen along it; a beach with a
                             lagoon behind it; and islands off the coast (ISLAND, ROCK)
  hills and mountains        HILLS, MOUNTAINS, in the east
  the towns                  TOWNS: Showhaven on the east coast, Fairfield inland
  a lake and a river         LAKE among the hills, RIVER from the mountains to the south coast
  the land of biomes (g)     BIOMES, an island of its own south of the bay, level ground that
                             showcase/biomes.rs sets out in a district for each of the globe's
                             biomes, with a beach round it
  Örnsköldsvik               ORNSKOLDSVIK, an island of its own east of the land of biomes: the
                             Swedish High Coast in miniature, wooded hills down to the sea with a
                             fjord reaching into them, a river down its valley to the fjord's
                             head, a lake and a stream, a mire, cliffs on the south-west and
                             islands off the coast. Its mark names it after the place of the
                             catalogue of living things (living.toml) whose plants it grows, each
                             on its kind of ground (showcase/wilds.rs); higher hills HC_HEIGHTS
  Coalbrookdale              COALBROOKDALE, an island of its own south of the land of biomes: the
                             Severn's gorge in miniature, the river rising in a mere in the west,
                             across its floodplain and its fen, through the gorge between Lincoln
                             Hill and Benthall Edge and down to the sea; the dale's brook coming
                             down to it from the north past the furnace pools; the Wrekin, a
                             hill of its own, to the north-west
  Ouro Preto                OURO_PRETO, an island of its own east of Coalbrookdale's: Minas
                             Gerais's highland in miniature, the quartzite ridge of the Serra de
                             Ouro Preto in the north, Itacolomi's peak in the south-east and a
                             ridge in the south-west, a river down a narrow valley between them to
                             the sea with streams coming down to it, and a wet hollow at its head
  Pittsburgh                 PITTSBURGH, an island of its own south of Coalbrookdale's and Ouro
                             Preto's: the Allegheny plateau's hills in miniature, cut by the
                             three rivers, the Allegheny from the north-east and the Monongahela
                             from the south-east meeting at the Point to make the Ohio, which
                             goes north-west to the sea; their narrow floodplains, the Golden
                             Triangle's flat at the Point and Mount Washington's steep face over
                             it with no floodplain under it; Chartiers Creek and Saw Mill Run
                             coming into the Ohio from the south, Pine Creek into the Allegheny
                             from the north and Turtle Creek into the Monongahela from the east,
                             and a marsh on the Ohio's floodplain
  the Sundarbans             SUNDARBANS, an island of its own south of Pittsburgh's: the Ganges'
                             delta in miniature, low land (d) a metre or two over the tides, cut
                             by the estuaries that come up from the Bay, the khals across
                             between them and the blind creeks off them, so that its south is
                             islands; each island's middle a basin of marsh, its banks along the
                             water; and Sagar Island at the Hooghly's mouth to the west
  Ballarat                   BALLARAT, an island of its own east of the Sundarbans': the Victorian
                             goldfields in miniature, the Ordovician hills east of the Yarrowee
                             and the basalt plain west of it; the river coming down from Gong Gong
                             in the north-east through the town and away south past Magpie and
                             Cambrian Hill to the sea (beyond the island it becomes the Leigh);
                             Lake Wendouree on the plain in its reedbeds, and Gnarr Creek from it
                             to the river; Canadian Creek coming in from the Canadian Forest;
                             Winter Swamp out on the plain; and the two cones, Mount Warrenheip to
                             the east and Mount Buninyong to the south-south-east
  Cairo                      CAIRO, an island of its own south of the Sundarbans' and Ballarat's:
                             the Nile's valley at the head of the Delta in miniature, the river
                             through the island from the sea in the south to the sea in the north,
                             parting round Warraq, Gezira and Roda, so that the island is both its
                             banks (the seas stand for the river above and below, its pool held
                             level by the Delta Barrage); its floodplain (v), low and level, wide
                             on the west bank to the foot of the desert's terraces, the Giza
                             plateau and Saqqara's (c), and narrow on the east under the Mokattam
                             and the Tura hills (p), the eastern desert's plateau running on
                             behind them and Wadi Degla cut through it; the gravel terraces of
                             Abbassia and Heliopolis to the north-east and Gebel Ahmar on them;
                             the Abu Rawash hills to the north-west and the higher desert west of
                             Giza (h); and a backwater's marsh on the west bank below Warraq
  Manaus                     MANAUS, an island of its own south-west of Cairo's: the Amazon where
                             its waters meet, in miniature, a window 44 km by 36 km from 60.15 to
                             59.75 W and 2.92 to 3.25 S, its rivers and lakes where GBIF's records
                             of their fishes, river dolphins and water lilies lie; the Rio Negro
                             coming in from the west, wide above the city, narrowing past it on
                             its north bank to the meeting, the Solimoes coming up to it from the
                             south-south-west, and the Amazon going on east-north-east from it;
                             the terra firme north of them (h), the city's lower ground along the
                             bank (c, its bluffs) and the Ducke reserve's plateau and valleys to
                             the north-east, cut by the igarapes: the Taruma-Acu's drowned valley
                             to the west with the Acara from the reserve's west side, the Mindu
                             and the Quarenta through the city, the Aleixo's inlet, and the
                             Puraquequara's drowned valley to the east with the Ipiranga from the
                             reserve's east side, the igapo along the drowned reaches (a); the
                             terra firme of the land between the rivers (c), Iranduba's, to the
                             south-west; and the floodplain (a) that the rivers come up over in
                             their season: the Janauari's and the Catalao's in the land between,
                             Marchantaria in the Solimoes, Careiro island between the Amazon and
                             the Parana do Careiro and the varzea beyond it, with their lakes in
                             their floating meadows (the seas stand for the rivers at their low
                             water)
  the Serengeti              the Serengeti (SE_AT), an island of its own east of Manaus's and
                             south-east of Cairo's: Seronera and the plains south and south-east
                             of it in miniature, the land squeezed to seven tenths of its size
                             each way; the woodland about Seronera, low (w), the hills north and
                             west of it (h), the black-cotton flats in the valleys' bottoms (f)
                             and Lake Magadi's in its hollow; the Orangi from the east past Banagi
                             into Retima's hippo pool, the Grumeti out of it to the west, the
                             Seronera from the plains past Seronera into the pool, the Mbalageti
                             west past Lake Magadi and Moru, and the streams that join them; the
                             short-grass plains on the volcanic ash and its hardpan, a high plain
                             (e) rising south-east to Naabi Hill; and the kopjes (k), the Masai
                             kopjes by Seronera, Moru's, Simba's, Gol's and Naabi Hill (the seas
                             stand for the land falling away north and west to the Orangi)
  Doñana                     Doñana (DN_AT), an island of its own south-west of the
                             Serengeti's: the Guadalquivir's last marsh and the sands between
                             it and the Atlantic in miniature, at nine tenths of its size each
                             way; the fixed sands, the cotos (s), rising west and north; the mobile
                             dunes behind the south-west beach (u), ridges with their corrales
                             between; the vera along the marsh's edge (w); the marsh's floor
                             (l) that the winter's water comes up over, its lucios (n) and its
                             caños; the lagoons on the sands; the Guadalquivir on the east and a
                             strip of its left bank's marsh beyond it (the seas stand for the
                             land going on east and north)
  Hustai                     Hustai (HU_AT), an island of its own east of Doñana's and south of
                             the Serengeti's: Hustai Nuruu, the forest-steppe's national park,
                             at about its own size; the steppe's rolling hills all over it (h),
                             its granite ridge from the south-west to Khushuut in the north-
                             east, with spurs running north-west from it, all of them broad
                             flanks rising from the hills to their crests (j), whose north-east
                             faces hold its birch woods, and tors on its crest (k); the Tuul's
                             floodplain along the south and east coasts (v), with its oxbows and
                             a marsh, and the streams down the valleys to it and to the north
                             coast (the seas stand for the Tuul on the south and east and for
                             the land going on north and west)
  the Tarim                  the Tarim (TA_AT), an island of its own south of Doñana's: the
                             poplar forest along the Tarim's middle reach by Yuli, on the
                             Taklamakan's northern edge, at about its own size; the river, a
                             node wide, from the sea on the west to the sea on the east, its
                             floodplain either side of it (v), broad on the north and narrow on
                             the south, with its oxbows, a reed marsh by one of them (f) and the
                             channel from it to the river; the desert's plain north of the
                             floodplain (w) with a few patches of sand on it (s); and the
                             Taklamakan's sands south of it (s), rising away from the river, and
                             its dunes' ridges further in (u), north-west to south-east (the seas
                             stand for the river going on west and east and for the desert going
                             on round it)
  Svalbard                   Svalbard (SV_AT), an island of its own east of the Tarim's and south
                             of Hustai's: Adventdalen by Longyearbyen, in the high Arctic's
                             tundra, at about its own size, its valley a little shorter; the
                             flat-topped mountains all over it, their flanks rising from the sea
                             and the valleys to their plateaus (j), the fell-field's;
                             Adventfjorden from the sea on the north; the valley's floor (v), its
                             gravel and its moss tundra, from the fjord's head east to the
                             valley's head, with its wet marshes (f), and its lower slopes, its
                             terraces and fans, along it and along the fjord (h); the delta at
                             the fjord's head (d), its tidal flats, and the lagoon behind it; the
                             side valleys, Longyeardalen, Endalen, Todalen and Bolterdalen on the
                             south and one on the north; and the Adventelva down the floor to the
                             fjord, and the side valleys' streams (the seas stand for Isfjorden
                             on the north and for the land going on round it)
  Tadoba                     Tadoba (TD_AT), an island of its own south of the Tarim's: the
                             Tadoba-Andhari tiger reserve by Chandrapur, the tropical dry
                             forest's, at about its own size; the Chimur hills down the west and
                             the rugged hills across the north (h), the flat tops of their
                             plateaus (p), and the land falling south from them to the gently
                             rolling plain of the south and the middle (w), with the Kolsa
                             range's hills in the east; Tadoba lake in a hollow of the Chimur
                             hills, with a marsh at its head (f) and its stream down to the
                             Andhari, and the lesser lakes, Telia, Jamni and Kolsa; and the
                             Andhari from Khatoda in the north down the middle to the sea on the
                             south, its narrow floodplain (v), and the nallahs coming down to it
                             (the seas stand for the land going on round it: the farmland, the
                             Erai's reservoir on the west and the Wardha's valley on the south)

Run it and the map is written again; --check only says whether the map in the repository is
what the script makes (so a map drawn on by hand since is not written over unawares: carry the
drawing into the script first). --out writes the map somewhere else. Then build the viewer, or
copy the map beside the game and press F5 in the showcase, and `--showcase --list` says where
everything has come to stand.
"""
import math
import sys
from functools import partial
from pathlib import Path

MAP = Path(__file__).resolve().parent / "showcase.txt"

# the map's size, in nodes (a multiple of four each way: whole cells)
W, H = 212, 942
# the fair's ground: x0, y0, x1, y1 (32 by 16 cells)
FAIR = (20, 20, 148, 84)
# the island's body: middle, half-widths, and how ragged its coast is
BODY = dict(cx=104, cy=74, rx=96, ry=66, ragged=0.05)
# the water bay: its straight south coast's row, from x = 12 to BAY_EAST, the sea below it
COAST, BAY_WEST, BAY_EAST = 148, 12, 150
# hills and mountains: middle and half-widths of each, in nodes, and how ragged
MOUNTAINS = dict(cx=178, cy=34, rx=17, ry=13, ragged=0.18)
HILLS = dict(cx=170, cy=70, rx=16, ry=24, ragged=0.15)
# the towns: each a box of `T`; the sea is let in east of Showhaven for its harbour
TOWNS = [("Showhaven", (188, 56, 196, 64)), ("Fairfield", (168, 104, 176, 112))]
HARBOUR = (196, 56, W, 64)
# a lake among the hills: middle, and the squares of its half-widths
LAKE = dict(cx=190, cy=76, rx2=40, ry2=25)
# a river: where it starts, running south to the sea, a step aside every six nodes
RIVER = (156, 34)
# the tideway at the bay's east end: its x, and above it the lake the river runs through (middle,
# and the squares of its half-widths)
TIDEWAY = 134
TIDEWAY_LAKE = dict(cx=134, cy=116, rx2=40, ry2=12)
# an island off the coast (middle, half-widths) and a rock of one node
ISLAND = dict(cx=58, cy=158, rx=7, ry=3)
ROCK = (80, 156)
# the land of biomes: its ground's box, x0, y0, x1, y1 (20 by 8 cells: two rows of five districts
# four cells a side, showcase/biomes.rs), with a beach a node wide round it (no wider: a cell that is
# half beach is land, and would be farmed)
BIOMES = (24, 192, 104, 224)
# Örnsköldsvik: the island's body (middle, half-widths, how ragged its coast); the fjord, a line of
# points from the sea to its head; the river, from its far end to the fjord's head; the lake
# (middle, squares of its half-widths) and the stream from it to the sea; the mire (middle,
# half-widths); the islands off the coast (middle, half-widths); and where its mark stands
ORNSKOLDSVIK = dict(cx=161, cy=197, rx=41, ry=32, ragged=0.12)
FJORD = [(203, 221), (192, 216), (182, 210), (172, 204), (164, 199)]
VALLEY = [(132, 176), (139, 182), (146, 188), (153, 194), (159, 197), (164, 199)]
HC_LAKE = dict(cx=180, cy=180, rx2=36, ry2=9)
HC_STREAM = [(187, 181), (193, 183), (199, 184)]
MIRE = dict(cx=145, cy=176, rx=6, ry=3.5)
SKERRIES = [dict(cx=196, cy=231, rx=4, ry=2), dict(cx=206, cy=213, rx=1.5, ry=1.5)]
HC_MARK = (166, 186)
# its higher hills, the High Coast's (middle, half-widths): one over the cliffs in the south-west,
# as Skuleberget stands, one each side of the fjord, one in the north (220 to 480 m, `m`: well
# under the snow that lies all summer)
HC_HEIGHTS = [dict(cx=137, cy=213, rx=8, ry=6), dict(cx=178, cy=196, rx=9, ry=4), dict(cx=168, cy=216, rx=9, ry=5), dict(cx=160, cy=172, rx=7, ry=4)]
# Coalbrookdale (Lexi, 7 December 2026: "go for Coalbrookdale and Ouro Preto"): the island's body
# (middle, half-widths, how ragged its coast); the Severn, a line of points from the mere it rises in
# (middle, squares of its half-widths) to the sea; where its floodplain ends and its gorge begins
# and ends, by the Severn's points; the fen on the floodplain (middle, half-widths); the dale's
# brook from its head down to the Severn, and the furnace pools beside it (middle, squares of
# half-widths); the Wrekin and Lincoln Hill (middle, half-widths) and Benthall Edge, running
# south-west from the gorge as Wenlock Edge does (a line of points); and where its mark stands
COALBROOKDALE = dict(cx=54, cy=272, rx=38, ry=21, ragged=0.10)
SEVERN = [(29, 268), (37, 270), (45, 271), (53, 272), (59, 274), (65, 275), (71, 278), (76, 281), (80, 284), (80, 300)]
GORGE = (4, 6)
MERE = dict(cx=26, cy=268, rx2=9, ry2=4)
SEVERN_FEN = dict(cx=40, cy=272, rx=5, ry=2)
DALE = [(61, 255), (61, 262), (62, 268), (62, 274)]
FURNACE_POOLS = dict(cx=64, cy=262, rx2=1.5, ry2=1.2)
WREKIN = dict(cx=44, cy=260, rx=6, ry=3)
LINCOLN_HILL = dict(cx=67, cy=270, rx=3, ry=2.5)
BENTHALL_EDGE = [(66, 279), (56, 283), (44, 288)]
CB_MARK = (60, 266)
# Ouro Preto: the island's body; the Serra de Ouro Preto, a line of points along its crest;
# Itacolomi and the ridge in the south-west (middle, half-widths); the river, a line of points from
# its head to the sea, and the streams that come down to it (lines of points, each ending on it); the
# wet hollow at its head (middle, half-widths); and where its mark stands
OURO_PRETO = dict(cx=156, cy=273, rx=38, ry=21, ragged=0.10)
SERRA = [(125, 262), (137, 259), (151, 259), (165, 261), (177, 264)]
ITACOLOMI = dict(cx=168, cy=284, rx=6, ry=4)
SOUTH_RIDGE = dict(cx=133, cy=285, rx=8, ry=3)
FUNIL = [(123, 270), (133, 271), (143, 272), (153, 271), (162, 273), (172, 275), (182, 276), (212, 276)]
OP_STREAMS = [[(153, 263), (153, 267), (153, 271)], [(163, 280), (163, 277), (162, 273)]]
BREJO = dict(cx=129, cy=267, rx=4, ry=2)
OP_MARK = (149, 270)
# Pittsburgh (Lexi, 7 December 2026: "Add Pittsburgh next"): the island's body (middle,
# half-widths, how ragged its coast); the three rivers, each a line of points: the Ohio from the
# Point to the sea, and the Allegheny and the Monongahela from the Point up to where they rise
# (each beyond the island, really: the Allegheny from New York's hills, the Monongahela from West
# Virginia's); the creeks, each a line of points from its head down to the river it joins; where
# the floodplains are, by the rivers' points (`PT_FLATS`: the Ohio's but for its first stretch
# from the Point, under Mount Washington; the Allegheny's all along; the Monongahela's, its south
# bank's from the South Side down, and both banks' at Homestead and Braddock); the marsh on the
# Ohio's floodplain (middle, half-widths); and where its marks stand: the place's, the Point's
# and Mount Washington's
PITTSBURGH = dict(cx=104, cy=342, rx=46, ry=25, ragged=0.10)
OHIO = [(100, 341), (96, 338), (92, 336), (88, 333), (82, 329), (74, 326), (66, 325), (50, 323)]
ALLEGHENY = [(100, 341), (105, 338), (110, 335), (114, 331), (120, 329), (128, 326)]
MONONGAHELA = [(100, 341), (104, 344), (109, 346), (114, 349), (119, 350), (124, 350), (127, 353), (128, 357)]
CHARTIERS = [(84, 353), (87, 347), (90, 341), (92, 337)]
SAW_MILL_RUN = [(95, 352), (96, 346), (97, 341), (97, 340)]
PINE_CREEK = [(112, 323), (113, 327), (114, 330)]
TURTLE_CREEK = [(137, 344), (131, 347), (127, 349), (125, 350)]
OHIO_MARSH = dict(cx=84, cy=328, rx=3, ry=1.4)
PT_MARK, POINT_MARK, MT_WASHINGTON_MARK = (110, 342), (102, 341), (102, 346)
# The Sundarbans (Lexi, 7 December 2026: "go for 2 and 7 from list one"): the island's body
# (middle, half-widths, how ragged its coast: square-shouldered, as a delta's face is); the
# estuaries, each a line of points from the Bay up into the forest, three nodes wide for the first
# `SB_WIDE` points and one above; the khals across between two estuaries, and the blind creeks off
# the estuaries (how far each reaches, by turns) and in from the coast (lines of points); how far
# in the banks reach before an island's basin, from the sea and the estuaries (whose levees are the
# broad ones) and from a creek or a khal (nodes); Sagar Island at the Hooghly's mouth (middle,
# half-widths) and the Muriganga between it and the forest (a line of points); and where the marks
# stand
SUNDARBANS = dict(cx=70, cy=414, rx=42, ry=19, ragged=0.05)
ESTUARIES = [
    [(44, 435), (45, 429), (43, 423), (45, 417), (44, 411), (46, 405), (45, 400)],
    [(62, 435), (61, 429), (63, 423), (62, 417), (64, 411), (63, 405), (65, 400)],
    [(81, 435), (82, 429), (80, 423), (82, 417), (81, 411), (83, 405), (82, 400)],
    [(99, 435), (98, 429), (100, 423), (99, 417), (101, 411), (100, 405), (102, 401)],
]
SB_WIDE = 2
KHALS = [
    [(45, 420), (50, 419), (55, 421), (62, 420)],
    [(63, 427), (68, 426), (73, 428), (81, 427)],
    [(82, 421), (87, 420), (92, 422), (99, 421)],
]
SB_CREEK = [6, 4, 7, 5, 6, 7]
SB_CREEKS = [
    [(53, 435), (53, 431), (55, 428)], [(71, 435), (71, 431), (69, 428)], [(90, 435), (90, 431), (92, 428)],
    [(36, 435), (37, 431), (35, 428)], [(108, 434), (107, 430), (109, 427)],
    [(29, 404), (33, 405), (36, 403)], [(29, 418), (33, 417), (36, 419)],
    [(113, 409), (109, 408), (106, 410)], [(113, 422), (109, 423), (106, 421)],
]
SB_BANKS, SB_CREEK_BANKS = 2, 1
SAGAR = dict(cx=22, cy=429, rx=4.5, ry=6)
MURIGANGA = [(27, 420), (27, 438)]
SB_MARK, SAGAR_MARK = (70, 413), (22, 429)
# Ballarat (Lexi, 7 December 2026: "go for 2 and 7 from list one"): the island's body (middle,
# half-widths, how ragged its coast), the town's middle at Sturt Street and Lydiard Street standing
# at (165, 405); the plain's eastern edge, a line of points from north to south (the basalt west of
# it, the Ordovician hills east: along the Yarrowee through the town, then away west of it, the
# river's lower valley cut in the hills); the Yarrowee, a line of points from its head at Gong Gong
# down to the sea; the creeks, each a line of points ending on it: Gnarr Creek from Lake Wendouree
# (rising in the lake, it leaves it by a node straight below it) and Canadian Creek from the
# Canadian Forest; the lake (middle, squares of its half-widths: some 240 ha) and its reedbeds round
# it, Winter Swamp out on the plain, and the cones (middle, half-widths: Mount Warrenheip 9 km
# east of the town, Mount Buninyong 11 km south-south-east); and where its marks stand
BALLARAT = dict(cx=167, cy=410, rx=34, ry=28, ragged=0.10)
BL_PLAIN = [(166, 370), (166, 403), (167, 404), (167, 408), (166, 412), (160, 417), (154, 425), (151, 450)]
YARROWEE = [(178, 399), (174, 401), (170, 403), (167, 404), (167, 408), (166, 412), (163, 417), (160, 422), (158, 427), (157, 432), (156, 438), (155, 446)]
GNARR_CREEK = [(163, 404), (163, 405), (164, 406), (166, 406), (167, 407)]
CANADIAN_CREEK = [(176, 413), (173, 411), (170, 409), (167, 408)]
WENDOUREE = dict(cx=162, cy=403, rx2=3.6, ry2=3.2)
WENDOUREE_REEDS = dict(cx=162, cy=403, rx=2.6, ry=2.4)
WINTER_SWAMP = dict(cx=154, cy=399, rx=1.6, ry=1.3)
WARRENHEIP = dict(cx=183, cy=407, rx=4, ry=4)
BUNINYONG = dict(cx=175, cy=425, rx=4.5, ry=4)
BL_MARK = (166, 404)
# Cairo (Lexi, 7 December 2026: "and Cairo from the second one"): the island's body (middle,
# half-widths, how ragged its coast), the desert's terraces wherever nothing else is drawn on it
# (the gravel of Abbassia and Heliopolis, the Giza plateau and Saqqara's), the city on the east
# bank about Gezira and Roda and the Delta Barrage beyond the north coast; the Nile, a line of
# points from the sea in the north up the island to the sea in the south, a node wide, so that it
# runs through the island and the island is both its banks (the place's land is reached across it,
# wilds.rs `plan`; beyond the island it goes on south, really, from the Sudan's and Ethiopia's
# hills); its islands, each with the river a node wide either side of it (middle, half-widths:
# Warraq, Gezira and Roda, from the north); the floodplain's edges, a line of points each from
# north to south: the west bank's, wide, to the foot of the Abu Rawash hills, the Giza plateau and
# Saqqara's, and the east bank's, narrow, under the terraces, the Mokattam and the Tura hills; the
# plateaus (middle, half-widths): the Mokattam over the old city, the Tura hills south of it to
# Helwan, and the eastern desert's plateau running on behind them to the east coast; Wadi Degla cut
# through them from its mouth at Maadi (lines of points: its lower reach down to the terraces'
# height, its upper reach the higher desert's); the higher desert west of Giza and Saqqara, and the
# Abu Rawash hills to the north-west (middle, half-widths); Gebel Ahmar, the red hill, on the
# terraces at the Mokattam's north end; the backwater's marsh on the west bank below Warraq; and
# where its mark stands, on the east bank by the old city
CAIRO = dict(cx=104, cy=495, rx=32, ry=36, ragged=0.05)
NILE = [(101, 448), (101, 462), (102, 472), (103, 482), (103, 492), (104, 500), (106, 508), (108, 516), (109, 523), (111, 533), (112, 540)]
NILE_ISLANDS = [dict(cx=101.5, cy=473, rx=1.5, ry=4), dict(cx=103.5, cy=484, rx=1.0, ry=3.5), dict(cx=103, cy=495, rx=0.6, ry=3)]
VALLEY_WEST = [(78, 448), (78, 466), (80, 476), (83, 486), (86, 496), (90, 506), (94, 516), (97, 526), (99, 540)]
VALLEY_EAST = [(113, 448), (113, 468), (112, 476), (110, 486), (109, 496), (111, 506), (113, 516), (114, 526), (115, 540)]
MOKATTAM = dict(cx=118, cy=495, rx=8, ry=11.5)
TURA = dict(cx=122, cy=520, rx=9, ry=15)
EASTERN_PLATEAU = dict(cx=130, cy=505, rx=11, ry=24)
WADI_DEGLA = [(111, 506), (117, 506), (124, 505)]
WADI_DEGLA_UP = [(124, 505), (131, 503), (139, 502)]
WESTERN_DESERT = dict(cx=73, cy=508, rx=6, ry=20)
ABU_RAWASH = dict(cx=74, cy=472, rx=7, ry=11)
GEBEL_AHMAR = dict(cx=117, cy=480, rx=2.5, ry=2)
CAIRO_MARSH = dict(cx=97, cy=469, rx=2.5, ry=1.6)
CA_MARK = (107, 489)
# Manaus (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"): a window of the
# land about the meeting of the waters, 88 by 72 nodes (44 km by 36 km: 60.15 to 59.75 W, 2.92 to
# 3.25 S, a node half a kilometre each way), its corner put down at MA_AT; everything below in the
# window's own nodes, x east and y south from its north-west corner. The rivers and lakes are where
# GBIF's records of their fishes, the two river dolphins and the giant water lily lie (8 December
# 2026: some 2,650 records in the window, among them "Rio Negro, 12.3 km downstream from the
# Taruma-Acu", "Encontro das aguas", "Lago Catalao", "Rio Solimoes, near Vila de Careiro", "Rio
# Amazonas, 11 milhas abaixo do Negro" and "Lago Janauari"), the land where the records of its
# plants and the places they name are (Compensa, the Centro, Educandos, the Ceasa's port, Cacau
# Pirera, the Ducke reserve's streams). The island's body (how ragged its coast: square-shouldered,
# so that its coasts cross the rivers whole); the north bank of the Rio Negro and of the Amazon
# below the meeting, the city's (`MA_NORTH`, points (x, y) from west to east: the Taruma-Acu's
# mouth, Ponta Negra, the bridge's north end at Compensa, the port, Educandos, the Ceasa, the
# Aleixo's inlet, the Puraquequara's mouth), and their south bank (`MA_SOUTH`: Cacau Pirera at the
# bridge's south end, the Costa do Janauari, the Catalao's point at the meeting, then across the
# Solimoes' mouth to Careiro island's north shore), the Negro some 10 km wide above the city, 4 at
# the bridge and 3 at the port; how far in from the north bank the terra firme's lower ground
# reaches (`MA_LOW`, the city's bluffs); the Solimoes between its west and east banks (`SOLIMOES`,
# points (y, west, east) from the meeting south), Marchantaria in it, and the Parana do Careiro off
# it to the east, south of Careiro island (points (x, y, half-width)); where the land between the
# rivers' terra firme, Iranduba's, gives way to the floodplain (`MA_UPLAND`, points (y, x)); the
# igarapes, each a line of points from its head down, the drowned ones' water (`*_RIA`, points (x,
# y, half-width), the igapo a node beyond it either side) and their streams above it: the
# Taruma-Acu, and the Acara from the Ducke reserve's west side into it; the Mindu and the Quarenta
# through the city, the floodplain's at their mouths (their last `MA_MOUTHS` points); the Aleixo's
# inlet; the Puraquequara, and the Ipiranga from the reserve's east side into it; the floodplain's
# lakes (middle, squares of half-widths), each in its floating meadows (nodes round it): the
# Catalao at the meeting, the Janauari in the land between, the Rei on Careiro; and where the marks
# stand
MA_AT = (8, 560)
MA = dict(w=88, h=72, ragged=0.04)
MA_NORTH = [(-6, 28), (3, 28), (6, 29), (9, 31), (12, 33.5), (15, 38), (18, 41), (22, 44.5), (26, 46.5), (30, 48), (38, 48.5), (46, 47), (50, 45),
            (54, 43), (58, 41), (64, 39.5), (70, 37.5), (80, 34), (94, 30)]
MA_SOUTH = [(-6, 46), (0, 47), (6, 49.5), (12, 50.5), (17, 51), (24, 52.5), (30, 53.5), (38, 54.5), (45, 54), (50, 52.5), (52, 51), (57, 50.5),
            (62, 49.5), (70, 46.5), (80, 42.5), (94, 38.5)]
MA_LOW = 4
SOLIMOES = [(48, 53, 58), (52, 52.5, 57.5), (56, 50.5, 55.5), (60, 48.5, 53.5), (64, 45.5, 51.5), (68, 43, 50.5), (72, 41.5, 50), (78, 41, 50)]
MARCHANTARIA = dict(cx=46, cy=68.5, rx=1.4, ry=2.5)
PARANA_DO_CAREIRO = [(51, 64, 0.8), (56, 65, 0.8), (62, 65.5, 0.8), (70, 66, 0.8), (80, 65, 0.8), (94, 64, 0.8)]
MA_UPLAND = [(46, 21), (60, 19), (78, 18)]
TARUMA, TARUMA_RIA = [(11, 4), (10, 10), (9, 16)], [(9, 16, 0.6), (7, 23, 0.9), (6, 29, 1.3)]
ACARA = [(45, 5), (39, 7), (32, 8), (26, 10), (20, 12), (15, 12), (10, 11)]
MINDU = [(44, 22), (40, 26), (35, 31), (30, 37), (26, 42), (24, 46)]
QUARENTA = [(44, 33), (40, 38), (35, 43), (31, 48)]
ALEIXO, ALEIXO_RIA = [(49, 34), (50, 39)], [(50, 39, 0.5), (51, 44, 0.8)]
PURAQUEQUARA, PURAQUEQUARA_RIA = [(72, 4), (70, 12), (68, 20)], [(68, 20, 0.6), (67, 28, 1.0), (68, 34, 1.2), (69, 38.5, 1.3)]
IPIRANGA = [(50, 20), (54, 16), (58, 13), (63, 13), (67, 11), (70, 12)]
MA_MOUTHS = 2
CATALAO = dict(cx=47.5, cy=55.5, rx2=2.5, ry2=1.0)
JANAUARI = dict(cx=29, cy=65, rx2=20, ry2=5)
LAGO_DO_REI = dict(cx=65, cy=57, rx2=20, ry2=3)
MA_MEADOWS = 1
MA_MARK, MEETING_MARK, DUCKE_MARK, CAREIRO_MARK = (27, 45), (51, 53), (48, 10), (73, 55)

# the Serengeti (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"):
# Seronera and the plains south and south-east of it in miniature, 76 by 92 nodes (38 km by 46
# km), the land about it squeezed to seven tenths of its size each way and its far east, the Gol
# kopjes', brought in to the island's east coast; its corner put down at SE_AT, and everything below
# in the window's own nodes, x east and y south from its north-west corner. Where each thing
# stands is where GBIF's records name it (8 December 2026: the herbarium sheets' and the
# observers' "Seronera", "Retima Hippo Pool, Orangi River", "Banagi", "NW escarpment of Nyaraswiga
# plateau", "Makoma Hill", "Pools of Masai Kopjes", "NW side of Lake Magadi", "Moru Kopjes",
# "biggest of Simba kopjes", "Gol Kopjes", "Naabi Hill"), from Seronera, 1,516 m up: the ground
# falls north and west to the Orangi at some 1,350 m, which the island's sea stands for (the sea
# given the Seronera valley's floor's 1,500 m, the place's `base` in living.toml: the island's
# heights are squeezed with its land), and rises south-east across the plains to 1,650 m and more
# by Naabi Hill. The island's body (how ragged its
# coast); where the high plain begins (`SE_PLAIN`, a line from its south-west end to its north-east
# one, the plain to the south-east of it, and how far that edge wanders, in nodes): the short-grass
# plains on the volcanic ash and its hardpan, which rise from the Simba kopjes to Naabi Hill (`e`
# on the map); the hills, a nest of them north and west of Seronera, wooded (Nyaraswiga, Banagi's
# north of the Orangi, Makoma, and the ridges toward the Western Corridor); the black-cotton flats
# in the valleys' bottoms north and west of Seronera and down the Mbalageti, where the whistling
# thorn grows, and Lake Magadi's in its hollow; Lake Magadi and Retima's pool (middle, squares of
# half-widths); the rivers, each a line of points from its head down, all on the low ground: the
# Orangi from the east past Banagi into Retima's pool, the Grumeti out of it to the west, the
# Seronera from the plains past Seronera into the pool from the south, the Mbalageti from the
# plains' edge below the Simba kopjes west past Lake Magadi and Moru, the streams that join them,
# and a stream of the woodland's to the west coast (the drainage lines that cut the woodland north
# and west of Seronera, and keep its thickets); the kopjes, granite tors standing out of the plains
# (`k` on the map): the Masai kopjes by Seronera, Moru's, the biggest, at the plains' edge, Simba's
# on the road south, Gol's out on the short grass, Naabi Hill, and a tor or two on the hills; and
# where the marks stand
SE_AT = (124, 548)
SE = dict(w=76, h=92, ragged=0.04)
SE_PLAIN, SE_PLAIN_RAGGED = [(18, 92), (76, 43)], 1.0
SE_HILLS = [dict(cx=27, cy=19, rx=4, ry=3), dict(cx=52, cy=4, rx=7, ry=2.5), dict(cx=14, cy=38, rx=3, ry=3), dict(cx=4, cy=22, rx=2.5, ry=5),
            dict(cx=18, cy=52, rx=4, ry=2), dict(cx=70, cy=26, rx=3, ry=4)]
BLACK_COTTON = [dict(cx=12, cy=27, rx=3.5, ry=5), dict(cx=9, cy=37, rx=3, ry=3), dict(cx=25, cy=27, rx=4.5, ry=2.5), dict(cx=14, cy=63, rx=5, ry=2.5),
                dict(cx=7, cy=51, rx=4.5, ry=3.5), dict(cx=24, cy=47, rx=3, ry=2.5), dict(cx=50, cy=22, rx=3, ry=2), dict(cx=18, cy=15, rx=3, ry=2.5),
                dict(cx=58, cy=18, rx=4, ry=2), dict(cx=21, cy=57, rx=2.5, ry=3)]
MAGADI_FLATS, MAGADI = dict(cx=38, cy=64, rx=4.5, ry=2.8), dict(cx=38, cy=64, rx2=6, ry2=2)
RETIMA = dict(cx=32, cy=12, rx2=1.5, ry2=0.6)
ORANGI = [(68, 18), (62, 15), (56, 13), (50, 11), (44, 10), (38, 12), (33, 12)]
GRUMETI = [(31, 12), (26, 12), (20, 9), (14, 8), (8, 6), (-3, 6)]
SERONERA = [(58, 52), (52, 47), (47, 42), (43, 37), (40, 33), (39, 28), (40, 22), (37, 18), (34, 16), (32, 15), (32, 12)]
MBALAGETI = [(44, 67), (42, 69), (36, 68), (28, 67), (20, 66), (12, 66), (5, 65), (-3, 65)]
SE_STREAMS = [[(16, 30), (22, 27), (28, 25), (34, 24), (39, 24)], [(36, 58), (38, 50), (40, 44), (41, 38), (42, 36)],
              [(66, 38), (64, 30), (60, 22), (56, 16), (54, 13)], [(8, 40), (10, 30), (13, 22), (16, 14), (18, 9)],
              [(23, 84), (26, 76), (28, 70), (28, 67)], [(74, 8), (68, 11), (63, 14)], [(4, 14), (9, 12), (14, 9)],
              [(54, 34), (52, 26), (49, 18), (47, 11)], [(24, 50), (22, 56), (20, 62), (20, 66)]]
SE_WEST = [(16, 46), (10, 50), (4, 52), (-3, 52)]
KOPJES = [[(44, 44), (45, 45), (43, 46)], [(31, 74), (32, 73), (34, 75), (30, 77), (33, 78), (35, 72), (29, 75)],
          [(52, 69), (53, 70), (54, 68)], [(68, 72), (70, 71), (72, 73), (69, 75), (73, 70)],
          [(61, 85), (62, 85), (61, 86), (62, 86), (63, 86), (62, 87), (60, 86)], [(26, 18), (51, 3)]]
SE_MARK, RETIMA_MARK, MAGADI_MARK, MORU_MARK, NAABI_MARK = (37, 32), (32, 11), (43, 64), (36, 75), (64, 86)

# Doñana (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"): the
# Guadalquivir's last marsh and the sands between it and the Atlantic in miniature, the land from
# 6.60 to 6.10 W and from Punta de Malandar, 36.805 N, to 37.27 N at nine tenths of its size each
# way, 90 by 94 nodes; its corner put down at DN_AT, and everything below in the window's own
# nodes, x east and y south from its north-west corner, two to the miniature's kilometre. Where
# each thing stands is where GBIF's records name it (8 December 2026: the ends of the EBD's beach
# census at Matalascañas, Torre Carbonero, Torre Zalabar and Punta de Malandar, "Laguna de Santa
# Olalla", "Laguna del Sopetón", "Laguna del Hondón", "Lucio del Rey", "Lucio de Marilópez",
# "Caño Travieso, Leo Biaggi", "Caño Guadiamar, Muro de la FAO", "Arroyo del Partido"); the vera
# and the marsh's northern edge are drawn by hand between them. The beach (`DN_COAST`, a line of
# points from the west coast past Matalascañas, Torre Carbonero and Torre Zalabar to Punta de
# Malandar), facing south-west; the mobile dunes behind it (`DN_DUNES`, from and to where along
# the beach, by x: Matalascañas to past Torre Zalabar, where Cerro del Trigo reaches the marsh),
# ridges along it a node wide with their corrales between, out to `DN_DUNE_DEPTH` nodes from it;
# the fixed sands everywhere else on the Doñana bank (`s`), the cotos, with their pines and
# scrub, rising west and north away from the low ground; the vera, the sands' foot at the
# marsh's edge, a band `DN_VERA_WIDTH` nodes wide (`DN_VERA`, a line of points from El Rocío
# south past Martinazo, the Palacio, the Hondón and Marismillas to the river's mouth, the marsh
# east of it; `DN_MARSH_NORTH`, a line of points from El Rocío east to the river, the marsh south
# of it), with its pools behind it; the marsh (`l`), its lucios (`n`, the basins where its water
# stands longest; middle and half-widths) and its caños (lines of points, each from its head
# down): the Caño Guadiamar to the river by Rompido Grande, the Caño Travieso into it, and the
# Madre de las Marismas into it from El Rocío, where La Rocina comes in from the west and El
# Partido from the north; the Guadiamar from the north coast past Entremuros to the river; the
# lagoons on the sands and the vera's pools (middle, squares of half-widths): Santa Olalla and
# Dulce, Sopetón, the Hondón, El Acebuche, Mimbrales and Pajosas, Martinazo's and Marismillas';
# the Guadalquivir (`DN_RIVER`, points (x, y, width) of its west bank from its mouth up to the
# north coast), and beyond it a strip of the left bank's marsh (`DN_LEFT_BANK` nodes wide: the
# Lebrija and Trebujena marshes as they were before they were drained), so that it reads as the
# river it is (the seas beyond stand for the land going on east and north); and where the marks
# stand
DN_AT = (8, 650)
DN = dict(w=90, h=94, ragged=0.04)
DN_COAST = [(-4, 49), (0, 51), (11, 58), (21, 68), (27, 79), (40, 93), (41, 97)]
DN_DUNES, DN_DUNE_DEPTH = (11, 30), 7.5
DN_VERA = [(18, 28), (26, 48), (26, 56), (29, 67), (34, 76), (38, 84), (46, 90)]
DN_VERA_WIDTH = 2
DN_MARSH_NORTH = [(18, 28), (32, 30), (40, 22), (48, 16), (80, 10), (95, 9)]
DN_RIVER = [(42, 97, 4.0), (42, 93, 4.0), (51, 74, 2.5), (60, 54, 2.0), (80, 10, 2.0), (85, -3, 2.0)]
DN_LEFT_BANK = 3
LUCIOS = [dict(cx=40.5, cy=70, rx=2.5, ry=1.5), dict(cx=35, cy=71, rx=1.8, ry=1.2), dict(cx=38, cy=77, rx=2, ry=1.3),
          dict(cx=43, cy=48, rx=2.2, ry=1.4), dict(cx=50, cy=53, rx=1.6, ry=1.2), dict(cx=56.5, cy=54, rx=1.4, ry=1.2), dict(cx=41, cy=40, rx=1.6, ry=1.2)]
CANO_GUADIAMAR = [(45, 30), (39, 32), (34, 39), (38, 50), (42, 73), (39, 82), (44, 86), (48, 86)]
CANO_TRAVIESO = [(50, 40), (47, 48), (44, 55), (41, 59)]
MADRE = [(18, 28), (24, 32), (29, 35), (34, 39)]
ROCINA = [(3, 20), (9, 22), (14, 24), (18, 28)]
PARTIDO = [(22, 3), (21, 10), (20, 17), (19, 23), (18, 27)]
GUADIAMAR = [(43, 3), (46, 10), (50, 18), (55, 28), (57, 34), (60, 40), (65, 44)]
DN_LAGOONS = [dict(cx=19, cy=58, rx2=3, ry2=1.5), dict(cx=16.5, cy=59.5, rx2=1.2, ry2=1.2), dict(cx=24, cy=62, rx2=1.5, ry2=1.5),
              dict(cx=26, cy=67, rx2=1.5, ry2=1.2), dict(cx=6, cy=44, rx2=1.5, ry2=1.5), dict(cx=15, cy=35, rx2=1.5, ry2=1.5),
              dict(cx=18, cy=38, rx2=1.2, ry2=1.2), dict(cx=23, cy=48, rx2=1.5, ry2=1.5), dict(cx=35, cy=82, rx2=1.5, ry2=1.2)]
DN_MARK, ROCIO_MARK, ANSARES_MARK, REY_MARK, OLALLA_MARK = (25, 56), (18, 30), (26, 70), (40, 70), (20, 60)

# Hustai (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"): Hustai Nuruu,
# the national park on the forest-steppe's southern edge some 100 km west-south-west of
# Ulaanbaatar, 88 by 76 nodes (44 km by 38 km, about the park's own size: 506 km² within its bounds,
# and the steppe going on round it); its corner put down at HU_AT, and everything below in the
# window's own nodes, x east and y south from its north-west corner. Where each thing stands is
# where the park's papers and GBIF's records name it (8 December 2026: the West forest's and the
# East forest's birch on the north- and east-facing slopes, Verhoeven and others 2018; the takhi's
# harems in the valleys of the park's middle and south; the research camp in the south by the
# Tuul), the rest drawn by hand between them. The island's body (how ragged its coast), the steppe
# all over it, rolling hills (`h`) from the Tuul's valley floor, about 1,180 m, the island's sea and
# the place's `base` in living.toml, to some 1,400 m; the granite ridge (`HU_RIDGE`, a line of
# points from its south-west end to its north-east one, `HU_RIDGE_WIDTH` nodes either side of it),
# Hustai Nuruu, running south-west to north-east across the park's north and middle to Khushuut, its
# highest, 1,842 m (`KHUSHUUT`, middle and half-widths), and its spurs running north-west from it
# (`HU_SPURS`, each a line of points from the ridge down, as broad as it), all of them a
# mountain's flanks (`j`, showcase.rs `FLANK`), rising from the hills the whole way to their crests
# so that their faces are kilometres broad, whose north-east faces over some 1,500 m hold the birch
# woods (sites.rs `shade_of`), each spur's a grove a kilometre or so deep: the island's heights are
# squeezed to some two thirds of the land's, its crests up to 440 m over its sea, and the place's
# `shaded` heights with them; the granite's tors on the crest (`k`); the Tuul's floodplain, the land within
# `HU_TUUL_WIDTH` nodes of the coast on the south and the east (south-east of the line from the
# island's north-east corner to its south-west one), with its oxbows (middle, squares of
# half-widths) and a marsh among its willows (middle, half-widths); and the streams down the
# valleys to it, each a line of points from its head down with its valley's floor, low and level,
# `HU_VALLEY` nodes either side of it (the Khustai stream past the research camp, the Turgen from
# the ridge's east end, and a stream of the north side's to the north coast); and where the marks
# stand. Left out: the Moltsog Els dunes south of the camp, a few km² of the wind's sand by the Tuul
HU_AT = (112, 656)
HU = dict(w=88, h=76, ragged=0.05)
HU_RIDGE = [(6, 52), (16, 46), (26, 41), (38, 36), (50, 29), (60, 22), (68, 16), (74, 12)]
HU_RIDGE_WIDTH = 3
KHUSHUUT = dict(cx=62, cy=19, rx=10, ry=7)
HU_SPURS = [[(18, 45), (12, 38), (8, 32)], [(34, 38), (27, 30), (23, 23)], [(50, 29), (44, 21), (41, 14)]]
HU_TORS = [(14, 47), (27, 41), (38, 36), (52, 28), (64, 18), (65, 17), (70, 14), (27, 30)]
HU_TUUL_WIDTH = 4
HU_OXBOWS = [dict(cx=44, cy=73, rx2=4, ry2=0.7), dict(cx=84, cy=58, rx2=0.7, ry2=3), dict(cx=62, cy=72, rx2=2.5, ry2=0.7)]
HU_MARSH = dict(cx=24, cy=73, rx=3.5, ry=1.6)
HU_VALLEY = 1
KHUSTAI = [(34, 40), (34, 48), (36, 56), (38, 62), (38, 68), (37, 74), (37, 80)]
TURGEN = [(70, 22), (72, 30), (74, 38), (76, 44), (82, 47), (92, 49)]
HU_NORTH = [(40, 32), (36, 24), (36, 14), (38, 6), (39, -3)]
HU_STREAMS = (KHUSTAI, TURGEN, HU_NORTH)
HU_MARK, KHUSHUUT_MARK, TUUL_MARK, WEST_FOREST_MARK = (40, 52), (64, 17), (54, 72), (13, 37)

# The Tarim (the cold desert's, the first of the globe's biomes after Lexi's four without a real
# place of its own): the poplar forest along the Tarim's middle reach by Yuli, on the Taklamakan's
# northern edge, 96 by 72 nodes (48 km by 36 km); its corner put down at TA_AT, and everything below
# in the window's own nodes, x east and y south from its north-west corner. Where each thing stands
# is where the river's papers and GBIF's records put it (9 December 2026: the desert poplar's,
# the saltcedar's and the licorice's records along the river and within a few kilometres of it,
# the saxaul's, the calligonum's and the nitre bush's off it on the sand), the rest drawn by hand
# between them. The island's body (how ragged its coast); the river (`TA_RIVER`, a line of points
# from the sea on the west to the sea on the east, a node wide and each node of it touching the
# next along a side, so that the water runs on through the island and its land is reached across
# it, wilds.rs `plan`; the island's sea stands for the river at Yuli, about 880 m, the place's
# `base` in living.toml), its bends drawn where it turns some kilometres one way and the next;
# its floodplain either side of it (`v`), which its summer flood and the water under it keep, the
# poplars' (`TA_FLOODPLAIN`: nodes north of the river and south of it, and how ragged its edges,
# in nodes), broad on the north, where the river has wandered over the plain these thousand years
# and left its old channels, and narrow on the south, where the desert's sand comes down to the
# bank; its oxbows (middle, squares of half-widths), a reed marsh about the western one (middle,
# half-widths) and the channel from that oxbow through the marsh to the river, a line of points
# from the oxbow down; the
# desert's plain north of the floodplain beyond the flood's reach (`w`, as level, but dry), the
# saltcedar's, the camelthorn's and the nitre bush's, and the patches of sand on it, blown up into
# low hills (`s`, middle, half-widths); the Taklamakan's sands south of the floodplain (`s`), rising
# away from the river, and the ridges of its dunes (`u`) from `TA_DUNES` nodes into them on, a
# node or two wide and `TA_DUNES[1]` nodes from one to the next along the river, running north-west
# to south-east across the north-east wind, as the eastern Taklamakan's do, winding a little and
# broken here and there; and where the marks
# stand. Left out: the dead poplars where the water under the land has sunk, downstream of Yuli,
# and the Konqi river to the north
TA_AT = (8, 758)
TA = dict(w=96, h=72, ragged=0.05)
TA_RIVER = [(-5, 31), (4, 29), (10, 31), (15, 35), (21, 37), (27, 34), (32, 30), (38, 31), (43, 35), (49, 39), (55, 38), (60, 34),
            (66, 31), (72, 33), (77, 37), (83, 40), (89, 38), (95, 35), (101, 35)]
TA_FLOODPLAIN = (12, 4, 2.0)
TA_OXBOWS = [dict(cx=22, cy=30, rx2=4, ry2=0.7), dict(cx=63, cy=26, rx2=3, ry2=0.7), dict(cx=86, cy=34, rx2=0.7, ry2=2.5)]
TA_MARSH = dict(cx=24, cy=31.5, rx=4.5, ry=2)
TA_CHANNEL = [(24, 30), (25, 32), (25, 34)]
TA_NORTH_SANDS = [dict(cx=32, cy=9, rx=7, ry=4), dict(cx=72, cy=12, rx=9, ry=4)]
TA_DUNES = (7, 4)
TA_MARK, TAKLAMAKAN_MARK, OXBOW_MARK, EDGE_MARK = (40, 27), (50, 60), (62, 27), (52, 14)

# Svalbard (the tundra's, the second of the globe's biomes after Lexi's four to get a real place of
# its own): Adventdalen by Longyearbyen, at 78° N on Spitsbergen, 84 by 74 nodes (42 km by 37 km);
# its corner put down at SV_AT, and everything below in the window's own nodes, x east and y south
# from its north-west corner. Where each thing stands is where the papers put it (Adventfjorden
# some 7 km long and 4 km wide; the valley some 30 km from the fjord to its head, its floor two to
# four kilometres wide; Endalen some 4 km east of the town, Todalen some 3 km west of Bolterdalen,
# and Bolterdalen some 8 km long), the rest drawn by hand between them. The island's body, all of
# it a mountain's flanks (`j`) to begin with: the flat-topped mountains of level-bedded sandstone
# and shale, their flanks rising from the sea and the valleys to their plateaus (the real ones 450
# to 1,050 m, these 380 to 470: showcase.rs `FLANK`), the fell-field's; Adventfjorden cut into it
# from the sea on the north (`SV_FJORD`, a line of points to its head, and how many nodes either
# side of each point on to the next it is); the valley's floor (`SV_FLOOR`, a line of points from
# the fjord's head up to the valley's head, and how many nodes either side of each), low and
# level, the braided river's gravel and the moss tundra's, and its lower slopes, its terraces and
# its fans either side of the floor and of the fjord (`h`, `SV_SLOPES` nodes further); the delta at
# the fjord's head (`d`, middle, half-widths), its tidal flats a metre or two over the tides, and
# the lagoon behind it (middle, squares of half-widths); the side valleys, Longyeardalen, Endalen,
# Todalen and Bolterdalen on the south and one on the north, each a line of points from its head
# down, cut into the mountains `SV_SIDE` nodes either side of it; the wet marshes on the valley's
# floor (middle, half-widths); the Adventelva from the valley's head down the floor and over the
# delta to the fjord, and the side valleys' streams down to it, or Longyeardalen's to the fjord;
# and where the marks stand. Left out: the glaciers at the side valleys' heads (Longyearbreen,
# Larsbreen, Scott Turnerbreen), the town and its airport, the river's braids over its gravel (a
# channel here), the pingos on the valley's floor and the ice-wedge polygons on its terraces
SV_AT = (116, 744)
SV = dict(w=84, h=74, ragged=0.05)
SV_FJORD = [(14, -4, 3), (17, 4, 3), (21, 10, 2), (24, 15, 1), (26, 18, 1)]
SV_FLOOR = [(26, 19, 3), (36, 22, 3), (46, 25, 3), (56, 28, 2), (64, 30, 2), (70, 32, 1)]
SV_SLOPES = 3
SV_DELTA = dict(cx=29, cy=19, rx=4.5, ry=3)
SV_LAGOON = dict(cx=32, cy=17, rx2=1.5, ry2=0.5)
SV_MARSHES = [dict(cx=37, cy=23.5, rx=5.5, ry=2), dict(cx=50, cy=27, rx=4.5, ry=1.8), dict(cx=61, cy=30, rx=3.5, ry=1.4)]
SV_SIDE = 1
LONGYEARDALEN = [(20, 32), (21, 26), (23, 20), (23, 17)]
ENDALEN = [(32, 34), (31, 28), (31, 21)]
TODALEN = [(39, 38), (39, 31), (40, 23)]
BOLTERDALEN = [(46, 42), (45, 34), (45, 25)]
SV_NORTH = [(55, 9), (54, 17), (53, 27)]
SV_STREAMS = (LONGYEARDALEN, ENDALEN, TODALEN, BOLTERDALEN, SV_NORTH)
SV_RIVER = [(71, 32), (64, 30), (56, 28), (46, 25), (36, 22), (30, 20), (26, 18)]
SV_MARK, DELTA_MARK, PLATABERGET_MARK, ENDALEN_MARK, HIORTHFJELLET_MARK = (42, 26), (29, 21), (8, 18), (33, 30), (32, 7)

# Tadoba (the tropical dry forest's, the third of the globe's biomes after Lexi's four to get a
# real place of its own): the Tadoba-Andhari tiger reserve by Chandrapur, in Maharashtra's
# Vidarbha, 96 by 84 nodes (48 km by 42 km, the reserve's core 625 km² and the whole of it with
# its buffer 1,727 km²); its corner put down at TD_AT, and everything below in the window's own
# nodes, x east and y south from its north-west corner. What the papers say of it: the Chimur
# hills, running north and south down its west some 32 km, 8 to 10 km wide, and rugged
# highlands, rocky ridges and plateaus across its north; the land falling from north to south,
# the hills giving way to gently rolling plains in the south; the Andhari rising from a nallah by
# Khatoda in the north and wandering south through the middle's valleys; Tadoba lake, some 1.2
# km², in a hollow of the Chimur hills in the south-west of the national park; the lesser lakes,
# Telia by Moharli in the south-west, Jamni and Kolsa in the east; its heights 200 to 400 m (the
# showcase's hills 45 to 135 m and its plateaus 120 to 170 m over the island's sea, which stands
# for 200 m: living.toml's `base`). Where each thing stands is drawn by hand from that. The
# island's body, all of it the plain to begin with (`w`, the forest's lowland); the hills over the north and the west,
# their edge (`TD_NORTH_HILLS`, how far south they come at each of a line of points west to east;
# `TD_WEST_HILLS`, how far east at each of a line of points north to south), ragged; the Kolsa
# range's hills in the east (middle, half-widths); the plateaus on the hills, flat-topped (middle,
# half-widths); the rocky ridges along the hills (`j`, a mountain's flanks, rising steeply from
# the hills to their crests, a line of points and how many nodes either side); the Andhari's valley through the northern hills (`TD_VALLEY` nodes either side of
# the river), and its floodplain below them (`TD_FLOODPLAIN` either side, from `TD_PLAIN_FROM`
# down the river); the hollow in the Chimur hills (middle, half-widths), Tadoba lake in it and the
# marsh at its head (middle, squares of half-widths, and half-widths); the lesser lakes; the
# Andhari from its head to the sea, the stream from Tadoba lake down to it and the nallahs down to
# it; and where the marks stand. Left out: the meadows where villages were moved out (the
# people's, which the showcase does not keep), the roads and the waterholes, the Erai's
# reservoir to the west and the coal mines in the buffer to the south and the west
TD_AT = (8, 844)
TD = dict(w=96, h=84, ragged=0.05)
TD_NORTH_HILLS = [(-4, 26), (20, 24), (34, 20), (44, 16), (60, 20), (74, 22), (90, 16), (100, 14)]
TD_WEST_HILLS = [(-4, 22), (20, 22), (40, 20), (56, 18), (68, 12), (78, 6), (88, 0)]
TD_EDGE_RAGGED = 3.0
TD_KOLSA_HILLS = [dict(cx=80, cy=46, rx=9, ry=11), dict(cx=70, cy=66, rx=6, ry=5)]
TD_PLATEAUS = [dict(cx=34, cy=8, rx=7, ry=4), dict(cx=70, cy=10, rx=8, ry=4), dict(cx=8, cy=46, rx=3.5, ry=8), dict(cx=82, cy=42, rx=3.5, ry=4)]
TD_RIDGES = [([(9, 6), (10, 14), (9, 24)], 1), ([(4, 54), (6, 64), (8, 72)], 1), ([(18, 10), (26, 16)], 0), ([(42, 2), (44, 12)], 0),
             ([(56, 4), (60, 13), (64, 17)], 1), ([(80, 3), (86, 11), (93, 13)], 1), ([(73, 37), (77, 45), (82, 52)], 0),
             ([(16, 50), (14, 61), (13, 70)], 0), ([(24, 2), (30, 8)], 1), ([(66, 62), (72, 67), (76, 71)], 1), ([(86, 34), (90, 43)], 0),
             ([(2, 32), (3, 40)], 0), ([(48, 20), (44, 22)], 0), ([(74, 20), (82, 19), (90, 22)], 0)]
TD_HOLLOW = dict(cx=17, cy=36, rx=5.5, ry=4.5)
TD_LAKE = dict(cx=16, cy=37, rx2=2.6, ry2=1.2)
TD_MARSH = dict(cx=19.5, cy=34.5, rx=2.2, ry=1.4)
TD_LAKES = [dict(cx=30, cy=64, rx2=1.4, ry2=0.8), dict(cx=62, cy=30, rx2=1.2, ry2=0.8), dict(cx=72, cy=56, rx2=1.4, ry2=0.9)]
TD_ANDHARI = [(49, 3), (48, 11), (51, 19), (49, 27), (52, 35), (50, 43), (53, 51), (51, 59), (54, 67), (53, 75), (54, 82), (54, 90)]
TD_VALLEY, TD_FLOODPLAIN, TD_PLAIN_FROM = 2, 1, 4
TD_STREAM = [(17, 37), (24, 40), (31, 43), (38, 45), (44, 46), (51, 47)]
TD_NALLAHS = [[(30, 16), (37, 22), (43, 27), (50, 30)], [(84, 30), (74, 36), (64, 40), (51, 41)], [(76, 72), (66, 72), (59, 70), (54, 70)]]
TD_MARK, TADOBA_LAKE_MARK, CHIMUR_MARK, ANDHARI_MARK, KOLSA_MARK = (40, 56), (14, 38), (9, 46), (54, 60), (74, 55)

# the names of the water bay's places, by the marks they stand at on the map: the digits, and
# then capital letters the legend has no use for (not T or D), and once those ran out (Lexi, 8
# December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia") capitals of any alphabet, Á, Ñ
# or Ö as well as A, N or O
NAMES = [
    ("1", "The L-bend"),
    ("2", "A creek's end at a bend"),
    ("3", "Up a square and down again"),
    ("4", "Up, along and down"),
    ("5", "A slanting creek"),
    ("6", "A strait between two waters"),
    ("7", "Cliffs"),
    ("8", "A flat beach"),
    ("9", "A river's mouth"),
    ("A", "Water meeting at a corner"),
    ("B", "A creek two nodes wide"),
    ("C", "A tideway, with saltmarsh at its mouth"),
    ("E", "A river through a lake, with an island"),
    ("F", "A stream joining a river"),
    ("G", "Fen along a river"),
    ("H", "A lagoon behind a beach"),
    ("I", "An island off the coast"),
    ("J", "A rock: an island of one node"),
    # (a place of the catalogue of living things: its island grows that place's plants)
    ("K", "Örnsköldsvik"),
    ("L", "Coalbrookdale"),
    ("P", "Ouro Preto"),
    ("V", "Pittsburgh"),
    ("W", "Sundarbans"),
    ("Z", "Ballarat"),
    ("O", "Cairo"),
    ("Á", "Manaus"),
    ("Ú", "Serengeti"),
    ("Ñ", "Doñana"),
    ("Ç", "Hustai"),
    ("Ý", "Tarim"),
    ("Ø", "Svalbard"),
    ("À", "Tadoba"),
    # (and places on their islands)
    ("Q", "The Wrekin"),
    ("R", "The Severn's gorge"),
    ("S", "Itacolomi"),
    ("U", "The Serra de Ouro Preto"),
    ("X", "The Point"),
    ("Y", "Mount Washington"),
    ("M", "Sagar Island"),
    ("N", "Mount Buninyong"),
    ("É", "The meeting of the waters"),
    ("Í", "The Ducke reserve"),
    ("Ó", "Careiro"),
    ("Ü", "Retima hippo pool"),
    ("Ö", "Lake Magadi"),
    ("Ä", "The Moru kopjes"),
    ("Å", "Naabi Hill"),
    ("È", "El Rocío"),
    ("Ò", "Cerro de los Ánsares"),
    ("Ù", "Lucio del Rey"),
    ("Ì", "Laguna de Santa Olalla"),
    ("Ê", "Khushuut"),
    ("Ô", "The Tuul"),
    ("Û", "The West forest"),
    ("Â", "The Taklamakan"),
    ("Î", "An oxbow lake"),
    ("Ë", "The desert's edge"),
    ("Æ", "The Adventelva's delta"),
    ("Õ", "Platåberget"),
    ("Ï", "Endalen"),
    ("Ã", "Hiorthfjellet"),
    ("Ð", "Tadoba lake"),
    ("Þ", "The Chimur hills"),
    ("Ā", "The Andhari"),
    ("Ē", "Kolsa"),
]

HEADER = """# The showcase island's map (crates/isostate-viewer/assets/showcase.txt).
#
# One character to a node of the simulation's grid: 500 m, four to a cell.
# A copy named showcase.txt beside the game (or in the folder it is started
# from) is read in this one's place, so a pattern can be drawn and seen
# without building the game again: F5 in the showcase reads it again.
# This one is made by showcase_map.py beside it, where each part is set;
# `isostate-viewer --showcase --list` says where everything stands.
#
#   o sea              x lowland           w wood
#   b low flat shore   c cliff             h hills
#   d delta: low land a metre or two over the tides
#   v a river's floodplain, low and level, a few metres over the river
#   a a river's floodplain that its waters come up over in their season,
#     two to nine metres over their low water
#   m mountains        ~ lake              r river (to the sea or a lake)
#   j a mountain's flanks: rising evenly from their foot, the hills round
#     them, some 70 m to the node, to their crests
#   p a plateau of rock, high over the land round it, its scarp steep
#   f marsh            T a town's ground   D the fair's ground (everything
#                                            is set out on it)
#   e a high plain: level ground rising gently from where it meets the land
#     round it, some 4.5 m to the node, to 110 m, and down to the sea's shore
#   k a kopje: a tor of granite standing 22 to 62 m over the land round it
#   u dunes: ridges of sand along a beach, 10 to 22 m over the hollows
#     between them
#   s sands: old dunes fixed by their scrub and pines, rising gently away
#     from the low ground and the water
#   l a marsh's floor that the winter's water comes up over: level, a few
#     decimetres over the sea
#   n a lucio: the lowest of a marsh's floor, where its water stands longest
#   g the land of biomes: level ground, set out in a district for each of
#     the globe's biomes (showcase/biomes.rs)
#
# A mark whose name is a place of the catalogue of living things
# (living.toml), as K's, L's, P's, V's, W's, Z's, O's, Á's, Ú's, Ñ's, Ç's, Ý's, Ø's and À's are, gives the island it stands on
# that place's plants, each on its kind of ground (showcase/wilds.rs).
#
# A river that leaves a lake rises in it, and a branch off a river is a
# stream that joins it. Marsh is a fen inland and a saltmarsh by the sea.
# A digit, or a capital letter other than T and D (of any alphabet: Á, Ñ
# and Ö as well as A, N and O), names the place it stands on (it is ground
# of the kind to its left); its name is given on a line like the ones below.
"""


def noise(x, y, s):
    return math.sin(x * 0.21 + s) * 0.5 + math.sin(y * 0.17 + 2 * s) * 0.5 + math.sin((x + y) * 0.09 + 3 * s) * 0.6


def make():
    g = [["o"] * W for _ in range(H)]

    def put(x, y, c):
        if 0 <= x < W and 0 <= y < H:
            g[y][x] = c

    def rect(box, c):
        x0, y0, x1, y1 = box
        for y in range(y0, y1):
            for x in range(x0, x1):
                put(x, y, c)

    fx0, fy0, fx1, fy1 = FAIR
    # the island's body: an irregular coast round the fair, the hills and the towns
    for y in range(H):
        for x in range(W):
            cx, cy = (x - BODY["cx"]) / BODY["rx"], (y - BODY["cy"]) / BODY["ry"]
            r = math.hypot(cx * 0.95, cy)
            if r < 1.0 + BODY["ragged"] * noise(x, y, 1.3) and 8 <= x < W - 10 and 8 <= y < H - 10:
                g[y][x] = "x"
    # the south coast straight for the water bay
    for x in range(BAY_WEST, BAY_EAST):
        for y in range(fy1, H):
            g[y][x] = "x" if y < COAST else "o"
    rect(FAIR, "D")
    # mountains and hills, in the east
    for y in range(H):
        for x in range(W):
            if g[y][x] != "x":
                continue
            m, h = MOUNTAINS, HILLS
            dm = math.hypot((x - m["cx"]) / m["rx"], (y - m["cy"]) / m["ry"]) + m["ragged"] * noise(x, y, 4.2)
            dh = math.hypot((x - h["cx"]) / h["rx"], (y - h["cy"]) / h["ry"]) + h["ragged"] * noise(x, y, 2.1)
            if dm < 1.0:
                g[y][x] = "m"
            elif dh < 1.0:
                g[y][x] = "h"
    # cliffs on the north coast
    for y in range(H):
        for x in range(30, 150):
            if g[y][x] == "x" and y < fy0:
                near = any(g[y + dy][x + dx] == "o" for dy in (-2, -1, 0, 1, 2) for dx in (-2, -1, 0, 1, 2) if 0 <= y + dy < H and 0 <= x + dx < W)
                if near:
                    g[y][x] = "c"
    # woods: west of the fair, and between it and the bay
    for y in range(H):
        for x in range(W):
            if g[y][x] == "x" and ((x < fx0 and 30 < y < fy1 + 10 and noise(x, y, 7.7) > -0.2) or (fy1 + 2 < y < fy1 + 10 and noise(x, y, 5.5) > 0.5)):
                g[y][x] = "w"
    # the towns, and the sea let in for Showhaven's harbour
    rect(TOWNS[0][1], "T")
    rect(HARBOUR, "o")
    for _, box in TOWNS[1:]:
        rect(box, "T")
    # a lake among the hills
    for y in range(H):
        for x in range(W):
            if (x - LAKE["cx"]) ** 2 / LAKE["rx2"] + (y - LAKE["cy"]) ** 2 / LAKE["ry2"] < 1 and g[y][x] != "o":
                g[y][x] = "~"
    # a river from the hills to the south coast, east of the bay
    x, y = RIVER
    path = []
    while y < H - 1:
        path.append((x, y))
        y += 1
        if y % 6 == 0:
            x += 1 if (y // 6) % 2 else -1
        if g[y][x] == "o":
            break
    for x, y in path:
        g[y][x] = "r"
    mouth = path[-1]
    # a flat beach along the bay's east end, and a lagoon behind it with a bar of beach two nodes
    # wide between it and the sea
    for x in range(141, BAY_EAST):
        for y in range(COAST - 4, COAST):
            g[y][x] = "b"
    rect((143, COAST - 6, 149, COAST - 2), "~")

    # the water bay: creeks cut into the land north of the coast, each a case
    def creek(cells):
        for x, y in cells:
            put(x, y, "o")

    b = COAST - 1
    # 1 the L-bend
    creek([(20, y) for y in range(b - 11, COAST)] + [(x, b - 11) for x in range(20, 28)])
    # 2 a creek's end at a bend
    creek([(36, y) for y in range(b - 9, COAST)] + [(37, b - 9), (38, b - 9), (39, b - 9), (39, b - 10), (36, b - 10)])
    # 3 up a square and down again
    creek([(48, y) for y in range(b - 7, COAST)] + [(49, b - 8), (50, b - 9), (51, b - 8), (52, b - 7), (53, b - 7), (54, b - 7), (55, b - 8), (56, b - 9), (57, b - 8), (58, b - 7)])
    # 4 up, along and down
    creek([(66, y) for y in range(b - 7, COAST)] + [(67, b - 8), (68, b - 9), (69, b - 9), (70, b - 8), (71, b - 7), (72, b - 6), (73, b - 6), (74, b - 7), (75, b - 8), (76, b - 8), (77, b - 7)])
    # 5 a slanting creek
    xx, yy = 84, b
    for i in range(14):
        put(xx, yy, "o")
        if i % 2 == 0:
            yy -= 1
        else:
            xx += 1
    # 6 a strait between two waters
    rect((100, b - 16, 108, b - 10), "o")
    creek([(104, y) for y in range(b - 10, COAST)])
    # 7 cliffs on the bay's west end
    for y in range(fy1 + 6, COAST):
        for x in range(12, 16):
            put(x, y, "c")
    # A water meeting at a corner: a creek going up and across a node at each step, each node of it
    # touching the next only at a corner
    creek([(113 + i, b - i) for i in range(8)])
    # B a creek two nodes wide
    rect((125, b - 9, 127, COAST), "o")
    # C a tideway: the sea up a river's valley, one node wide, with saltmarsh at its mouth widening
    # toward the bay; E above it a river through a lake with an island in it; F a stream joining the
    # river between the lake and the tideway; G fen along the river above the lake
    t = TIDEWAY
    creek([(t, y) for y in range(b - 10, COAST)])
    for y in range(b - 8, COAST):
        for x in range(t - 7, t + 8):
            if g[y][x] == "x" and abs(x - t) <= 1 + (y - (b - 8)) * 0.6:
                g[y][x] = "f"
    lk = TIDEWAY_LAKE
    for y in range(H):
        for x in range(W):
            if (x - lk["cx"]) ** 2 / lk["rx2"] + (y - lk["cy"]) ** 2 / lk["ry2"] < 1 and g[y][x] == "x":
                g[y][x] = "~"
    rect((lk["cx"] + 2, lk["cy"] - 1, lk["cx"] + 4, lk["cy"] + 1), "x")
    lake_top = min(y for y in range(H) if g[y][t] == "~")
    lake_bottom = max(y for y in range(H) if g[y][t] == "~")
    for y in range(lake_bottom + 1, b - 10):
        put(t, y, "r")
    above = [(t + (1 if (y // 5) % 2 else 0), y) for y in range(fy1 + 13, lake_top)]
    for x, y in above:
        put(x, y, "r")
    # the fen's edges ragged, not ruled: how far it reaches either side, row by row
    reach = [(2, 3), (3, 3), (3, 4), (4, 3), (3, 2), (2, 3), (3, 4), (4, 4), (3, 3), (2, 2)]
    for i, (x, y) in enumerate(above[4:-3]):
        left, right = reach[i % len(reach)]
        for dx in range(-left, right + 1):
            if dx and g[y][x + dx] == "x":
                g[y][x + dx] = "f"
    # (the stream comes in aslant, runs straight a little and bends aslant again to meet the river)
    stream = [(t + 11 - i, lake_bottom + 2 + i) for i in range(5)] + [(t + 7, lake_bottom + 7), (t + 7, lake_bottom + 8)]
    stream += [(t + 6 - i, lake_bottom + 9 + i) for i in range(6)]
    for x, y in stream:
        put(x, y, "r")
    # I an island off the coast, and J a rock of one node
    for y in range(H):
        for x in range(W):
            if ((x - ISLAND["cx"]) / ISLAND["rx"]) ** 2 + ((y - ISLAND["cy"]) / ISLAND["ry"]) ** 2 < 1 and g[y][x] == "o":
                g[y][x] = "x"
    put(*ROCK, "x")
    # the land of biomes, an island of its own: its ground, and a beach round it
    bx0, by0, bx1, by1 = BIOMES
    rect((bx0 - 1, by0 - 1, bx1 + 1, by1 + 1), "b")
    rect(BIOMES, "g")
    # Örnsköldsvik, the High Coast in miniature: wooded hills to the sea
    o = ORNSKOLDSVIK
    for y in range(H):
        for x in range(W):
            d = math.hypot((x - o["cx"]) / o["rx"], (y - o["cy"]) / o["ry"])
            if d < 1.0 + o["ragged"] * noise(x, y, 6.1) and g[y][x] == "o" and x > BIOMES[2] + 8:
                g[y][x] = "h"

    def line(points, c, width=0, on=None, wide=False, touching=False):
        # (touching: where a step goes across and along at once, the node beside it as well, so
        # that the line's nodes touch along their sides, as a river's must for the water to run
        # on down it: the Tarim's)
        def paint(x, y):
            for dy in range(-width, width + 1):
                for dx in range(-width, width + 1 + (1 if wide else 0)):
                    if 0 <= x + dx < W and 0 <= y + dy < H and (on is None or g[y + dy][x + dx] in on):
                        g[y + dy][x + dx] = c

        for (x0, y0), (x1, y1) in zip(points, points[1:]):
            steps = max(abs(x1 - x0), abs(y1 - y0))
            last = None
            for i in range(steps + 1):
                x, y = round(x0 + (x1 - x0) * i / steps), round(y0 + (y1 - y0) * i / steps)
                if touching and last and x != last[0] and y != last[1]:
                    paint(x, last[1])
                paint(x, y)
                last = (x, y)

    for hh in HC_HEIGHTS:
        for y in range(H):
            for x in range(W):
                if math.hypot((x - hh["cx"]) / hh["rx"], (y - hh["cy"]) / hh["ry"]) + 0.15 * noise(x, y, 8.4) < 1.0 and g[y][x] == "h":
                    g[y][x] = "m"
    # its valley: lowland along the river, the river down it to the fjord's head
    line(VALLEY, "w", 2, on="h")
    # cliffs where the hills come down to the sea on the south-west
    for y in range(H):
        for x in range(W):
            if g[y][x] == "h" and y > o["cy"] + 4 and x < o["cx"] - 4:
                if any(g[y + dy][x + dx] == "o" for dy in (-1, 0, 1) for dx in (-1, 0, 1) if 0 <= y + dy < H and 0 <= x + dx < W):
                    g[y][x] = "c"
    # the fjord, two nodes wide but at its head, and the river down the valley into it
    line(FJORD[:-1], "o", 0, wide=True)
    line(FJORD[-2:], "o", 0)
    line(VALLEY, "r", 0, on="hwc")
    # the lake in the hills to the north-east, and the stream from it to the sea
    hl = HC_LAKE
    for y in range(H):
        for x in range(W):
            if (x - hl["cx"]) ** 2 / hl["rx2"] + (y - hl["cy"]) ** 2 / hl["ry2"] < 1 and g[y][x] == "h":
                g[y][x] = "~"
    line(HC_STREAM, "r", 0)
    for x in range(HC_STREAM[-1][0], W):
        if g[HC_STREAM[-1][1]][x] == "o":
            break
        put(x, HC_STREAM[-1][1], "r")
    # a mire inland, by the river's upper course
    mr = MIRE
    for y in range(H):
        for x in range(W):
            if ((x - mr["cx"]) / mr["rx"]) ** 2 + ((y - mr["cy"]) / mr["ry"]) ** 2 < 1 + 0.15 * noise(x, y, 3.3) and g[y][x] in "hw":
                g[y][x] = "f"
    # islands off the coast
    for sk in SKERRIES:
        for y in range(H):
            for x in range(W):
                if ((x - sk["cx"]) / sk["rx"]) ** 2 + ((y - sk["cy"]) / sk["ry"]) ** 2 < 1 and g[y][x] == "o":
                    g[y][x] = "h"
    # Coalbrookdale, the Severn's gorge in miniature: wooded hills cut by the river
    def near(cx, cy, rx, ry):
        # the nodes of the map within rx and ry of a spot
        for y in range(max(0, math.floor(cy - ry)), min(H, math.ceil(cy + ry) + 1)):
            for x in range(max(0, math.floor(cx - rx)), min(W, math.ceil(cx + rx) + 1)):
                yield x, y

    def blob(d, c, on, seed, ragged=0.15):
        # (the noise is at most 1.6 either way, so the blob is no wider than its radii by 1.6
        # times its raggedness)
        k = 1.0 + 1.6 * ragged
        for x, y in near(d["cx"], d["cy"], d["rx"] * k, d["ry"] * k):
            if g[y][x] in on and math.hypot((x - d["cx"]) / d["rx"], (y - d["cy"]) / d["ry"]) + ragged * noise(x, y, seed) < 1.0:
                g[y][x] = c

    def lake(d, on):
        for x, y in near(d["cx"], d["cy"], math.sqrt(d["rx2"]), math.sqrt(d["ry2"])):
            if g[y][x] in on and (x - d["cx"]) ** 2 / d["rx2"] + (y - d["cy"]) ** 2 / d["ry2"] < 1:
                g[y][x] = "~"

    def moved(at, points):
        # a line of points (x, y, ...) from an island's corner, on the map
        return [(at[0] + x, at[1] + y, *rest) for x, y, *rest in points]

    def moved_d(at, d):
        # a shape (a blob's or a lake's) from an island's corner, on the map
        return dict(d, cx=at[0] + d["cx"], cy=at[1] + d["cy"])

    def inside(at, box, seed):
        # the nodes of an island's body still under the sea as they come: a square box["w"] by
        # box["h"] from its corner with its corners rounded (the sixth power's circle), its edge
        # ragged by box["ragged"]
        cx, cy, rx, ry = at[0] + box["w"] / 2, at[1] + box["h"] / 2, box["w"] / 2, box["h"] / 2
        for y in range(at[1] - 3, at[1] + box["h"] + 3):
            for x in range(at[0] - 3, at[0] + box["w"] + 3):
                ex, ey = abs(x + 0.5 - cx) / rx, abs(y + 0.5 - cy) / ry
                if (ex ** 6 + ey ** 6) ** (1 / 6) < 1.0 + box["ragged"] * noise(x, y, seed) and g[y][x] == "o":
                    yield x, y

    cb = COALBROOKDALE
    blob(cb, "h", "o", 9.3, cb["ragged"])
    # the floodplain above the gorge and the valley below it, lowland along the river; none in the
    # gorge, where the hills come down to the water
    g0, g1 = GORGE
    line(SEVERN[: g0 + 1], "w", 2, on="h")
    line(SEVERN[g1:], "w", 1, on="h")
    blob(SEVERN_FEN, "f", "hw", 4.4, 0.1)
    # the heights: the Wrekin, Lincoln Hill over the gorge and Benthall Edge across it
    blob(WREKIN, "m", "h", 5.2)
    blob(LINCOLN_HILL, "m", "h", 7.1, 0.1)
    line(BENTHALL_EDGE, "m", 1, on="h")
    # the dale, its brook down to the Severn and the furnace pools beside it, and the mere
    line(DALE, "w", 1, on="hm")
    lake(FURNACE_POOLS, "hw")
    lake(MERE, "hwf")
    line(SEVERN, "r", 0, on="hwfm")
    line(DALE, "r", 0, on="hwfm")
    # Ouro Preto, the highland of Minas Gerais in miniature: its ridges, its river and streams in
    # their narrow valleys, and the wet hollow at the river's head
    op = OURO_PRETO
    blob(op, "h", "o", 3.7, op["ragged"])
    line(SERRA, "m", 1, on="h")
    blob(ITACOLOMI, "m", "h", 6.6)
    blob(SOUTH_RIDGE, "m", "h", 2.9)
    line(FUNIL, "w", 1, on="hm")
    for st in OP_STREAMS:
        line(st, "w", 0, on="hm")
    blob(BREJO, "f", "hw", 8.8, 0.1)
    line(FUNIL, "r", 0, on="hwfm")
    for st in OP_STREAMS:
        line(st, "r", 0, on="hwfm")
    # Pittsburgh, the Allegheny plateau in miniature: hills cut by the three rivers' valleys,
    # their narrow floodplains and the creeks' runs
    pt = PITTSBURGH
    blob(pt, "h", "o", 5.9, pt["ragged"])
    # the floodplains: the Ohio's, but for its south bank under Mount Washington; the
    # Allegheny's, and the Golden Triangle's flat at the Point, where it meets the Monongahela; and
    # the Monongahela's south bank from the South Side down and both its banks at Homestead and
    # Braddock
    line([(x, y - 1) for x, y in OHIO[:3]], "w", 0, on="h")
    line(OHIO[2:], "w", 1, on="h")
    line([(101, 340)] + ALLEGHENY[1:], "w", 1, on="h")
    for x, y in [(103, 341), (103, 342)]:
        g[y][x] = "w"
    line([(p[0], p[1] + 1) for p in MONONGAHELA[1:4]], "w", 0, on="h")
    line(MONONGAHELA[3:6], "w", 1, on="h")
    for creek in (CHARTIERS, SAW_MILL_RUN, PINE_CREEK, TURTLE_CREEK):
        line(creek, "w", 0, on="h")
    blob(OHIO_MARSH, "f", "hw", 2.2, 0.1)
    for river in (OHIO, ALLEGHENY, MONONGAHELA, CHARTIERS, SAW_MILL_RUN, PINE_CREEK, TURTLE_CREEK):
        line(river, "r", 0, on="hwf")
    # the Sundarbans, the Ganges' delta in miniature: low land cut by the tides' channels, all of
    # them the sea's (no river of the map's: it would stand above the tide where it met them), and
    # Sagar Island at the Hooghly's mouth
    sb = SUNDARBANS
    for y in range(H):
        for x in range(W):
            dx, dy = abs(x - sb["cx"]) / sb["rx"], abs(y - sb["cy"]) / sb["ry"]
            if (dx ** 4 + dy ** 4) ** 0.25 < 1.0 + sb["ragged"] * noise(x, y, 7.3) and g[y][x] == "o":
                g[y][x] = "d"
    blob(SAGAR, "d", "o", 1.9, 0.1)
    line(MURIGANGA, "o", 0, on="d")
    for est in ESTUARIES:
        line(est[:SB_WIDE + 1], "o", 1, on="d")
        line(est[SB_WIDE:], "o", 0, on="d")
    # how many nodes each spot of the delta's land lies from the water, in steps along the rows and
    # the columns
    def steps():
        ring = [(x, y) for y in range(H) for x in range(W) if g[y][x] == "o"]
        seen = {p: 0 for p in ring}
        while ring:
            nxt = []
            for x, y in ring:
                for a, b2 in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    q = (x + a, y + b2)
                    if 0 <= q[0] < W and 0 <= q[1] < H and q not in seen and g[q[1]][q[0]] == "d":
                        seen[q] = seen[(x, y)] + 1
                        nxt.append(q)
            ring = nxt
        return seen
    broad = steps()
    for e, est in enumerate(ESTUARIES):
        # the blind creeks off it: from each point of it above the mouth, its head's too, one to
        # either side, reaching out as far as `SB_CREEK` has it, by turns, and bending as they go
        for i, (x, y) in enumerate(est[1:]):
            for side in (-1, 1):
                up = 1 if (i + (side > 0)) % 2 else -1
                reach = SB_CREEK[(i * 2 + (side > 0) + e) % len(SB_CREEK)]
                line([(x, y), (x + side * 3, y + up), (x + side * reach, y + up - 2)], "o", 0, on="d")
    for ch in KHALS + SB_CREEKS:
        line(ch, "o", 0, on="d")
    # each island's middle, beyond its banks, a basin of marsh: the saucer's, the banks round it
    # standing over it
    for (x, y), d in steps().items():
        if d > SB_CREEK_BANKS and broad.get((x, y), d) > SB_BANKS and g[y][x] == "d":
            g[y][x] = "f"
    # Ballarat, the goldfields in miniature: the Ordovician hills, the basalt plain west of the
    # Yarrowee, the cones, the lake in its reedbeds and the swamp on the plain, and the river and
    # its creeks
    bl = BALLARAT
    blob(bl, "h", "o", 4.8, bl["ragged"])

    def plain_edge(y):
        for (x0, y0), (x1, y1) in zip(BL_PLAIN, BL_PLAIN[1:]):
            if y0 <= y <= y1:
                return x0 + (x1 - x0) * (y - y0) / (y1 - y0)
        return -1

    for y in range(H):
        for x in range(W):
            if g[y][x] == "h" and x < plain_edge(y) and math.hypot((x - bl["cx"]) / bl["rx"], (y - bl["cy"]) / bl["ry"]) < 1.3:
                g[y][x] = "w"
    blob(WARRENHEIP, "m", "h", 2.6, 0.1)
    blob(BUNINYONG, "m", "h", 5.1, 0.1)
    blob(WENDOUREE_REEDS, "f", "w", 3.9, 0.1)
    blob(WINTER_SWAMP, "f", "w", 6.4, 0.1)
    lake(WENDOUREE, "wf")
    for river in (YARROWEE, GNARR_CREEK, CANADIAN_CREEK):
        line(river, "r", 0, on="hwfm")
    # Cairo, the Nile's valley in miniature: the desert's terraces and plateaus either side of the
    # floodplain, and the river down it, parting round its islands
    ca = CAIRO
    # (square-shouldered, so that its north and south coasts cross the valley and the deserts
    # either side of it whole)
    for y in range(H):
        for x in range(W):
            dx, dy = abs(x - ca["cx"]) / ca["rx"], abs(y - ca["cy"]) / ca["ry"]
            if (dx ** 4 + dy ** 4) ** 0.25 < 1.0 + ca["ragged"] * noise(x, y, 2.4) and g[y][x] == "o":
                g[y][x] = "c"

    def edge(points, y):
        for (x0, y0), (x1, y1) in zip(points, points[1:]):
            if y0 <= y <= y1:
                return x0 + (x1 - x0) * (y - y0) / (y1 - y0)
        return None

    blob(ABU_RAWASH, "h", "c", 1.7)
    blob(WESTERN_DESERT, "h", "c", 3.3)
    blob(MOKATTAM, "p", "c", 3.1, 0.1)
    blob(TURA, "p", "c", 7.4, 0.1)
    blob(EASTERN_PLATEAU, "p", "c", 6.2)
    blob(GEBEL_AHMAR, "h", "c", 9.9, 0.1)
    # the floodplain, between its edges, a little ragged
    for y in range(H):
        west, east = edge(VALLEY_WEST, y), edge(VALLEY_EAST, y)
        if west is None:
            continue
        for x in range(W):
            if g[y][x] in "chp" and west + 0.8 * noise(x, y, 4.6) < x < east + 0.8 * noise(x, y, 8.1):
                g[y][x] = "v"
    # Wadi Degla, a node wide, from its mouth on the floodplain up through the plateau to the
    # island's east coast: its floor the terraces' height by its mouth, rising as the hills do
    # further up
    line(WADI_DEGLA, "c", 0, on="ph")
    line(WADI_DEGLA_UP, "h", 0, on="p")
    # the river, a node wide, and a node either side of each of its islands, the two arms meeting
    # the river again a node beyond each of the island's ends (the row there water from one arm to
    # the other), so that neither is a pond of its own
    line(NILE, "o", 0, on="vcph")
    for isle in NILE_ISLANDS:
        land = [(x, y) for y in range(H) for x in range(W) if math.hypot((x - isle["cx"]) / isle["rx"], (y - isle["cy"]) / isle["ry"]) < 1.0]
        arms = {(x + dx, y) for x, y in land for dx in (-1, 1) if (x + dx, y) not in land}
        ends = [y for _, y in land]
        for tip, beyond in ((min(ends), min(ends) - 1), (max(ends), max(ends) + 1)):
            across = [x for x, y in arms if y == tip]
            arms |= {(x, beyond) for x in range(min(across), max(across) + 1)}
        for x, y in arms:
            put(x, y, "o")
        for x, y in land:
            put(x, y, "v")
    blob(CAIRO_MARSH, "f", "v", 5.6, 0.1)
    # Manaus, the Amazon where its waters meet in miniature: the terra firme north of the rivers
    # and its lower ground along their bank, the land between the rivers' terra firme and the
    # floodplain the rivers come up over; the rivers between their banks; the floodplain's lakes in
    # their floating meadows; and the igarapes down to the rivers, the drowned ones' water and
    # igapo, the others' mouths the floodplain's
    mx, my = MA_AT

    at = partial(moved, MA_AT)

    def along(points, t):
        # a line of points (t, v, ...) read at t, straight from one to the next and level beyond
        # its ends
        if t <= points[0][0]:
            return list(points[0][1:])
        for (t0, *v0), (t1, *v1) in zip(points, points[1:]):
            if t <= t1:
                f = (t - t0) / (t1 - t0)
                return [a + (b - a) * f for a, b in zip(v0, v1)]
        return list(points[-1][1:])

    def brush(points, c, on, more=0.0):
        # a round brush along a line of points (x, y, half-width), the width going over evenly
        # from one point to the next, so that a reach is as wide aslant as straight (the square
        # one of `line` widens it as it slants)
        for (x0, y0, w0), (x1, y1, w1) in zip(points, points[1:]):
            dx, dy = x1 - x0, y1 - y0
            reach = max(w0, w1) + more + 1
            for y in range(math.floor(min(y0, y1) - reach), math.ceil(max(y0, y1) + reach) + 1):
                for x in range(math.floor(min(x0, x1) - reach), math.ceil(max(x0, x1) + reach) + 1):
                    f = min(1.0, max(0.0, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)))
                    near = math.hypot(x - x0 - f * dx, y - y0 - f * dy) <= w0 + (w1 - w0) * f + more
                    if near and 0 <= x < W and 0 <= y < H and g[y][x] in on:
                        g[y][x] = c

    for x, y in inside(MA_AT, MA, 5.3):
        lx, ly = x - mx, y - my
        (north,), (south,), (upland,) = along(MA_NORTH, lx), along(MA_SOUTH, lx), along(MA_UPLAND, ly)
        # the terra firme north of the rivers, high, and its lower ground along the bank;
        # the rivers; the land between the rivers' terra firme, west, and the floodplain
        if ly < north + 0.4 * noise(x, y, 2.2):
            g[y][x] = "h" if ly < north - MA_LOW + 0.8 * noise(x, y, 6.6) else "c"
        elif ly <= south + 0.4 * noise(x, y, 8.8):
            g[y][x] = "o"
        else:
            g[y][x] = "c" if lx < upland + 0.8 * noise(x, y, 1.1) else "a"
    # the Solimoes, from the south up to the meeting, Marchantaria in it, and the Parana do Careiro
    for y in range(my + SOLIMOES[0][0], my + MA["h"] + 3):
        west, east = along(SOLIMOES, y - my)
        for x in range(mx + math.floor(west) - 1, mx + math.ceil(east) + 2):
            if west + 0.4 * noise(x, y, 4.1) < x - mx < east + 0.4 * noise(x, y, 7.9) and g[y][x] in "ca":
                g[y][x] = "o"
    blob(moved_d(MA_AT, MARCHANTARIA), "a", "o", 3.4, 0.1)
    brush(at(PARANA_DO_CAREIRO), "o", "a")
    # the floodplain's lakes in their floating meadows (marsh, low: under the rivers' water but at
    # their lowest; `lago`, for `lk` is still the tideway's lake, whose mark is put by it below)
    for lago in (CATALAO, JANAUARI, LAGO_DO_REI):
        d = moved_d(MA_AT, lago)
        meadow = dict(cx=d["cx"], cy=d["cy"], rx=math.sqrt(d["rx2"]) + MA_MEADOWS, ry=math.sqrt(d["ry2"]) + MA_MEADOWS)
        blob(meadow, "f", "a", 2.7, 0.1)
        lake(d, "af")
    # the igarapes: the drowned valleys' igapo a node beyond their water either side, and their
    # water; the city's streams' mouths the floodplain's; and the streams, down to the water
    rias = (TARUMA_RIA, ALEIXO_RIA, PURAQUEQUARA_RIA)
    for ria in rias:
        brush(at(ria), "a", "hc", more=1.0)
    for ria in rias:
        brush(at(ria), "o", "hca")
    for creek in (MINDU, QUARENTA):
        brush(at([(x, y, 1.0) for x, y in creek[-MA_MOUTHS - 1:]]), "a", "hc")
    for creek in (TARUMA, ACARA, MINDU, QUARENTA, ALEIXO, PURAQUEQUARA, IPIRANGA):
        line(at(creek), "r", 0, on="hcaf")
    # the Serengeti, Seronera and the plains in miniature: the land about Seronera, low and wooded,
    # and the high plain rising from it to the south-east; the hills north and west of Seronera;
    # the black-cotton flats; Lake Magadi in its hollow and Retima's pool; the rivers, kept to the
    # low ground (a river laid over the high plain would stand over the land it went on to); and
    # the kopjes, last, on the plain and on the hills
    sx, sy = SE_AT

    se, se_d = partial(moved, SE_AT), partial(moved_d, SE_AT)

    (px0, py0), (px1, py1) = SE_PLAIN
    span = math.hypot(px1 - px0, py1 - py0)
    for x, y in inside(SE_AT, SE, 3.7):
        # how far into the plain, south-east of its edge, in nodes
        into = ((x - sx - px0) * (py0 - py1) + (y - sy - py0) * (px1 - px0)) / span
        g[y][x] = "e" if into > SE_PLAIN_RAGGED * noise(x, y, 5.9) else "w"
    for i, d in enumerate(SE_HILLS):
        blob(se_d(d), "h", "w", 2.9 + i, 0.12)
    for i, d in enumerate(BLACK_COTTON):
        blob(se_d(d), "f", "w", 6.3 + i, 0.15)
    blob(se_d(MAGADI_FLATS), "f", "w", 1.7, 0.1)
    lake(se_d(MAGADI), "f")
    lake(se_d(RETIMA), "w")
    for river in [ORANGI, GRUMETI, SERONERA, MBALAGETI, SE_WEST] + SE_STREAMS:
        line(se(river), "r", 0, on="wf")
    for kopjes in KOPJES:
        for x, y in se(kopjes):
            if g[y][x] in "weh":
                g[y][x] = "k"
    # Doñana, the Guadalquivir's last marsh and the sands between it and the Atlantic in
    # miniature: the island's body north-east of the beach and west of the river, the fixed sands
    # all over it; the marsh east of the vera and south of its northern edge, the vera's band
    # along both; the mobile dunes behind the beach; the beach; the river and the strip of the
    # left bank's marsh beyond it; the lucios; the lagoons and the vera's pools; and the caños and
    # the streams
    dx0, dy0 = DN_AT

    dn, dn_d = partial(moved, DN_AT), partial(moved_d, DN_AT)

    def across(points, at, key=0):
        # a line of points read at `at` along its first number (key 0) or its second (key 1),
        # straight from one point to the next, and level beyond its ends
        pts = sorted(points, key=lambda q: q[key])
        if at <= pts[0][key]:
            return pts[0][1 - key]
        for a, b in zip(pts, pts[1:]):
            if at <= b[key]:
                f = (at - a[key]) / ((b[key] - a[key]) or 1)
                return a[1 - key] + (b[1 - key] - a[1 - key]) * f
        return pts[-1][1 - key]

    def off_line(points, x, y):
        # how far a spot is from a line of points, in nodes, and the x of the nearest spot on it
        best = (1e9, 0.0)
        for (x0, y0, *_), (x1, y1, *_) in zip(points, points[1:]):
            ex, ey = x1 - x0, y1 - y0
            f = min(1.0, max(0.0, ((x - x0) * ex + (y - y0) * ey) / (ex * ex + ey * ey)))
            best = min(best, (math.hypot(x - x0 - f * ex, y - y0 - f * ey), x0 + f * ex))
        return best

    for x, y in inside(DN_AT, DN, 6.9):
        lx, ly = x - dx0, y - dy0
        bank = across(DN_RIVER, ly, 1)
        wide = across([(q[1], q[2]) for q in DN_RIVER], ly)
        if ly > across(DN_COAST, lx) + 0.3 * noise(x, y, 1.9):
            continue
        if lx < bank:
            vera, north = across(DN_VERA, ly, 1), across(DN_MARSH_NORTH, lx)
            if lx >= vera and ly >= north:
                g[y][x] = "l"
            elif lx >= vera - DN_VERA_WIDTH and ly >= north - DN_VERA_WIDTH:
                g[y][x] = "w"
            else:
                g[y][x] = "s"
        elif lx >= bank + wide and lx < bank + wide + DN_LEFT_BANK + 0.6 * noise(x, y, 4.4):
            g[y][x] = "l"
    # the mobile dunes: ridges along the beach a node wide, every other node out from it, with the
    # corrales between them the sands'
    for y in range(dy0, dy0 + DN["h"]):
        for x in range(dx0, dx0 + DN["w"]):
            if g[y][x] != "s":
                continue
            d, along = off_line(DN_COAST, x - dx0 + 0.5, y - dy0 + 0.5)
            if DN_DUNES[0] <= along <= DN_DUNES[1] and 0.6 < d < DN_DUNE_DEPTH and int(d + 0.4 + 0.25 * noise(x, y, 3.1)) % 2 == 1:
                g[y][x] = "u"
    # the beach: the land along the sea on the south-west, a node wide
    for y in range(dy0, dy0 + DN["h"] + 3):
        for x in range(dx0 - 3, dx0 + DN["w"]):
            if g[y][x] in "suwl" and off_line(DN_COAST, x - dx0 + 0.5, y - dy0 + 0.5)[0] < 2.0:
                if any(g[y + b][x + a] == "o" for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                    g[y][x] = "b"
    for i, d in enumerate(LUCIOS):
        blob(dn_d(d), "n", "l", 2.3 + i, 0.15)
    for d in DN_LAGOONS:
        lake(dn_d(d), "suw")
    for river in (PARTIDO, ROCINA, MADRE, CANO_GUADIAMAR, CANO_TRAVIESO, GUADIAMAR):
        line(dn(river), "r", 0, on="suwlnb")
    # Hustai, Hustai Nuruu in the forest-steppe: the steppe's hills all over the island's body; the
    # Tuul's floodplain along the south and east coasts; the ridge, its spurs and Khushuut, a
    # mountain's flanks; the streams' valleys and the streams (none over the flanks); the oxbows
    # and the marsh; and the tors, last, on the crest
    hx0, hy0 = HU_AT

    hu, hu_d = partial(moved, HU_AT), partial(moved_d, HU_AT)

    body = []
    for x, y in inside(HU_AT, HU, 8.3):
        g[y][x] = "h"
        body.append((x, y))
    reach = HU_TUUL_WIDTH + 2
    for x, y in body:
        lx, ly = x + 0.5 - hx0, y + 0.5 - hy0
        if lx / HU["w"] + ly / HU["h"] < 1.0 + 0.08 * noise(x, y, 2.6):
            continue
        sea = min((math.hypot(a, b) for b in range(-reach, reach + 1) for a in range(-reach, reach + 1) if g[y + b][x + a] == "o"), default=99)
        if sea <= HU_TUUL_WIDTH + 0.8 * noise(x, y, 5.2):
            g[y][x] = "v"
    for ridge in [HU_RIDGE] + HU_SPURS:
        line(hu(ridge), "j", HU_RIDGE_WIDTH, on="h")
    blob(hu_d(KHUSHUUT), "j", "h", 4.1, 0.15)
    for stream in HU_STREAMS:
        line(hu(stream[1:]), "v", HU_VALLEY, on="h")
    blob(hu_d(HU_MARSH), "f", "v", 7.1, 0.1)
    for d in HU_OXBOWS:
        lake(hu_d(d), "v")
    for stream in HU_STREAMS:
        line(hu(stream), "r", 0, on="hvf")
    for x, y in hu(HU_TORS):
        if g[y][x] == "j":
            g[y][x] = "k"
    # the Tarim, its poplar forest by Yuli on the Taklamakan's edge: the island's body, the desert's
    # plain on the north, the floodplain along the river, the sands on the south; the patches of
    # sand on the plain; the dunes' ridges in the sands; the marsh and the oxbows; the river, its
    # nodes touching along their sides; and the channel from the marsh to it
    tx0, ty0 = TA_AT

    ta, ta_d = partial(moved, TA_AT), partial(moved_d, TA_AT)

    north, south, ragged = TA_FLOODPLAIN
    into, apart = TA_DUNES
    for x, y in inside(TA_AT, TA, 9.4):
        lx, ly = x - tx0, y - ty0
        river = across(TA_RIVER, lx)
        if ly < river - north - ragged * noise(x, y, 3.3):
            g[y][x] = "w"
        elif ly <= river + south + 0.6 * ragged * noise(x, y, 7.2):
            g[y][x] = "v"
        elif ly > river + south + into and (lx - ly + 2.5 * noise(x, y, 5.8)) % apart < 2.0 and noise(1.7 * x, 1.7 * y, 2.2) > -0.9:
            g[y][x] = "u"
        else:
            g[y][x] = "s"
    for i, d in enumerate(TA_NORTH_SANDS):
        blob(ta_d(d), "s", "w", 6.6 + i, 0.2)
    blob(ta_d(TA_MARSH), "f", "v", 8.8, 0.1)
    for d in TA_OXBOWS:
        lake(ta_d(d), "vf")
    line(ta(TA_RIVER), "o", touching=True)
    line(ta(TA_CHANNEL), "r", 0, on="vf")
    # Svalbard, Adventdalen by Longyearbyen: the island's body, the mountains' flanks; the lower
    # slopes along the fjord and the valley, and the fjord and the valley's floor in them; the
    # delta and its lagoon; the side valleys cut into the mountains; the marshes on the floor; and
    # the river and the streams
    sv, sv_d = partial(moved, SV_AT), partial(moved_d, SV_AT)

    for x, y in inside(SV_AT, SV, 5.7):
        g[y][x] = "j"

    def reach(points, c, wider, on):
        # a line of points (x, y, nodes either side), each stretch as wide as its first point
        for a, b in zip(sv(points), sv(points[1:])):
            line([a[:2], b[:2]], c, a[2] + wider, on=on)

    reach(SV_FJORD, "h", SV_SLOPES, "j")
    reach(SV_FLOOR, "h", SV_SLOPES, "j")
    reach(SV_FJORD, "o", 0, None)
    reach(SV_FLOOR, "v", 0, "jh")
    blob(sv_d(SV_DELTA), "d", "jhv", 3.9, 0.12)
    lake(sv_d(SV_LAGOON), "d")
    for stream in SV_STREAMS:
        line(sv(stream), "h", SV_SIDE, on="j")
    for i, d in enumerate(SV_MARSHES):
        blob(sv_d(d), "f", "v", 4.4 + i, 0.15)
    line(sv(SV_RIVER), "r", 0, on="vfdh")
    for stream in SV_STREAMS:
        line(sv(stream), "r", 0, on="jhvfd")
    # Tadoba, the Tadoba-Andhari reserve: the island's body, the plain; the hills over the north
    # and the west, and the Kolsa range's in the east; the plateaus on them; the Andhari's valley
    # through the northern hills and its floodplain below; the hollow in the Chimur hills, Tadoba
    # lake in it and the marsh at its head; the lesser lakes; and the river, the lake's stream and
    # the nallahs
    td, td_d = partial(moved, TD_AT), partial(moved_d, TD_AT)
    for x, y in inside(TD_AT, TD, 2.9):
        lx, ly = x - TD_AT[0], y - TD_AT[1]
        south = across(TD_NORTH_HILLS, lx) + TD_EDGE_RAGGED * noise(x, y, 4.1)
        east = across(TD_WEST_HILLS, ly) + TD_EDGE_RAGGED * noise(x, y, 6.3)
        g[y][x] = "h" if ly < south or lx < east else "w"
    for i, d in enumerate(TD_KOLSA_HILLS):
        blob(td_d(d), "h", "w", 5.2 + i, 0.15)
    for i, d in enumerate(TD_PLATEAUS):
        blob(td_d(d), "p", "h", 7.7 + i, 0.12)
    for points, wide in TD_RIDGES:
        line(td(points), "j", wide, on="h")
    line(td(TD_ANDHARI), "w", TD_VALLEY, on="hp")
    line(td(TD_ANDHARI[TD_PLAIN_FROM:]), "v", TD_FLOODPLAIN, on="w")
    blob(td_d(TD_HOLLOW), "w", "hp", 8.1, 0.12)
    lake(td_d(TD_LAKE), "w")
    blob(td_d(TD_MARSH), "f", "w", 3.6, 0.1)
    for d in TD_LAKES:
        lake(td_d(d), "whv")
    line(td(TD_ANDHARI), "r", 0, on="whvf")
    line(td(TD_STREAM), "r", 0, on="whvf")
    for nallah in TD_NALLAHS:
        line(td(nallah), "r", 0, on="whpv")
    # the places' marks, each on the ground it names
    marks = [(21, b - 6), (37, b - 4), (49, b - 3), (67, b - 3), (86, b - 3), (105, b - 6), (14, b - 8), (147, COAST - 1), (mouth[0] - 3, mouth[1] - 4),
             (117, b - 3), (128, b - 4), (t - 3, b - 6), (lk["cx"] - 4, lk["cy"]), (t + 3, lake_bottom + 11), (t - 3, above[8][1]), (146, COAST - 5),
             (ISLAND["cx"], ISLAND["cy"]), (ROCK[0], ROCK[1] + 1), HC_MARK, CB_MARK, OP_MARK,
             PT_MARK, SB_MARK, (WREKIN["cx"], WREKIN["cy"]), (SEVERN[5][0], SEVERN[5][1] + 3), (ITACOLOMI["cx"], ITACOLOMI["cy"]), (SERRA[2][0], SERRA[2][1]),
             POINT_MARK, MT_WASHINGTON_MARK, SAGAR_MARK]
    marks.insert(marks.index(SB_MARK) + 1, BL_MARK)
    marks.insert(marks.index(BL_MARK) + 1, CA_MARK)
    marks.insert(marks.index(CA_MARK) + 1, (mx + MA_MARK[0], my + MA_MARK[1]))
    marks.insert(marks.index((mx + MA_MARK[0], my + MA_MARK[1])) + 1, (sx + SE_MARK[0], sy + SE_MARK[1]))
    marks.insert(marks.index((sx + SE_MARK[0], sy + SE_MARK[1])) + 1, (dx0 + DN_MARK[0], dy0 + DN_MARK[1]))
    marks.insert(marks.index((dx0 + DN_MARK[0], dy0 + DN_MARK[1])) + 1, hu([HU_MARK])[0])
    marks.insert(marks.index(hu([HU_MARK])[0]) + 1, ta([TA_MARK])[0])
    marks.insert(marks.index(ta([TA_MARK])[0]) + 1, sv([SV_MARK])[0])
    marks.insert(marks.index(sv([SV_MARK])[0]) + 1, td([TD_MARK])[0])
    marks.append((BUNINYONG["cx"], BUNINYONG["cy"]))
    marks += [(mx + x, my + y) for x, y in (MEETING_MARK, DUCKE_MARK, CAREIRO_MARK)]
    marks += [(sx + x, sy + y) for x, y in (RETIMA_MARK, MAGADI_MARK, MORU_MARK, NAABI_MARK)]
    marks += [(dx0 + x, dy0 + y) for x, y in (ROCIO_MARK, ANSARES_MARK, REY_MARK, OLALLA_MARK)]
    marks += hu((KHUSHUUT_MARK, TUUL_MARK, WEST_FOREST_MARK))
    marks += ta((TAKLAMAKAN_MARK, OXBOW_MARK, EDGE_MARK))
    marks += sv((DELTA_MARK, PLATABERGET_MARK, ENDALEN_MARK, HIORTHFJELLET_MARK))
    marks += td((TADOBA_LAKE_MARK, CHIMUR_MARK, ANDHARI_MARK, KOLSA_MARK))
    for (mark, _), (x, y) in zip(NAMES, marks):
        put(x, y, mark)

    lines = HEADER.splitlines() + [""] + [f"{mark} = {name}" for mark, name in NAMES] + [""]
    lines += ["".join(row).rstrip("o") or "o" for row in g]
    return "\n".join(lines) + "\n"


def main(argv):
    text = make()
    if "--check" in argv:
        if MAP.read_text(encoding="utf-8") == text:
            print(f"{MAP} is what showcase_map.py makes")
            return 0
        print(f"{MAP} is not what showcase_map.py makes: drawn on by hand since, or the script changed")
        return 1
    out = Path(argv[argv.index("--out") + 1]) if "--out" in argv else MAP
    out.write_text(text, encoding="utf-8")
    print(f"wrote {out}: {W} by {H} nodes, {W // 4} by {H // 4} cells")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
