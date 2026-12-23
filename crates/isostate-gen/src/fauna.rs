//! The wild animals (Lexi, 4 December 2026: "Add foxes, moose, and deer"; 7 December: "Add otter
//! and capybara", and with "Add Pittsburgh next" its white-tailed deer and raccoon; with the
//! Sundarbans its chital, wild boar, macaque, tiger, fishing cat and water monitor; 8 December,
//! with Ballarat, its kangaroo, swamp wallaby, koala, wombat, echidna and rabbit; with Cairo its
//! golden wolf, Egyptian mongoose and Cape hare; and with "Add Amazon, Serengeti, Andalusia, and
//! Mongolia", at Manaus, the pied tamarin, red howler, squirrel monkey, sloth, agouti, collared
//! peccary and spectacled caiman, and in the Serengeti, the wildebeest, plains zebra, Thomson's
//! gazelle, impala, African buffalo, Masai giraffe, African elephant, warthog, hippopotamus, lion,
//! spotted hyena and ostrich; at Doñana, the red deer, fallow deer, Iberian lynx and badger; and at
//! Hustai, the takhi, maral, tarbagan marmot, Mongolian gazelle and corsac; and with the Tarim's
//! poplar forest, the Yarkand deer and the goitered gazelle; with the tundra, Svalbard's reindeer,
//! arctic fox, rock ptarmigan and barnacle goose; and with the tropical dry forest, Tadoba's
//! sambar, gaur, sloth bear and grey langur; and, 11 December, the second of the missing biota
//! Lexi asked for, the large grazers of the cold and the dry: the Bactrian camel and the
//! dromedary, the bison and the wisent, the musk ox, the guanaco and the vicuña; and the third,
//! the big hunters of the north: the grey wolf, the brown bear, the American black bear and the
//! puma; and the fourth, the hares and lemmings of the north: the mountain hare, the snowshoe
//! hare, the brown lemming, the Norway lemming and the collared lemming; and, 14 December, the
//! tenth, the big birds of the open ground; and the eleventh, the beaver, the ring-tailed lemur
//! and the brown lemur, the huemul and the pudú), for the showcase's real
//! places: the viewer's catalogue of living things
//! (`assets/living.toml`) says where each lives and when, and the showcase walks them about. And
//! the farm's two (23 December: "Start sheep and cattle"), for a game's pastures.
//! Each is a handful of blocks, as plain as the
//! game's horses (the viewer's carts), and drawn half again as large as a horse is beside the
//! houses (`LARGER`), to be seen among the trees, which are drawn far larger than life. Their
//! colours are the look file's `[fauna]`.
//!
//! An animal faces along +x before it is turned, its feet on the site's origin; its legs reach a
//! little under it, so that it stands on a slope. Its head is built in a frame of its own (`Head`),
//! so that its ears and antlers go down with it when it grazes; its neck ends inside its head and
//! its legs inside its body, so that no open end shows. Its ears are three-sided points standing
//! out of the head, the inside of the ear to the front (Lexi, 4 December: "another pass when it
//! comes to clipping and especially the ears").

use glam::{Quat, Vec3};

use crate::colour::{shade, Rgba};
use crate::mesh::MeshBuf;
use crate::palette::Palette;
use crate::site::Site;

/// How much larger the animals are drawn than the numbers below, which are at the size of the
/// game's horses.
pub const LARGER: f32 = 1.5;

/// How large the farm's animals, the sheep and the cattle, are drawn beside the wild ones: they
/// stand in the fields among the farmsteads, where one as large as those among the trees would be
/// as tall as the eaves.
pub const FARM: f32 = 0.8;

/// How far the back of an animal of the trees is behind its feet, at size 1 (`Form::seat`), as
/// each is drawn: its back is over its feet.
const SEAT: f32 = 0.0;

/// Which animal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    /// the moose (Alces alces, Sweden's älg): tall on pale legs, dark, with a hump at the
    /// shoulders, a long drooping muzzle and the bell under the throat; the bulls with broad
    /// palmate antlers from spring to the turn of the year
    Moose,
    /// the roe deer (Capreolus capreolus, rådjur): small and slender, red-brown in summer and
    /// grey-brown in winter, with a pale rump and large ears; the bucks with short antlers from
    /// spring to late autumn
    RoeDeer,
    /// the red fox (Vulpes vulpes, rödräv): low, orange, with dark legs and ears, a white chest
    /// and a long brush tipped white
    Fox,
    /// the Eurasian otter (Lutra lutra, utter): long and low on short legs, dark brown with a
    /// pale throat, its broad flat head held up on a thick neck to watch, and a thick tail tapering
    /// to its point; its ears are too small to draw
    Otter,
    /// the capybara (Hydrochoerus hydrochaeris, capivara): a barrel of a body on short legs, higher
    /// at the rump than the shoulders, with no tail, a deep blunt head and small round ears high on
    /// it, red-brown and coarse-coated, its muzzle darker
    Capybara,
    /// the white-tailed deer (Odocoileus virginianus): larger than the roe, tawny in summer and
    /// grey-brown in winter, white at the throat, under the belly and under its long tail, its ears
    /// large; the bucks' antlers sweep out and forward, the tines rising from them
    WhiteTailedDeer,
    /// the raccoon (Procyon lotor): grizzled grey and hunched, higher at the hips, with a black mask
    /// across a pale face, a pointed snout, round white-edged ears and a bushy tail ringed in black
    Raccoon,
    /// the chital (Axis axis), the spotted deer: golden red-brown with rows of white spots along its
    /// sides the year round, a dark line down its back, white under its belly, its throat and its
    /// tail; the stags' antlers long and lyre-shaped, each with three tines, a brow tine forward at
    /// its foot and a fork at its top
    Chital,
    /// the wild boar (Sus scrofa, India's crested one): dark and bristly, deep and high at the
    /// shoulders with a crest of long bristles along its back from the nape, its wedge of a head
    /// held low and ending in the disc of its snout, its ears small and upright, a thin tail; the
    /// boar's tusks curving up out of his mouth; the piglets red-brown and striped pale lengthwise
    WildBoar,
    /// the rhesus macaque (Macaca mulatta): on all fours, grey-brown at the shoulders and golden
    /// orange at the hips, its bare face pink and its small ears at the sides of its head, its tail
    /// of middling length curving out behind and down
    Macaque,
    /// the tiger (Panthera tigris), the Sundarbans' own, smaller than the tigers of India's
    /// forests: long and low, orange with black stripes over its back and down its sides, white
    /// under the belly, at the chest, the muzzle and the cheeks, its ears rounded and black behind,
    /// its long tail ringed black to its black tip
    Tiger,
    /// the fishing cat (Prionailurus viverrinus): twice a house cat and stocky, on short legs,
    /// olive-grey with rows of dark spots along its sides and dark lines from its brow over its
    /// neck, pale at the muzzle and under the belly, its ears short and round, its tail short and
    /// thick
    FishingCat,
    /// the water monitor (Varanus salvator): long and low, its legs out to the sides and bent down
    /// to the mud, its long neck and narrow head raised to watch or down to the ground, its tail
    /// more than half its length and flattened from side to side; dark grey with pale yellow
    /// bands across its back and its tail
    WaterMonitor,
    /// the eastern grey kangaroo (Macropus giganteus): sitting up on its haunches and its long
    /// flat hind feet to watch, its tail along the ground behind, grey-brown and paler down its
    /// front, its paws, its feet and the tip of its tail dark; bent forward onto its short arms
    /// to graze; hopping with its body leaning forward and its tail straight out behind. The big
    /// males a third as large again as the females, deep in the chest and long in the arm
    Kangaroo,
    /// the swamp wallaby (Wallabia bicolor): a kangaroo's shape three-quarters the grey doe's
    /// size, dark brown to nearly black, rusty orange down its chest and belly, its ears shorter
    /// and rounder
    SwampWallaby,
    /// the koala (Phascolarctos cinereus), the southern one, browner and thicker-coated than the
    /// north's: sitting up in the fork of a gum, its back to the stem, grey-brown with a white
    /// bib, its big round ears fringed white and its large nose black; drowsing with its head
    /// bowed, and looking up now and then. It never walks: the showcase sets it in a fork
    /// (`Form::perches`)
    Koala,
    /// the common wombat (Vombatus ursinus): a barrel of a body low on short thick legs, higher at
    /// the rump, sandy grey-brown and coarse-coated, its broad flat head ending in a broad bare
    /// nose, its ears small and round; no tail to see
    Wombat,
    /// the short-beaked echidna (Tachyglossus aculeatus): a low dome covered in cream spines over
    /// dark brown fur, on short legs, its small head drawn out into a long thin snout that it
    /// pushes into the ground for ants
    Echidna,
    /// the European rabbit (Oryctolagus cuniculus), brought to Victoria in 1859: crouched,
    /// grey-brown, its long ears up, or down to graze with its ears laid back, the white of its
    /// tail showing; hopping, its hind feet pushing off behind it
    Rabbit,
    /// the African golden wolf (Canis lupaster), the "jackal" of Egypt: a lanky, long-legged dog,
    /// taller than the fox, grizzled yellow-grey and buff with a darker saddle, its ears and legs
    /// rufous, its throat and belly cream, its bushy tail hanging and tipped black
    GoldenWolf,
    /// the Egyptian mongoose (Herpestes ichneumon): long and low on short dark legs, grizzled
    /// grey-brown, its small pointed head held up to watch or down to nose the ground, its ears
    /// small and round, its tail as long as its body, trailing low behind to a black tuft
    Mongoose,
    /// the Cape hare (Lepus capensis): longer in the leg and the ear than the rabbit and higher at
    /// the shoulder, sandy grey-brown, its long ears tipped black, its tail black above and white
    /// below; hopping as the rabbit does
    CapeHare,
    /// the pied tamarin (Saguinus bicolor, sauim-de-coleira), Manaus's own monkey, found nowhere
    /// else: small, sitting up in a fork, its head bare and black, its neck, shoulders and arms
    /// white, its back and hind parts brown, its long tail hanging straight down
    Tamarin,
    /// the Guianan red howler (Alouatta macconnelli, guariba): big and heavy, coppery red, sitting
    /// hunched in a fork, its face bare and black over the bearded throat that roars at dawn, its
    /// long tail hanging and curling at its end, to grip a limb
    Howler,
    /// the squirrel monkey (Saimiri, macaco-de-cheiro): small, olive-grey with yellow-orange arms
    /// and legs, its face a white mask with a black muzzle under a dark cap, its long tail hanging
    /// to its black tip; in troops of tens in the flooded forest
    SquirrelMonkey,
    /// the three-toed sloth (Bradypus, preguiça): curled in a fork, asleep or looking out, a ball of
    /// shaggy grey-brown fur, its long arms round its knees, its small round head pale at the face
    Sloth,
    /// the red-rumped agouti (Dasyprocta leporina, cutia): a rodent on slender legs, higher at the
    /// rump, grizzled brown before and bright orange-red over its rounded rump, its small head held
    /// up to watch or down to the fallen fruit
    Agouti,
    /// the collared peccary (Pecari tajacu, caititu): a small wild pig of the forest's floor, deep at
    /// the shoulders, grizzled grey-black with a crest of longer bristles along its back and a pale
    /// collar from its shoulders down round its throat, its wedge of a head ending in the disc of
    /// its snout
    Peccary,
    /// the spectacled caiman (Caiman crocodilus, jacaretinga): long and low on its legs bent out to
    /// the sides, olive-grey and banded dark across its back and its tail, its long flat snout
    /// raised to watch or laid on the mud
    Caiman,
    /// the wildebeest (Connochaetes taurinus mearnsi), the western white-bearded one of the
    /// Serengeti's migration: high at the shoulders and sloping to the rump, slate grey and banded
    /// darker down its neck and forequarters, its broad face, its upright mane, its long tail and
    /// its legs black-brown, a beard of white hair down its throat; the cows horned as the bulls
    /// are, the horns out to the sides and then up
    Wildebeest,
    /// the plains zebra (Equus quagga boehmi, Grant's zebra): white, striped black over its back,
    /// down its sides and round its neck, the stripes broad and slanting over its haunches, its
    /// legs striped to the hooves, its upright mane and its muzzle black, its tail ending in a
    /// black switch
    Zebra,
    /// Thomson's gazelle (Eudorcas thomsonii): small and slender, sandy fawn, a broad black band
    /// along its flank from the elbow to the stifle over its white belly, its rump white and its
    /// short black tail; the bucks' horns ringed, rising back and their tips turned forward (the
    /// does' are short and thin, finer than the far view draws)
    ThomsonsGazelle,
    /// the impala (Aepyceros melampus): red-brown over its back, tan along its flanks and white
    /// beneath, a black line down the back of each thigh and the tips of its ears black; the
    /// rams' long ridged horns lyre-shaped, up, out and back, and their tips up
    Impala,
    /// the African buffalo (Syncerus caffer): heavy and deep, its head held low and its nose out;
    /// the old bulls near black, the boss of their horns across the top of the head and the horns
    /// sweeping down and out and up to their points; the cows dark brown, their horns smaller and
    /// with no boss; the calves red-brown; its broad ears drooping under the horns
    Buffalo,
    /// the Masai giraffe (Giraffa tippelskirchi): its long neck and legs, its back sloping from
    /// the high withers, cream patched with jagged chestnut down to its knees, its two horns
    /// tufted black, its tail ending in a black tassel; drawn smaller than life beside the other
    /// animals, its head among the acacias' crowns as it is (the elephant too)
    Giraffe,
    /// the African elephant (Loxodonta africana): grey-brown with the dust and the mud it bathes
    /// in, its great ears hanging against its shoulders, its trunk hanging nearly to the ground or
    /// reaching down to the grass ahead, its tusks curving forward, the cows' slender and the
    /// bulls' heavy; the bulls a fifth again as large as the cows
    Elephant,
    /// the common warthog (Phacochoerus africanus): grey and near bare, a mane of long dark
    /// bristles down its neck and back, its long flat head with warts under its eyes, the tusks
    /// curving up out of the sides of its snout; it kneels on its fore knees to graze
    Warthog,
    /// the hippopotamus (Hippopotamus amphibius): the great barrel of its body on short thick
    /// legs, purplish grey-brown and pink low on its sides and at its jaw, its eyes and its small
    /// ears high on its head, its muzzle broader than the rest of its head; out of the water to
    /// graze the banks at night
    Hippo,
    /// the lion (Panthera leo): tawny, paler at the belly and the muzzle, the backs of its round
    /// ears and the tuft of its tail black; the males an eighth again as large as the lionesses,
    /// their manes dark over the head, the neck and the chest
    Lion,
    /// the spotted hyena (Crocuta crocuta): high at the shoulders and sloping down to the rump,
    /// sandy grey-yellow with dark spots, its round ears, its dark muzzle, a short crest along its
    /// neck and back, and a short bushy tail tipped dark
    Hyena,
    /// the common ostrich, the Masai one (Struthio camelus massaicus): on its two long legs, its
    /// long bare neck and its small flat head; the cock black with white plumes at his wings and
    /// his tail, his neck and thighs pink; the hen grey-brown, her neck and legs grey
    Ostrich,
    /// the red deer (Cervus elaphus hispanicus, the Iberian one, smaller than the north's): tall
    /// and long in the leg, red-brown in summer and grey-brown in winter, its long neck darker, a
    /// pale buff patch over its rump and a short tail; the stags a twelfth again as large, their
    /// necks maned, their antlers long, thin beams back and up with a brow and a trez tine forward
    /// and a crown of three points at the top
    RedDeer,
    /// the fallow deer (Dama dama), long at Doñana: smaller than the red deer, chestnut with rows
    /// of white spots and a white line low on its flank in summer, plain grey-brown in winter,
    /// its white rump framed in black under a longer tail, black above; the bucks' antlers
    /// palmate, broad flat blades with points along their back edges
    FallowDeer,
    /// the Iberian lynx (Lynx pardinus): long in the leg and short in the body, tawny-yellow with
    /// bold black spots, its round head with a pale muzzle and a ruff hanging in two points from
    /// its cheeks, its tall ears black behind and drawn out into black tufts, its short tail
    /// tipped black
    Lynx,
    /// the badger (Meles meles): a low, broad wedge of a body on short black legs, grey above and
    /// black beneath, its pointed white head striped black from the nose back through each eye
    /// and over each small white-edged ear, its short tail grey-white
    Badger,
    /// the takhi, Przewalski's horse (Equus ferus przewalskii), back at Hustai since 1992: stocky,
    /// its barrel deep on short, stout legs and its head large, dun (paler and longer in its
    /// winter coat), its belly and its muzzle mealy pale, its legs dark below the knees, a dark
    /// line along its back, its mane short, upright and dark, with no forelock, and its tail dun
    /// at the root and dark below
    Takhi,
    /// the maral (Cervus canadensis sibiricus), the Asian wapiti of the forest-steppe: a red deer
    /// a fifth again as large as the Iberian one, greyer, its long neck dark, a big yellowish
    /// patch over its rump; the stags' antlers long beams swept back, six points to a side: a
    /// brow and a bez tine low over the face, a trez, the long royal and a fork at the top
    Maral,
    /// the tarbagan marmot (Marmota sibirica) of the steppe's slopes, which sleeps out the winter
    /// in its burrow: a low, heavy body on short dark legs, grizzled sandy buff, the top of its
    /// head darker and its muzzle pale, its small ears close to its head and its short tail dark
    /// at the end; watching, it holds its head high
    Marmot,
    /// the Mongolian gazelle, the dzeren (Procapra gutturosa) of the eastern steppe's herds:
    /// stockier than the Serengeti's gazelles, pale orange-buff in summer and paler, greyer and
    /// long-haired in winter, its belly white and a white heart over its rump round its short
    /// tail; the bucks' horns short, dark and ringed, up and back and turned in at their tips
    MongolianGazelle,
    /// the corsac (Vulpes corsac), the steppe fox: smaller than the red fox and long in the leg
    /// for its size, grey-ochre (its winter coat thick and pale grey-buff), its chin, throat and
    /// chest pale, its ears large, and its long brush tipped dark
    Corsac,
    /// the Yarkand deer (Cervus hanglu yarkandensis), the Tarim's red deer, of its poplar forests
    /// and its reeds: the Iberian red deer's size and shape, but pale, a sandy grey-fawn, greyer
    /// in its winter coat, its neck brown and a big whitish patch over its rump; the stags'
    /// antlers beams up and back with a brow and a trez tine forward and a fork at the top, four
    /// points to a side
    YarkandDeer,
    /// the goitered gazelle, the jeyran (Gazella subgutturosa) of the desert's edges and the
    /// Tarim's flats: slender and long in the leg, sandy fawn over a white belly, paler in its
    /// winter coat, its white rump round a short black tail it holds up when it runs; the bucks'
    /// horns long, black and ringed, a lyre, up and back and out, their tips turned in and
    /// forward, and their throats swollen
    GoiteredGazelle,
    /// the Svalbard reindeer (Rangifer tarandus platyrhynchus) of Adventdalen: short in the leg
    /// and stocky, its head short; grey-brown in summer, its neck, belly and rump pale, and in
    /// winter thick and pale all over; both sexes antlered, the bulls' beams up and back and
    /// forward again at their tops, a shovel of a brow tine over the face, in velvet through the
    /// summer and shed by midwinter, the cows' slender and kept through the winter
    Reindeer,
    /// the arctic fox (Vulpes lagopus): smaller than the red fox and lower, short in the leg, its
    /// muzzle short and its ears small and round, its brush thick; brown-grey above and pale
    /// beneath in summer, and white all over in winter (Svalbard's mostly the white form)
    ArcticFox,
    /// the Svalbard rock ptarmigan (Lagopus muta hyperborea), the only land bird to stay the
    /// winter: a plump grouse on short feathered legs, mottled grey-brown in summer over white
    /// wings and belly, white all over in winter; its tail black the year round
    Ptarmigan,
    /// the barnacle goose (Branta leucopsis) of Svalbard's summer: a small goose, grey and barred
    /// black and white over its back, pale beneath; its neck and breast black and its face white,
    /// under a black crown
    BarnacleGoose,
    /// the sambar (Rusa unicolor), the largest of India's deer and the commonest large one of
    /// Tadoba's forest: a maral's size, coarse-haired and dark grey-brown all over, a little
    /// rufous at the rump, the stags darker and maned about the neck; the stags' antlers thick and
    /// rugged, a brow tine forward and a fork at the top of each beam, three points to a side
    Sambar,
    /// the gaur (Bos gaurus), the Indian bison, the largest of the wild cattle: deep and high at
    /// the shoulders, the ridge of its spine over them falling to the middle of its back; the
    /// bulls near black, the cows dark brown and the calves golden brown; white stockings below
    /// the knees, an ash-grey brow between the horns and a pale muzzle; the horns out from the
    /// sides of the brow and curving up and in, pale with dark points
    Gaur,
    /// the sloth bear (Melursus ursinus): shaggy and black, its long coat a mane over its
    /// shoulders, its long muzzle pale grey, its ears big and shaggy, and a pale V on its chest
    SlothBear,
    /// the northern plains grey langur (Semnopithecus entellus), Hanuman's: a long-limbed monkey,
    /// grey above and paler beneath, its head pale about its black face, its hands and feet black;
    /// walking on all fours, its long tail held up in an arch over its back
    Langur,
    /// the Bactrian camel (Camelus bactrianus, and the wild camel of the Gobi and the Lop Nur,
    /// C. ferus): high on its long legs, its long neck forward and down from its chest and up
    /// again to its head, two humps on its back; brown, thick and darker in winter, when long dark
    /// hair hangs from its throat and its forearms and stands on its humps and its crown, and
    /// moulting to a shorter, paler coat in summer
    BactrianCamel,
    /// the dromedary (Camelus dromedarius), of the Sahara, Arabia and the Horn of Africa, and
    /// feral in Australia's deserts: the Bactrian's shape, a little higher on its longer legs,
    /// with one hump in the middle of its back; sandy fawn, short-haired the year round
    Dromedary,
    /// the American bison (Bison bison), of the plains and the northern forests: its great head
    /// held low under a mop of long hair, a beard at its chin, a hump high over its shoulders and
    /// its back falling to a small rump; a cape of long dark hair over its head, hump and
    /// forelegs to their knees, its hindquarters paler and short-haired, the more so as it sheds
    /// in summer; its short black horns curving up; the bulls larger, the calves red-brown
    Bison,
    /// the wisent (Bison bonasus), the European bison of Białowieża and the Caucasus: the
    /// bison's shape on longer legs, its hump lower, its head carried higher, its horns longer and
    /// turned forward, its coat more of a piece and its beard and chaps slighter
    Wisent,
    /// the musk ox (Ovibos moschatus), of the Arctic's tundra: low and broad, its coat of long
    /// dark guard hair hanging in a skirt nearly to the ground, a hump over its shoulders and a
    /// pale saddle behind it, its short legs pale below the skirt; its head held low, the horns
    /// down beside its face and hooking out and up at their points, the bull's meeting in a boss
    /// across his brow
    MuskOx,
    /// the guanaco (Lama guanicoe), of the Andes, Patagonia and the Atacama's edges: slender, on
    /// long thin legs, its long neck upright and its small head grey-black, its ears long and
    /// pointed; cinnamon above and white beneath and down the front of its neck, its short tail
    /// held down
    Guanaco,
    /// the vicuña (Vicugna vicugna), of the high Andes' grasslands: the guanaco's shape a sixth
    /// smaller, a paler cinnamon to its face, with a bib of long white hair on its chest
    Vicuna,
    /// the grey wolf (Canis lupus), of the northern forests, the tundra and the steppes: the
    /// golden wolf's lanky shape a third again as large, its ears the shorter for its size;
    /// grizzled grey over tawny legs, a darker saddle, its
    /// face and its underparts pale, its tail hanging and tipped black; paler and thicker in
    /// winter
    Wolf,
    /// the brown bear (Ursus arctos), of Eurasia's forests and North America's west and north,
    /// the grizzly among them: massive, on thick legs, the hump of its shoulders' muscle high over
    /// them and its rump lower; its broad head high at the brow over its muzzle, its ears
    /// small and round; brown, grizzled paler over the hump and the shoulders, its legs darker
    BrownBear,
    /// the American black bear (Ursus americanus), of North America's forests: smaller than the
    /// brown bear and with no hump, its rump as high as its shoulders, its face straight and its
    /// ears larger and more upright; black, its muzzle tan
    BlackBear,
    /// the puma (Puma concolor), the cougar or mountain lion, from the Yukon to Patagonia: a long,
    /// slender cat, its back rising to its rump, its head small and round; plain tawny grey-brown,
    /// white at the muzzle, the chin and under the belly, black at the sides of the muzzle and
    /// the backs of the ears; its long thick tail hanging low and turned up at its black tip; the
    /// kittens spotted black
    Puma,
    /// the mountain hare (Lepus timidus), of the boreal forest, the tundra and the uplands from
    /// Scandinavia and Scotland to the Pacific, and the arctic hare (L. arcticus), its sister of
    /// North America's tundra, drawn as it: the Cape hare's shape a ninth again as large, its ears
    /// shorter and tipped black; grey-brown in summer and white in winter, its tail white the year
    /// round; hopping as the rabbit does
    MountainHare,
    /// the snowshoe hare (Lepus americanus), of North America's boreal forest: a little smaller
    /// than the Cape hare, its ears short and dark at their tips, its hind feet long and broad,
    /// the snowshoes it runs over the snow on; rusty grey-brown in summer, its feet pale, and
    /// white in winter; hopping as the rabbit does
    SnowshoeHare,
    /// the brown lemming (Lemmus sibiricus and L. trimucronatus), of the tundra of Siberia and
    /// North America: a small round vole on short legs, its ears in its fur and its tail a stub;
    /// grey over its head and shoulders and chestnut behind; the same the year round, under the
    /// snow in winter
    Lemming,
    /// the Norway lemming (Lemmus lemmus), of the fells of Scandinavia and the Kola: the brown
    /// lemming's shape, black over its head and shoulders and in a stripe down its back, and
    /// yellow-brown behind
    NorwayLemming,
    /// the collared lemming (Dicrostonyx), of the Arctic's drier tundra and its islands: the brown
    /// lemming's shape, grey, a black stripe down its back and a rusty collar at its throat in
    /// summer, and white all over in winter, the only rodent that turns white
    CollaredLemming,
    /// the common crane (Grus grus), of the mires and the wet forests of Europe and northern Asia
    /// in summer and the open fields and wetlands of Iberia, North Africa and the south in winter:
    /// tall on its long black legs, ash grey, its long neck and its head black, a white stripe
    /// from behind the eye down the side of the neck, a red patch on its crown; its tertials a
    /// bushy bustle drooping over its tail, tipped black, and the black of its primaries under it
    Crane,
    /// the sandhill crane (Antigone canadensis), of North America's tundra, mires and prairies:
    /// the common crane's shape a little smaller, grey all over, its forehead and crown bare and
    /// red over a pale cheek; in summer stained rusty brown from the iron of the mud it preens
    /// into its feathers, grey again after its moult
    SandhillCrane,
    /// the sarus crane (Antigone antigone), of the wetlands and the fields of India, Indochina and
    /// northern Australia, the tallest bird that flies, and the brolga of Australia drawn as it:
    /// the common crane's shape a third again as large, pale grey, its head and the top of its
    /// neck bare and red under a pale grey-green crown, its legs pink
    Sarus,
    /// the demoiselle crane (Grus virgo), of the steppes and the semi-deserts of Central Asia and
    /// Mongolia: the smallest crane, blue-grey, its head and its neck black, long black plumes
    /// hanging over its breast, and long white tufts streaming back from behind its eyes; its bill
    /// short and its tertials long and drooping, grey
    DemoiselleCrane,
    /// the grey crowned crane (Balearica regulorum), of the wet grasslands and the marshes of
    /// eastern and southern Africa: slate grey, a broad white panel along its folded wing and its
    /// tertials golden-brown, its neck pale grey; its face white under a black forehead, red above
    /// the white, a red wattle at its throat, and a crown of stiff golden bristles over it
    CrownedCrane,
    /// the white stork (Ciconia ciconia), of the open farmland and the wet meadows of Europe, North
    /// Africa and western Asia in summer and Africa's savannas in winter: tall, white, the back
    /// half of its folded wings black and their tips over its tail, its long straight bill red and
    /// its legs red; the feathers of its lower neck shaggy
    WhiteStork,
    /// the marabou (Leptoptilos crumenifer), of Africa's savannas, its rivers and its towns, and
    /// the lesser adjutant of South Asia's wetlands drawn as it: hunched, its back and wings dark
    /// slate and its underparts white, its head and its neck bare and pink with a white ruff at
    /// their foot and a pink pouch hanging from its throat, its bill huge and pale, its legs grey
    Marabou,
    /// the jabiru (Jabiru mycteria), of the marshes and the flooded savannas of South and Central
    /// America: tall, white, its head and its long neck bare and black and a band of red skin at
    /// the neck's foot, its huge black bill a little upturned, its legs black
    Jabiru,
    /// the great bustard (Otis tarda), of the open steppes and the dry plains of Iberia, central
    /// Europe and Asia: heavy on its stout legs, its back golden-brown barred black over a white
    /// belly, white along its folded wing, its thick neck and its head pale blue-grey, its tail
    /// short; the male far heavier, a chestnut band over his breast and in spring white whiskers
    /// out from his chin
    GreatBustard,
    /// the kori bustard (Ardeotis kori), of the dry grasslands and the savannas of eastern and
    /// southern Africa, and the Australian bustard drawn as it: tall and heavy, grey-brown over a
    /// white belly, its thick neck finely barred grey, a black crest at the back of its crown over
    /// a white brow, a black and white chequer at the bend of its wing; the male the larger
    KoriBustard,
    /// the houbara (Chlamydotis), of the deserts and the semi-deserts from North Africa to the
    /// Tarim and Mongolia: small for a bustard, sandy buff over a white belly, a black and white
    /// ruff down the sides of its neck and a small crest
    Houbara,
    /// the greater rhea (Rhea americana), of the grasslands and the savannas of South America east
    /// of the Andes: tall on its long grey legs, grey-brown, its loose wing plumes hanging over its
    /// body as a cloak, its neck feathered and its head small and flat, black at the foot of its
    /// neck
    Rhea,
    /// the lesser rhea (Rhea pennata, Darwin's rhea), of Patagonia and the high Andes: smaller, brown, the tips of
    /// its feathers white, so that its back and its cloak are spotted white
    LesserRhea,
    /// the emu (Dromaius novaehollandiae), of Australia's open woods and grasslands: tall on its
    /// long, stout grey legs, its rounded body shaggy with drooping, hair-like dark brown feathers
    /// parted along its back, its neck and head dark and its throat bare and blue-grey
    Emu,
    /// the wild turkey (Meleagris gallopavo), of North America's woods and their clearings: the
    /// tom large, dark bronze, his wings barred white, his tail chestnut-tipped, a black beard on
    /// his breast, his bare head blue and red and his wattle red, his tail spread in a fan as he
    /// struts; the hen smaller and brown, her head grey-blue
    Turkey,
    /// the common pheasant (Phasianus colchicus), of the fields, woods' edges and reed beds of Asia
    /// from the Caucasus to China and Japan (the green pheasant drawn as it), and of Europe's and
    /// North America's, set down there: the cock copper-chestnut, his head dark green with a red
    /// face and ear tufts over a white collar, his long pointed tail barred; the hen mottled buff
    /// brown, her tail shorter
    Pheasant,
    /// the Indian peafowl (Pavo cristatus), of India's dry forests and their clearings: the peacock
    /// blue at his neck and his breast under a fan of a crest, his back barred and his wings
    /// chestnut, his long bronze-green train trailing behind him, its eyes dark blue; the peahen
    /// brown, her lower neck green, her tail short
    Peafowl,
    /// the red junglefowl (Gallus gallus), of the forests' edges and the bamboo of India's north
    /// and east, Indochina and the islands: the cock's hackles golden-orange, his back dark red,
    /// his breast black and his long black-green tail arching in sickles, his comb and wattles red
    /// and his ear white; the hen brown and small of comb
    Junglefowl,
    /// the beaver (Castor fiber of Europe and northern Asia, and Castor canadensis of North
    /// America drawn as it), of the rivers, the lakes and the streams of the forests: stout and
    /// hunched on its short legs, highest at the hips, rich brown, its feet and its small round
    /// ears dark, its broad blunt head low, and behind it its tail, a broad flat paddle, black and
    /// scaly
    Beaver,
    /// the ring-tailed lemur (Lemur catta), of the dry forests and the spiny bush of
    /// Madagascar's south and south-west: on all fours on the ground, grey-brown above and white
    /// beneath, its face white with black about its eyes and its pointed muzzle black, its ears
    /// pale; its long tail up over its back as it walks, ringed black and white to its black tip
    RingTailedLemur,
    /// the brown lemurs (Eulemur: the common brown lemur of Madagascar's eastern rainforest and
    /// its north-west's dry forest, and the red-fronted lemur of its west drawn as it): on all
    /// fours, brown, its face and its muzzle dark, a pale ruff of its cheeks either side, its long
    /// bushy tail hanging low behind it, darker to its end
    BrownLemur,
    /// the huemul (Hippocamelus bisulcus), the south Andean deer of Patagonia's forests and
    /// mountain slopes: stocky on its short legs, grey-brown and a little greyer in its long
    /// winter coat, white at its throat and under its short tail, its ears large, and the black of
    /// its muzzle running up its face in a Y between its eyes; the bucks' antlers short and forked
    /// once, a tine forward and the beam on, up and back
    Huemul,
    /// the southern pudú (Pudu puda), the smallest of the deer, of the dense temperate rainforest
    /// and the bamboo of Chile's south and Argentina's west: round on its short legs, its back
    /// arched over its rump, red-brown, its muzzle darker and its ears small and round; the
    /// bucks' antlers short spikes back over the head
    Pudu,
    /// the greylag goose (Anser anser) of the lakes, the marshes and the fields of Europe and
    /// central Asia, the farmyard goose's wild stock: large and grey-brown all over, its folded
    /// wing darker over a white line along its flank, paler beneath and white under its tail; its
    /// thick bill orange and its legs pink
    Greylag,
    /// the Canada goose (Branta canadensis) of North America's lakes, rivers and fields (and
    /// Britain's, brought from there): the largest of the geese, brown above and pale on the
    /// breast, white under its tail and its short tail black; its long neck and its head black,
    /// a white chinstrap across its cheeks; its bill and legs black
    CanadaGoose,
    /// the swan goose (Anser cygnoides) of the lakes and rivers of Mongolia and the Amur, the
    /// Chinese farmyard goose's wild stock: large and brown, its long slender neck dark brown down
    /// the back from its crown and pale fawn in front, its breast pale buff; its long bill black
    /// and its legs orange
    SwanGoose,
    /// the western capercaillie (Tetrao urogallus) of the old pine and spruce forests from
    /// Scotland and Scandinavia to Siberia, and the black-billed capercaillie of Siberia's larches
    /// (T. urogalloides) drawn as it: the largest of the grouse on the ptarmigan's shape, the cock
    /// slate-black, his breast glossed green and his wings brown, a red brow over his eye and a
    /// shaggy beard at his throat, his pale bill hooked; his long round tail fanned up behind him
    /// as he stands to display; the hen a third smaller, barred brown and black, her breast a
    /// plain rufous
    Capercaillie,
    /// the black grouse (Lyrurus tetrix) of the forests' edges, the bogs and the heaths from
    /// Britain to Siberia: the cock blue-black, a white bar on his wing and white under his tail,
    /// his outer tail feathers curled out to each side in a lyre, a red brow over his eye; the
    /// hen smaller, grey-brown, barred and with a forked tail
    BlackGrouse,
    /// the hazel grouse (Tetrastes bonasia) of the thick spruce and the mixed woods from France to
    /// the Pacific: small and plump, grey-brown mottled over its back, its wings rusty, its breast
    /// pale and spotted, a black band across the end of its grey tail and (the cock's) a black
    /// throat in a white edge
    HazelGrouse,
    /// the ruffed grouse (Bonasa umbellus) of North America's aspen, birch and mixed woods, from
    /// Alaska to the Appalachians: the hazel grouse's shape larger, grey-brown barred, a ruff of
    /// black feathers at each side of its neck and its long tail fanned, with a broad black band
    /// across its end
    RuffedGrouse,
    /// the spruce grouse (Canachites canadensis) of North America's spruce and pine forests across
    /// the boreal north: the cock slate grey, his throat and breast black, his flanks spotted
    /// white, a red comb over his eye and his black tail tipped rusty; the hen barred brown
    SpruceGrouse,
    /// the red-crowned crane (Grus japonensis) of the Amur's and the Ussuri's marshes, and of
    /// Hokkaido the year round: the common crane's shape larger, white, its neck black but for a
    /// broad white band from behind its eye down its nape, its tertials' bustle black over its
    /// white tail, its crown bare and red
    RedCrownedCrane,
    /// the blue crane (Grus paradisea) of South Africa's grasslands and the Karoo, its national
    /// bird: the common crane's shape, pale blue-grey all over, its head large and its crown pale,
    /// its long dark grey tertials trailing behind it near to the ground
    BlueCrane,
    /// the khulan (Equus hemionus), the wild ass of the Gobi's and Central Asia's deserts and dry
    /// steppes: on the takhi's shape, slighter, its legs longer, its ears long, sandy fawn over
    /// white, its belly, its legs, its throat and its muzzle white, a dark stripe along its back,
    /// its short mane and its tail's tuft dark; greyer and longer-haired in winter
    Khulan,
    /// the kiang (Equus kiang) of the Tibetan plateau's high cold steppe, the largest wild ass:
    /// the khulan's shape a little larger, chestnut red over white, the white sharply bounded and
    /// higher up its flanks and its neck; darker brown and thicker-coated in winter
    Kiang,
    /// the sheep (Ovis aries) of the game's pastures: a deep fleece on short thin legs, its small
    /// head low on a short neck and its ears out to the sides, a stub of a tail; its fleece short
    /// and white in summer, once it is shorn, and long, round and cream in winter; two in three
    /// white-faced and the rest dark in the face and the legs. The lambs white and long-legged
    Sheep,
    /// the cattle (Bos taurus) of the game's pastures: a cow, long and flat-backed on short legs,
    /// her udder between the hind ones, her horns short and turned up; one in three red all over,
    /// one red and white (white-faced, and white along her back and under her belly) and one black
    /// and white in patches. The calves as their mothers, without horns or udder
    Cattle,
}

impl Form {
    pub const ALL: [Form; 113] = [
        Form::Moose,
        Form::RoeDeer,
        Form::Fox,
        Form::Otter,
        Form::Capybara,
        Form::WhiteTailedDeer,
        Form::Raccoon,
        Form::Chital,
        Form::WildBoar,
        Form::Macaque,
        Form::Tiger,
        Form::FishingCat,
        Form::WaterMonitor,
        Form::Kangaroo,
        Form::SwampWallaby,
        Form::Koala,
        Form::Wombat,
        Form::Echidna,
        Form::Rabbit,
        Form::GoldenWolf,
        Form::Mongoose,
        Form::CapeHare,
        Form::Tamarin,
        Form::Howler,
        Form::SquirrelMonkey,
        Form::Sloth,
        Form::Agouti,
        Form::Peccary,
        Form::Caiman,
        Form::Wildebeest,
        Form::Zebra,
        Form::ThomsonsGazelle,
        Form::Impala,
        Form::Buffalo,
        Form::Giraffe,
        Form::Elephant,
        Form::Warthog,
        Form::Hippo,
        Form::Lion,
        Form::Hyena,
        Form::Ostrich,
        Form::RedDeer,
        Form::FallowDeer,
        Form::Lynx,
        Form::Badger,
        Form::Takhi,
        Form::Maral,
        Form::Marmot,
        Form::MongolianGazelle,
        Form::Corsac,
        Form::YarkandDeer,
        Form::GoiteredGazelle,
        Form::Reindeer,
        Form::ArcticFox,
        Form::Ptarmigan,
        Form::BarnacleGoose,
        Form::Sambar,
        Form::Gaur,
        Form::SlothBear,
        Form::Langur,
        Form::BactrianCamel,
        Form::Dromedary,
        Form::Bison,
        Form::Wisent,
        Form::MuskOx,
        Form::Guanaco,
        Form::Vicuna,
        Form::Wolf,
        Form::BrownBear,
        Form::BlackBear,
        Form::Puma,
        Form::MountainHare,
        Form::SnowshoeHare,
        Form::Lemming,
        Form::NorwayLemming,
        Form::CollaredLemming,
        Form::Crane,
        Form::SandhillCrane,
        Form::Sarus,
        Form::DemoiselleCrane,
        Form::CrownedCrane,
        Form::WhiteStork,
        Form::Marabou,
        Form::Jabiru,
        Form::GreatBustard,
        Form::KoriBustard,
        Form::Houbara,
        Form::Rhea,
        Form::LesserRhea,
        Form::Emu,
        Form::Turkey,
        Form::Pheasant,
        Form::Peafowl,
        Form::Junglefowl,
        Form::Beaver,
        Form::RingTailedLemur,
        Form::BrownLemur,
        Form::Huemul,
        Form::Pudu,
        Form::Greylag,
        Form::CanadaGoose,
        Form::SwanGoose,
        Form::Capercaillie,
        Form::BlackGrouse,
        Form::HazelGrouse,
        Form::RuffedGrouse,
        Form::SpruceGrouse,
        Form::RedCrownedCrane,
        Form::BlueCrane,
        Form::Khulan,
        Form::Kiang,
        Form::Sheep,
        Form::Cattle,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Form::Moose => "moose",
            Form::RoeDeer => "roe deer",
            Form::Fox => "fox",
            Form::Otter => "otter",
            Form::Capybara => "capybara",
            Form::WhiteTailedDeer => "white-tailed deer",
            Form::Raccoon => "raccoon",
            Form::Chital => "chital",
            Form::WildBoar => "wild boar",
            Form::Macaque => "rhesus macaque",
            Form::Tiger => "tiger",
            Form::FishingCat => "fishing cat",
            Form::WaterMonitor => "water monitor",
            Form::Kangaroo => "eastern grey kangaroo",
            Form::SwampWallaby => "swamp wallaby",
            Form::Koala => "koala",
            Form::Wombat => "common wombat",
            Form::Echidna => "echidna",
            Form::Rabbit => "rabbit",
            Form::GoldenWolf => "golden wolf",
            Form::Mongoose => "egyptian mongoose",
            Form::CapeHare => "cape hare",
            Form::Tamarin => "pied tamarin",
            Form::Howler => "red howler",
            Form::SquirrelMonkey => "squirrel monkey",
            Form::Sloth => "sloth",
            Form::Agouti => "agouti",
            Form::Peccary => "collared peccary",
            Form::Caiman => "spectacled caiman",
            Form::Wildebeest => "wildebeest",
            Form::Zebra => "plains zebra",
            Form::ThomsonsGazelle => "thomson's gazelle",
            Form::Impala => "impala",
            Form::Buffalo => "african buffalo",
            Form::Giraffe => "masai giraffe",
            Form::Elephant => "african elephant",
            Form::Warthog => "warthog",
            Form::Hippo => "hippopotamus",
            Form::Lion => "lion",
            Form::Hyena => "spotted hyena",
            Form::Ostrich => "ostrich",
            Form::RedDeer => "red deer",
            Form::FallowDeer => "fallow deer",
            Form::Lynx => "iberian lynx",
            Form::Badger => "badger",
            Form::Takhi => "takhi",
            Form::Maral => "maral",
            Form::Marmot => "marmot",
            Form::MongolianGazelle => "mongolian gazelle",
            Form::Corsac => "corsac",
            Form::YarkandDeer => "yarkand deer",
            Form::GoiteredGazelle => "goitered gazelle",
            Form::Reindeer => "reindeer",
            Form::ArcticFox => "arctic fox",
            Form::Ptarmigan => "ptarmigan",
            Form::BarnacleGoose => "barnacle goose",
            Form::Sambar => "sambar",
            Form::Gaur => "gaur",
            Form::SlothBear => "sloth bear",
            Form::Langur => "grey langur",
            Form::BactrianCamel => "bactrian camel",
            Form::Dromedary => "dromedary",
            Form::Bison => "bison",
            Form::Wisent => "wisent",
            Form::MuskOx => "musk ox",
            Form::Guanaco => "guanaco",
            Form::Vicuna => "vicuña",
            Form::Wolf => "wolf",
            Form::BrownBear => "brown bear",
            Form::BlackBear => "black bear",
            Form::Puma => "puma",
            Form::MountainHare => "mountain hare",
            Form::SnowshoeHare => "snowshoe hare",
            Form::Lemming => "lemming",
            Form::NorwayLemming => "norway lemming",
            Form::CollaredLemming => "collared lemming",
            Form::Crane => "crane",
            Form::SandhillCrane => "sandhill crane",
            Form::Sarus => "sarus crane",
            Form::DemoiselleCrane => "demoiselle crane",
            Form::CrownedCrane => "crowned crane",
            Form::WhiteStork => "white stork",
            Form::Marabou => "marabou",
            Form::Jabiru => "jabiru",
            Form::GreatBustard => "great bustard",
            Form::KoriBustard => "kori bustard",
            Form::Houbara => "houbara",
            Form::Rhea => "rhea",
            Form::LesserRhea => "lesser rhea",
            Form::Emu => "emu",
            Form::Turkey => "wild turkey",
            Form::Pheasant => "pheasant",
            Form::Peafowl => "peafowl",
            Form::Junglefowl => "junglefowl",
            Form::Beaver => "beaver",
            Form::RingTailedLemur => "ring-tailed lemur",
            Form::BrownLemur => "brown lemur",
            Form::Huemul => "huemul",
            Form::Pudu => "pudú",
            Form::Greylag => "greylag goose",
            Form::CanadaGoose => "Canada goose",
            Form::SwanGoose => "swan goose",
            Form::Capercaillie => "capercaillie",
            Form::BlackGrouse => "black grouse",
            Form::HazelGrouse => "hazel grouse",
            Form::RuffedGrouse => "ruffed grouse",
            Form::SpruceGrouse => "spruce grouse",
            Form::RedCrownedCrane => "red-crowned crane",
            Form::BlueCrane => "blue crane",
            Form::Khulan => "khulan",
            Form::Kiang => "kiang",
            Form::Sheep => "sheep",
            Form::Cattle => "cattle",
        }
    }

    /// Whether its males carry antlers, which are shed in winter: the moose's bulls and the deer's
    /// bucks and stags, and the reindeer's bulls (its cows, drawn apart from them by their slighter
    /// antlers, keep theirs through the winter), and the huemul's and the pudú's bucks.
    pub fn antlered(self) -> bool {
        matches!(self, Form::Moose | Form::RoeDeer | Form::WhiteTailedDeer | Form::Chital | Form::RedDeer | Form::FallowDeer | Form::Maral | Form::YarkandDeer | Form::Reindeer | Form::Sambar | Form::Huemul | Form::Pudu)
    }

    /// Whether its males are drawn otherwise than its females (`Animal::male`): those with antlers,
    /// the wild boar with his tusks, and the grey kangaroo's big males, a third as large again as
    /// the females; in the Serengeti the gazelle's bucks and the impala's rams with their horns,
    /// the buffalo's bulls with the boss of theirs, the elephant's bulls, larger and with heavier
    /// tusks, the lions with their manes and the ostrich's cocks in black and white; at Hustai the
    /// Mongolian gazelle's bucks with their horns, at the Tarim the goitered gazelle's, with
    /// their horns and their swollen throats, and at Tadoba the gaur's bulls, near black and
    /// heavier of horn than the brown cows; and the bison's and the wisent's bulls, larger and
    /// heavier of horn, and the musk ox's, larger, their horns meeting in a boss across the brow;
    /// and of the birds, the bustards' males, far larger, the great bustard's with his chestnut
    /// breast and his whiskers, the turkey's tom with his beard and his fan, the pheasant's cock,
    /// the peacock with his train and the junglefowl's cock with his comb and his sickles; and of
    /// the grouse, the capercaillie's cock, slate-black and far larger, the black grouse's, blue-
    /// black with his lyre, and the spruce grouse's, slate grey and black.
    pub fn males_apart(self) -> bool {
        self.antlered()
            || matches!(
                self,
                Form::WildBoar
                    | Form::Kangaroo
                    | Form::ThomsonsGazelle
                    | Form::Impala
                    | Form::Buffalo
                    | Form::Elephant
                    | Form::Lion
                    | Form::Ostrich
                    | Form::MongolianGazelle
                    | Form::GoiteredGazelle
                    | Form::Gaur
                    | Form::Bison
                    | Form::Wisent
                    | Form::MuskOx
                    | Form::GreatBustard
                    | Form::KoriBustard
                    | Form::Turkey
                    | Form::Pheasant
                    | Form::Peafowl
                    | Form::Junglefowl
                    | Form::Capercaillie
                    | Form::BlackGrouse
                    | Form::SpruceGrouse
            )
    }

    /// Whether it hops (`Animal::stride` is a hop's): the kangaroo, the wallaby, the rabbit and the
    /// hares.
    pub fn hops(self) -> bool {
        matches!(self, Form::Kangaroo | Form::SwampWallaby | Form::Rabbit | Form::CapeHare | Form::MountainHare | Form::SnowshoeHare)
    }

    /// Whether it sits up in a tree's fork and never walks (the showcase sets it in one of the
    /// forks of the trees it lives in, flora.rs `Form::perch`): the koala in the gums; the Amazon's
    /// monkeys and its sloth in the canopy's trees and the flooded forest's. Its feet are a little
    /// under the fork, as another's are under the ground; a monkey's tail hangs below it.
    pub fn perches(self) -> bool {
        matches!(self, Form::Koala | Form::Tamarin | Form::Howler | Form::SquirrelMonkey | Form::Sloth)
    }

    /// Whether it flies over the land it keeps now and then, and is drawn in flight
    /// (`Animal::flying`): the cranes, the storks and the geese (Next 2 of Lexi's lists of 17
    /// December 2026).
    pub fn flies(self) -> bool {
        matches!(
            self,
            Form::Crane | Form::SandhillCrane | Form::Sarus | Form::DemoiselleCrane | Form::CrownedCrane | Form::RedCrownedCrane | Form::BlueCrane | Form::WhiteStork | Form::Marabou | Form::Jabiru | Form::BarnacleGoose | Form::Greylag | Form::CanadaGoose | Form::SwanGoose
        )
    }

    /// For one that flies (`flies`), how many times a second it beats its wings in flight: a goose
    /// quickly, a crane more slowly, a stork the most slowly of them (the showcase's roam.rs).
    pub fn wingbeats(self) -> f32 {
        match self {
            Form::BarnacleGoose | Form::Greylag | Form::CanadaGoose | Form::SwanGoose => 3.5,
            Form::WhiteStork | Form::Marabou | Form::Jabiru => 1.7,
            _ => 2.2,
        }
    }

    /// For one that sits in the trees (`perches`), how far its back is behind its feet, at size
    /// 1: the showcase sets it this much further out from the stem's side, its back against it.
    pub fn seat(self) -> f32 {
        if self.perches() { SEAT } else { 0.0 }
    }

    pub fn named(name: &str) -> Option<Form> {
        Form::ALL.into_iter().find(|f| f.name() == name)
    }

    /// About how long a grown one is, nose to tail, as drawn: how far apart a group stands, and
    /// how far it walks in a step.
    pub fn length(self) -> f32 {
        LARGER
            * match self {
                Form::Moose => 0.042,
                Form::RoeDeer => 0.02,
                Form::Fox => 0.021,
                Form::Otter => 0.02,
                Form::Capybara => 0.021,
                Form::WhiteTailedDeer => 0.027,
                Form::Raccoon => 0.016,
                Form::Chital => 0.025,
                Form::WildBoar => 0.022,
                Form::Macaque => 0.013,
                Form::Tiger => 0.037,
                Form::FishingCat => 0.018,
                Form::WaterMonitor => 0.031,
                Form::Kangaroo => 0.021,
                Form::SwampWallaby => 0.0142,
                Form::Koala => 0.0056,
                Form::Wombat => 0.0136,
                Form::Echidna => 0.0058,
                Form::Rabbit => 0.0064,
                Form::GoldenWolf => 0.024,
                Form::Mongoose => 0.02,
                Form::CapeHare => 0.0076,
                Form::Tamarin => 0.0036,
                Form::Howler => 0.0058,
                Form::SquirrelMonkey => 0.004,
                Form::Sloth => 0.0063,
                Form::Agouti => 0.0103,
                Form::Peccary => 0.0149,
                Form::Caiman => 0.029,
                Form::Wildebeest => 0.032,
                Form::Zebra => 0.035,
                Form::ThomsonsGazelle => 0.02,
                Form::Impala => 0.027,
                Form::Buffalo => 0.041,
                Form::Giraffe => 0.035,
                // (a cow's: a bull is a fifth again as long)
                Form::Elephant => 0.046,
                Form::Warthog => 0.025,
                Form::Hippo => 0.046,
                // (a lioness's: a male is an eighth again as long)
                Form::Lion => 0.038,
                Form::Hyena => 0.027,
                Form::Ostrich => 0.021,
                // (a hind's: a stag is a twelfth again as long)
                Form::RedDeer => 0.031,
                Form::FallowDeer => 0.025,
                Form::Lynx => 0.019,
                Form::Badger => 0.0148,
                Form::Takhi => 0.033,
                // (a hind's, a fifth again as long as the Iberian red deer's: a stag is a twelfth
                // again as long as she is)
                Form::Maral => 0.038,
                Form::Marmot => 0.0105,
                Form::MongolianGazelle => 0.021,
                Form::Corsac => 0.019,
                // (a hind's, as the Iberian red deer's)
                Form::YarkandDeer => 0.031,
                Form::GoiteredGazelle => 0.02,
                // (a cow's: a bull's antlers reach a little further forward)
                Form::Reindeer => 0.025,
                Form::ArcticFox => 0.018,
                Form::Ptarmigan => 0.0058,
                Form::BarnacleGoose => 0.0106,
                // (a hind's, as the maral's: a stag is a twelfth again as long)
                Form::Sambar => 0.038,
                // (a cow's: a bull is an eighth again as long)
                Form::Gaur => 0.04,
                Form::SlothBear => 0.019,
                // (its long tail up over its back)
                Form::Langur => 0.0165,
                Form::BactrianCamel => 0.046,
                Form::Dromedary => 0.046,
                // (a cow's: a bull is a seventh again as long)
                Form::Bison => 0.033,
                Form::Wisent => 0.033,
                // (a cow's: a bull is a tenth again as long)
                Form::MuskOx => 0.027,
                Form::Guanaco => 0.026,
                Form::Vicuna => 0.022,
                Form::Wolf => 0.031,
                Form::BrownBear => 0.025,
                Form::BlackBear => 0.02,
                // (its long tail hanging low behind)
                Form::Puma => 0.033,
                Form::MountainHare => 0.0076 * MOUNTAIN_HARE,
                Form::SnowshoeHare => 0.0076 * SNOWSHOE_HARE,
                Form::Lemming | Form::NorwayLemming | Form::CollaredLemming => 0.0042,
                // the birds, bill to tail: the cranes', the storks', the bustards' (a male's: a
                // female is drawn smaller), the ratites', the turkey's (the hen's, as long as her
                // tom strutting), and the fowl's (a cock's, the peacock's train and the pheasant's
                // and the junglefowl's tails behind them)
                Form::Crane => 0.017,
                Form::SandhillCrane => 0.017 * SANDHILL,
                Form::Sarus => 0.017 * SARUS,
                Form::DemoiselleCrane => 0.017 * DEMOISELLE,
                Form::CrownedCrane => 0.017 * CROWNED,
                Form::WhiteStork => 0.016,
                Form::Marabou => 0.016 * MARABOU,
                Form::Jabiru => 0.016 * JABIRU,
                Form::GreatBustard | Form::KoriBustard => 0.0165,
                Form::Houbara => 0.0084,
                Form::Rhea => 0.017,
                Form::LesserRhea => 0.017 * LESSER_RHEA,
                Form::Emu => 0.017 * EMU,
                Form::Turkey => 0.015,
                Form::Pheasant => 0.0132,
                Form::Peafowl => 0.027,
                Form::Junglefowl => 0.0114,
                // the eleventh of the missing biota: the beaver with its paddle, the lemurs with
                // their tails, the ring-tailed lemur's up over its back, and the huemul and the
                // pudú
                Form::Beaver => 0.021,
                Form::RingTailedLemur => 0.0164,
                Form::BrownLemur => 0.0183,
                Form::Huemul => 0.026,
                Form::Pudu => 0.0124,
                // (the barnacle goose's at their sizes, the swan goose's long neck and bill
                // reaching a little further forward)
                Form::Greylag => 0.0116 * GREYLAG,
                Form::CanadaGoose => 0.0118 * CANADA_GOOSE,
                Form::SwanGoose => 0.0125 * SWAN_GOOSE,
                // the grouse, bill to tail, on the ptarmigan's shape: the cocks' where they are
                // drawn apart (a hen is drawn smaller), the capercaillie's cock his tail fanned
                Form::Capercaillie => 0.0058 * CAPERCAILLIE,
                Form::BlackGrouse => 0.0058 * BLACK_GROUSE,
                Form::HazelGrouse => 0.0058 * HAZEL_GROUSE,
                Form::RuffedGrouse => 0.0058 * RUFFED_GROUSE,
                Form::SpruceGrouse => 0.0058 * SPRUCE_GROUSE,
                Form::RedCrownedCrane => 0.017 * RED_CROWNED,
                Form::BlueCrane => 0.017 * BLUE_CRANE,
                Form::Khulan => 0.033 * KHULAN,
                Form::Kiang => 0.033 * KIANG,
                Form::Sheep => 0.0185 * FARM,
                Form::Cattle => 0.0315 * FARM,
            }
    }
}

/// An animal of the Serengeti smaller than this (`Animal::size`) is young: its horns, its tail
/// and whatever else of it is finer than the far view draws at its size are left out (scale.rs),
/// as a piglet's tail is (`PIGLET`). The showcase draws its grown ones at 0.9 and larger.
pub const YOUNG: f32 = 0.8;

/// A wild boar smaller than this (`Animal::size`) is a piglet, in its stripes: the piglets lose
/// them at three or four months, at a little over half the length of the grown ones.
pub const PIGLET: f32 = 0.7;

/// One animal.
#[derive(Clone, Copy, Debug)]
pub struct Animal {
    pub form: Form,
    /// 1 is a grown one; a moose calf is about 0.65
    pub size: f32,
    /// how it is turned about the upright, in radians
    pub turn: f32,
    /// how it holds its head: 0 up and watching, 1 down to graze (a koala's bowed as it drowses)
    pub head: f32,
    /// its coat: 0 its summer one, 1 its winter one (the otter's and the capybara's are the same
    /// the year round)
    pub coat: f32,
    /// a male drawn as one (`Form::males_apart`): the moose's bull, the deer's buck or stag with
    /// his antlers (the showcase draws none in the months they are shed), the wild boar with his
    /// tusks, the lion with his mane; nothing for an animal whose males and females are drawn
    /// alike, nor for a young one
    pub male: bool,
    /// a number of its own from 0 to 1: how dark its coat is, a little
    pub tint: f32,
    /// where its legs are in a step, -1 to 1: 0 standing square, ±1 the near fore leg and the far
    /// hind leg at their furthest forward (+1) or back (-1), the other two the other way; for one
    /// that hops (`Form::hops`), where it is in a hop: -1 pushing off, its hind feet behind it,
    /// ±0.55 in the air, 1 landing, its feet forward under it; for one in flight (`flying`),
    /// where its wings are in a beat: -1 at the bottom of the downstroke, 0 level, 1 raised
    pub stride: f32,
    /// in flight, one that flies (`Form::flies`; nothing for one that does not): its wings spread,
    /// its body level at its height standing, its neck out before it (the marabou's drawn in)
    /// and its legs trailing behind (the cranes' and the storks') or drawn up (the geese'); the
    /// showcase sets it at its height over the ground (`roam.rs`)
    pub flying: bool,
}

impl Animal {
    /// A grown one standing, head up, in its summer coat.
    pub fn standing(form: Form) -> Animal {
        Animal { form, size: 1.0, turn: 0.0, head: 0.0, coat: 0.0, male: false, tint: 0.5, stride: 0.0, flying: false }
    }
}

/// An animal, into `solid`.
pub fn animal(solid: &mut MeshBuf, site: &Site, a: &Animal, pal: &Palette) {
    let mut b = Body { m: solid, at: site.origin, q: Quat::from_rotation_y(-a.turn), s: a.size * LARGER };
    let f = &pal.fauna;
    let var = |c: Rgba| shade(c, 0.92 + 0.16 * a.tint);
    let mix = |p: Rgba, q: Rgba, t: f32| -> Rgba { std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t) };
    let h = a.head.clamp(0.0, 1.0);
    let step = a.stride.clamp(-1.0, 1.0);
    let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    match a.form {
        Form::Moose => {
            let coat = var(mix(*f.moose, *f.moose_winter, a.coat));
            b.legs([0.0105, -0.0115], 0.0033, 0.017, -0.0015, 0.0026, 0.0035 * step, *f.moose_legs);
            // the body, deeper at the shoulders, and the hump over them
            b.taper(v(-0.0145, 0.0198, 0.0), v(0.0135, 0.0212, 0.0), [0.0095, 0.0088], [0.0105, 0.0098], coat);
            b.taper(v(0.001, 0.0242, 0.0), v(0.012, 0.0262, 0.0), [0.0062, 0.004], [0.0075, 0.0058], shade(coat, 0.92));
            // the head, watching or down to the low browse, on its short thick neck
            let head = Head::between([v(0.0205, 0.0275, 0.0), v(0.0215, 0.0125, 0.0)], [-0.85, -1.4], 0.0105, h);
            b.limb(v(0.009, 0.023, 0.0), head.at(0.4, 0.0, 0.0), 0.005, 0.006, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(1.0, -0.0006, 0.0), [0.0056, 0.0066], [0.0046, 0.0058], shade(coat, 1.06));
            // the bell under the throat, hanging between the throat's way and the ground's
            let throat = head.at(0.3, -0.0027, 0.0);
            b.lump(throat, throat + (-head.up - Vec3::Y).normalize() * 0.0045, 0.0022, 0.0022, shade(coat, 0.85));
            // the ears: large, out to the sides and back, under the antlers
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.05, 0.0012, 0.0024 * side);
                let toward = (out * 0.75 + head.up * 0.45 - head.dir * 0.3).normalize();
                let facing = (head.dir * 0.6 + out * 0.8).normalize();
                b.ear(root, facing, toward, [0.0026, 0.0016, 0.0046], shade(coat, 1.3), coat);
            }
            if a.male {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // a broad palm out and up from the top of the head, and its tines
                    let out = Vec3::Z * side;
                    let root = head.at(0.15, 0.0031, 0.0016 * side);
                    b.limb(root - head.up * 0.0015, root + out * 0.0015 + head.up * 0.0008, 0.0016, 0.0016, horn);
                    let fore = root + out * 0.0055 + head.up * 0.0055 + head.dir * 0.0025;
                    let tip = root + out * 0.0095 + head.up * 0.003 - head.dir * 0.0025;
                    b.tri(root + out * 0.0008, fore, tip, horn);
                    for k in 0..3 {
                        let edge = fore + (tip - fore) * (k as f32 / 2.0);
                        b.tri(edge, edge - head.dir * 0.0016, edge + head.up * 0.0028 + out * 0.0006 - head.dir * 0.0006, horn);
                    }
                }
            }
        }
        Form::RoeDeer => {
            let coat = var(mix(*f.roe_deer, *f.roe_deer_winter, a.coat));
            b.legs([0.005, -0.0052], 0.0017, 0.009, -0.0012, 0.0014, 0.002 * step, shade(coat, 0.85));
            b.taper(v(-0.0068, 0.01, 0.0), v(0.0058, 0.0104, 0.0), [0.0042, 0.0044], [0.0046, 0.0048], coat);
            // the pale rump
            b.lump(v(-0.0077, 0.0101, 0.0), v(-0.006, 0.0102, 0.0), 0.0036, 0.0036, *f.roe_rump);
            // the head high on its slender neck, or down to graze
            let head = Head::between([v(0.0085, 0.0172, 0.0), v(0.0098, 0.0058, 0.0)], [-0.6, -1.4], 0.0046, h);
            b.limb(v(0.0045, 0.0112, 0.0), head.at(0.4, 0.0, 0.0), 0.0021, 0.0025, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.0026, 0.003], [0.0019, 0.002], shade(coat, 1.05));
            // its large ears, up and out in a V, pale inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0006, 0.0009 * side);
                let toward = (Vec3::Y * 0.7 + head.up * 0.3 + out * 0.55 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0019, 0.0012, 0.0032], *f.roe_rump, shade(coat, 0.9));
            }
            if a.male {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // short antlers between the ears, each with a tine forward
                    let out = Vec3::Z * side;
                    let root = head.at(0.22, 0.0008, 0.0005 * side);
                    let top = root + head.up * 0.0042 + out * 0.0006 - head.dir * 0.0006;
                    b.spike(root, top, [0.0011, 0.0011], horn);
                    let fork = root + (top - root) * 0.5;
                    b.spike(fork, fork + head.dir * 0.0017 + head.up * 0.0011, [0.001, 0.001], horn);
                }
            }
        }
        Form::Fox => {
            let coat = var(mix(*f.fox, *f.fox_winter, a.coat));
            let dark = *f.fox_dark;
            b.legs([0.0032, -0.0032], 0.0012, 0.0045, -0.001, 0.0013, 0.0016 * step, dark);
            b.taper(v(-0.0045, 0.0054, 0.0), v(0.004, 0.0056, 0.0), [0.0032, 0.0031], [0.0034, 0.0034], coat);
            // the white chest
            b.lump(v(0.003, 0.0046, 0.0), v(0.0046, 0.0058, 0.0), 0.0026, 0.0022, *f.fox_white);
            // the head, watching or nosing the ground, and its pointed muzzle
            let head = Head::between([v(0.0056, 0.008, 0.0), v(0.0068, 0.0042, 0.0)], [-0.26, -1.15], 0.0052, h);
            b.limb(v(0.0032, 0.006, 0.0), head.at(0.3, 0.0, 0.0), 0.0022, 0.0022, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.55, -0.0003, 0.0), [0.003, 0.0026], [0.0024, 0.002], coat);
            b.spike(head.at(0.45, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0016, 0.0014], shade(coat, 1.04));
            // the ears, upright and pointed, white inside and black behind
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.15, 0.0007, 0.0008 * side);
                let toward = (Vec3::Y * 0.85 + head.up * 0.2 + out * 0.28).normalize();
                b.ear(root, (head.dir + out * 0.25).normalize(), toward, [0.0016, 0.001, 0.0028], *f.fox_white, dark);
            }
            // the brush, low and long, tipped white, in one line
            let (root, tip) = (v(-0.0036, 0.0055, 0.0), v(-0.0093, 0.0027, 0.0));
            let along = (tip - root).normalize();
            b.taper(root, tip, [0.0026, 0.0026], [0.003, 0.003], coat);
            b.taper(tip, tip + along * 0.0022, [0.003, 0.003], [0.0015, 0.0015], *f.fox_white);
        }
        Form::Otter => {
            let coat = var(*f.otter);
            b.legs([0.0026, -0.004], 0.0009, 0.003, -0.001, 0.0014, 0.0012 * step, shade(coat, 0.8));
            // the long low body, thickest at the hips
            b.taper(v(-0.0056, 0.0036, 0.0), v(0.0036, 0.0035, 0.0), [0.0036, 0.0032], [0.0032, 0.003], coat);
            // the broad flat head on its thick neck, held up to watch or down to the water's edge;
            // the neck dark above and pale below, the throat, which goes down with the head
            let head = Head::between([v(0.0052, 0.0066, 0.0), v(0.0058, 0.003, 0.0)], [-0.12, -0.9], 0.0034, h);
            let (from, to) = (v(0.0026, 0.0037, 0.0), head.at(0.3, 0.0, 0.0));
            let along = (to - from).normalize();
            let over = Vec3::new(-along.y, along.x, 0.0);
            b.limb(from + over * 0.0005, to + over * 0.0005, 0.0026, 0.0016, coat);
            b.limb(from - over * 0.0007, head.at(0.3, -0.0005, 0.0), 0.0022, 0.0013, *f.otter_pale);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0002, 0.0), [0.003, 0.0024], [0.0022, 0.0016], shade(coat, 1.05));
            // the thick tail, low, tapering to its point; its root is in the body
            let (root, end) = (v(-0.0048, 0.0036, 0.0), v(-0.009, 0.0016, 0.0));
            b.block(root, end, [0.0026, 0.0022], [0.0018, 0.0016], coat, false);
            b.spike(end, end + (end - root).normalize() * 0.0026, [0.0018, 0.0016], coat);
        }
        Form::Capybara => {
            let coat = var(*f.capybara);
            b.legs([0.0042, -0.005], 0.0016, 0.0058, -0.0012, 0.0018, 0.0018 * step, shade(coat, 0.8));
            // the barrel of a body, higher at the rump than at the shoulders, rounded down behind
            // where there is no tail
            b.taper(v(-0.0076, 0.0071, 0.0), v(0.0052, 0.0064, 0.0), [0.0056, 0.005], [0.005, 0.0044], coat);
            b.lump(v(-0.0088, 0.0066, 0.0), v(-0.007, 0.0069, 0.0), 0.0044, 0.004, coat);
            // the deep blunt head on its short thick neck, held up or down to graze, its muzzle darker
            let head = Head::between([v(0.0066, 0.01, 0.0), v(0.0074, 0.0062, 0.0)], [-0.5, -1.2], 0.0062, h);
            b.limb(v(0.0036, 0.0072, 0.0), head.at(0.3, -0.0004, 0.0), 0.0042, 0.0044, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.7, -0.0002, 0.0), [0.0036, 0.0042], [0.0031, 0.0036], coat);
            b.taper(head.at(0.65, -0.0002, 0.0), head.at(1.0, -0.0004, 0.0), [0.0031, 0.0036], [0.0028, 0.0032], var(*f.capybara_muzzle));
            // the small round ears high at the back of the head
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0016, 0.0013 * side);
                let toward = (head.up * 0.7 + out * 0.5 - head.dir * 0.3).normalize();
                b.ear(root, (head.dir + out * 0.5).normalize(), toward, [0.0018, 0.0014, 0.0018], shade(coat, 0.75), shade(coat, 0.9));
            }
        }
        Form::WhiteTailedDeer => {
            let coat = var(mix(*f.white_tailed_deer, *f.white_tailed_deer_winter, a.coat));
            let white = *f.white_tail;
            b.legs([0.0066, -0.0068], 0.0022, 0.0118, -0.0012, 0.0018, 0.0026 * step, shade(coat, 0.85));
            b.taper(v(-0.009, 0.0132, 0.0), v(0.0076, 0.0137, 0.0), [0.0054, 0.0057], [0.0058, 0.0062], coat);
            // the white of its belly, under the body
            b.lump(v(-0.0056, 0.0106, 0.0), v(0.0042, 0.0109, 0.0), 0.0046, 0.0018, white);
            // the long tail hanging down behind, and the white under it
            b.lump(v(-0.0096, 0.0128, 0.0), v(-0.0078, 0.013, 0.0), 0.0036, 0.0026, white);
            b.taper(v(-0.0086, 0.015, 0.0), v(-0.0112, 0.0122, 0.0), [0.0025, 0.0018], [0.0022, 0.0018], coat);
            // the head high on its neck, or down to graze, and the white of its throat under it
            let head = Head::between([v(0.011, 0.0225, 0.0), v(0.0128, 0.0076, 0.0)], [-0.6, -1.4], 0.0062, h);
            b.limb(v(0.0058, 0.0146, 0.0), head.at(0.4, 0.0, 0.0), 0.0027, 0.0032, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0004, 0.0), [0.0033, 0.0038], [0.0024, 0.0025], shade(coat, 1.04));
            b.lump(head.at(0.06, -0.0016, 0.0), head.at(0.42, -0.0017, 0.0), 0.0024, 0.002, white);
            // its large ears, out to the sides and up, white inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0008, 0.0012 * side);
                let toward = (Vec3::Y * 0.55 + head.up * 0.25 + out * 0.75 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0025, 0.0015, 0.0042], white, shade(coat, 0.9));
            }
            if a.male {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // each beam out, back and up from the top of the head, and then forward over
                    // the face; its tines rise from it, and a short brow tine low on it
                    let out = Vec3::Z * side;
                    let root = head.at(0.2, 0.001, 0.0007 * side);
                    let bend = root + out * 0.0032 + head.up * 0.0034 - head.dir * 0.0016;
                    let tip = bend + head.dir * 0.0048 + out * 0.0004 + head.up * 0.0012;
                    b.limb(root - head.up * 0.0006, bend, 0.0012, 0.0012, horn);
                    b.spike(bend, tip, [0.0011, 0.0011], horn);
                    for k in [0.3, 0.65] {
                        let at = bend + (tip - bend) * k;
                        b.spike(at, at + head.up * 0.0032 + out * 0.0002 - head.dir * 0.0004, [0.0011, 0.0011], horn);
                    }
                    let brow = root + (bend - root) * 0.35;
                    b.spike(brow, brow + head.up * 0.0022 + head.dir * 0.0006, [0.001, 0.001], horn);
                }
            }
        }
        Form::Raccoon => {
            let coat = var(*f.raccoon);
            let (dark, pale) = (*f.raccoon_mask, *f.raccoon_pale);
            b.legs([0.0024, -0.0026], 0.0011, 0.0038, -0.001, 0.0012, 0.0013 * step, shade(coat, 0.7));
            // the hunched body, higher at the hips than the shoulders, rounded over the hips
            b.taper(v(-0.0034, 0.0052, 0.0), v(0.0024, 0.0042, 0.0), [0.0036, 0.0034], [0.0031, 0.003], coat);
            b.lump(v(-0.003, 0.0056, 0.0), v(-0.0005, 0.0055, 0.0), 0.0034, 0.003, coat);
            // the pale face, the black mask across its eyes, and the pointed snout, watching or
            // nosing the ground
            let head = Head::between([v(0.0036, 0.0058, 0.0), v(0.0044, 0.0034, 0.0)], [-0.3, -1.1], 0.0042, h);
            b.limb(v(0.0018, 0.0045, 0.0), head.at(0.3, 0.0, 0.0), 0.0024, 0.0024, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.5, -0.0002, 0.0), [0.0032, 0.0028], [0.0026, 0.0022], pale);
            b.taper(head.at(0.2, 0.0002, 0.0), head.at(0.52, 0.0, 0.0), [0.0035, 0.0018], [0.0029, 0.0016], dark);
            b.spike(head.at(0.45, -0.0003, 0.0), head.at(1.0, -0.0005, 0.0), [0.0014, 0.0012], pale);
            // the round ears, edged white
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.001, 0.001 * side);
                let toward = (Vec3::Y * 0.75 + head.up * 0.2 + out * 0.4).normalize();
                b.ear(root, (head.dir + out * 0.3).normalize(), toward, [0.0016, 0.001, 0.0016], pale, shade(coat, 0.8));
            }
            // the bushy tail, out behind and a little down, ringed in black to its black tip
            let (root, tip) = (v(-0.003, 0.0052, 0.0), v(-0.0084, 0.0032, 0.0));
            for (k, ring) in [coat, dark, coat, dark, dark].into_iter().enumerate() {
                let (from, to) = (root.lerp(tip, k as f32 / 5.0), root.lerp(tip, (k + 1) as f32 / 5.0));
                let w = 0.0029 - 0.00015 * k as f32;
                b.taper(from, to, [w, w], [w - 0.00015, w - 0.00015], ring);
            }
        }
        Form::Chital => {
            let coat = var(*f.chital);
            let (white, dark) = (*f.chital_white, *f.chital_dark);
            b.legs([0.0058, -0.006], 0.0019, 0.0106, -0.0012, 0.0016, 0.0024 * step, shade(coat, 0.9));
            let trunk = Trunk { from: v(-0.0079, 0.0118, 0.0), to: v(0.0066, 0.0123, 0.0), a: [0.0047, 0.005], b: [0.005, 0.0054] };
            b.trunk(&trunk, coat);
            // the white of its belly, under the body
            b.lump(v(-0.005, 0.0095, 0.0), v(0.0036, 0.0098, 0.0), 0.0041, 0.0016, white);
            // the darker line down its back, and its white spots in rows along its sides, the year
            // round (none finer than the far view draws, on a fawn either: scale.rs, and the
            // registry's young)
            b.mark(trunk.back(patch([0.03, 0.97], [-0.3, 0.3])), dark);
            for side in [1.0, -1.0] {
                for (row, u) in [0.42, -0.3].into_iter().enumerate() {
                    for k in 0..6 {
                        let t = 0.06 + 0.86 * (k as f32 + 0.25 + 0.5 * row as f32) / 6.0;
                        b.mark(trunk.side(side, patch([t - 0.06, t + 0.06], [u - 0.33, u + 0.33])), white);
                    }
                }
            }
            // the white under its tail, and the tail, dark above
            b.lump(v(-0.0089, 0.0117, 0.0), v(-0.0073, 0.0118, 0.0), 0.0032, 0.0022, white);
            b.taper(v(-0.0079, 0.0136, 0.0), v(-0.01, 0.0108, 0.0), [0.0021, 0.0017], [0.0018, 0.0016], shade(coat, 0.7));
            // the head high on its neck, or down to graze, its muzzle dark, and the white of its
            // throat under it
            let head = Head::between([v(0.0099, 0.0204, 0.0), v(0.0117, 0.0068, 0.0)], [-0.62, -1.4], 0.0058, h);
            b.limb(v(0.005, 0.0131, 0.0), head.at(0.4, 0.0, 0.0), 0.0025, 0.003, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(0.74, -0.0003, 0.0), [0.0031, 0.0035], [0.0024, 0.0026], shade(coat, 1.04));
            b.taper(head.at(0.7, -0.0003, 0.0), head.at(1.0, -0.0004, 0.0), [0.0024, 0.0026], [0.0021, 0.0022], dark);
            b.lump(head.at(0.04, -0.0016, 0.0), head.at(0.38, -0.0017, 0.0), 0.0022, 0.0018, white);
            // its ears, out to the sides and up, white inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0008, 0.0011 * side);
                let toward = (Vec3::Y * 0.55 + head.up * 0.25 + out * 0.75 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0022, 0.0013, 0.0036], white, shade(coat, 0.9));
            }
            if a.male {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // each beam up and back from the top of the head, out and in again as a
                    // lyre, a long brow tine forward from its foot and a fork at its top
                    let out = Vec3::Z * side;
                    let root = head.at(0.2, 0.001, 0.0007 * side);
                    let mid = root + head.up * 0.0052 + out * 0.0022 - head.dir * 0.0022;
                    let top = mid + head.up * 0.0044 - out * 0.0002 - head.dir * 0.0006;
                    b.limb(root - head.up * 0.0006, mid, 0.0011, 0.0011, horn);
                    b.limb(mid, top, 0.0011, 0.0011, horn);
                    b.spike(top, top + head.up * 0.0024 + out * 0.0004 - head.dir * 0.0004, [0.0011, 0.0011], horn);
                    let fork = mid + (top - mid) * 0.8;
                    b.spike(fork, fork + head.up * 0.0016 - out * 0.0012 - head.dir * 0.0012, [0.001, 0.001], horn);
                    let brow = root + (mid - root) * 0.14;
                    b.spike(brow, brow + head.dir * 0.0032 + head.up * 0.0012 + out * 0.0004, [0.001, 0.001], horn);
                }
            }
        }
        Form::WildBoar => {
            // a piglet in its stripes, or a grown one with its crest
            let piglet = a.size < PIGLET;
            let coat = var(if piglet { *f.boar_piglet } else { *f.boar });
            let dark = if piglet { shade(coat, 0.75) } else { *f.boar_dark };
            b.legs([0.0047, -0.0051], 0.0016, 0.0066, -0.0012, 0.0016, 0.0018 * step, dark);
            // the body, deep and high at the shoulders
            let trunk = Trunk { from: v(-0.0066, 0.0082, 0.0), to: v(0.0048, 0.0092, 0.0), a: [0.0052, 0.0056], b: [0.006, 0.007] };
            b.trunk(&trunk, coat);
            if piglet {
                // the pale stripes along its sides and down its back (none finer than the far view
                // draws)
                for side in [1.0, -1.0] {
                    for u in [0.42, -0.4] {
                        b.mark(trunk.side(side, patch([0.06, 0.94], [u - 0.28, u + 0.28])), *f.boar_stripes);
                    }
                }
                b.mark(trunk.back(patch([0.05, 0.95], [-0.3, 0.3])), *f.boar_stripes);
            } else {
                // the crest of long bristles along its back from the nape, standing over the
                // shoulders
                b.taper(v(-0.0028, 0.0116, 0.0), v(0.0045, 0.0129, 0.0), [0.0013, 0.0013], [0.0014, 0.0018], dark);
            }
            // the wedge of its head, held low, or down to root, ending in the disc of its snout
            let head = Head::between([v(0.0068, 0.0128, 0.0), v(0.0078, 0.0088, 0.0)], [-0.5, -1.15], 0.0086, h);
            b.limb(v(0.003, 0.0098, 0.0), head.at(0.25, 0.0, 0.0), 0.0044, 0.0052, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.75, -0.0005, 0.0), [0.0046, 0.0054], [0.0024, 0.0026], coat);
            b.taper(head.at(0.72, -0.0005, 0.0), head.at(1.0, -0.0007, 0.0), [0.0024, 0.0026], [0.0022, 0.0024], *f.boar_snout);
            // the small upright ears
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.0018, 0.0015 * side);
                let toward = (Vec3::Y * 0.8 + head.up * 0.2 + out * 0.3 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir + out * 0.3).normalize(), toward, [0.0021, 0.0014, 0.0028], shade(coat, 0.8), dark);
            }
            if a.male {
                // the boar's tusks, curving up out of his mouth
                for side in [1.0, -1.0] {
                    let root = head.at(0.84, -0.0011, 0.001 * side);
                    b.spike(root, root + head.up * 0.0019 - head.dir * 0.0009 + Vec3::Z * (0.0007 * side), [0.001, 0.001], *f.tusk);
                }
            }
            // the thin tail, hanging, and its tuft (a piglet's is finer than the far view draws)
            if !piglet {
                b.limb(v(-0.0062, 0.0104, 0.0), v(-0.0074, 0.0068, 0.0), 0.001, 0.001, dark);
                b.spike(v(-0.0074, 0.0068, 0.0), v(-0.0077, 0.0055, 0.0), [0.0012, 0.0012], dark);
            }
        }
        Form::Macaque => {
            let (coat, rump) = (var(*f.macaque), var(*f.macaque_rump));
            let face = *f.macaque_face;
            b.legs([0.0027, -0.0026], 0.001, 0.0036, -0.001, 0.0011, 0.0013 * step, shade(coat, 0.8));
            // on all fours, grey-brown at the shoulders and golden orange at the hips
            b.taper(v(-0.0034, 0.0049, 0.0), v(-0.0002, 0.0047, 0.0), [0.0033, 0.0035], [0.0032, 0.0035], rump);
            b.taper(v(-0.0004, 0.0047, 0.0), v(0.0032, 0.0048, 0.0), [0.0032, 0.0035], [0.0031, 0.0035], coat);
            // the round head on its short neck, watching or down to forage, its bare face pink
            let head = Head::between([v(0.0036, 0.0078, 0.0), v(0.0044, 0.0044, 0.0)], [-0.2, -1.1], 0.0036, h);
            b.limb(v(0.0024, 0.0052, 0.0), head.at(0.3, -0.0002, 0.0), 0.0022, 0.0024, coat);
            b.taper(head.at(-0.05, 0.0002, 0.0), head.at(0.72, 0.0, 0.0), [0.0033, 0.0034], [0.003, 0.003], coat);
            b.taper(head.at(0.55, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0026, 0.0026], [0.002, 0.0019], face);
            // (its ears, small and close to its head, are finer than the far view draws)
            // the tail, out behind and a little up, and curving down to its end; its root is in the
            // body
            let (root, bend, tip) = (v(-0.0032, 0.0058, 0.0), v(-0.0052, 0.0068, 0.0), v(-0.0066, 0.005, 0.0));
            b.limb(root, bend, 0.0015, 0.0015, rump);
            b.spike(bend, tip, [0.0015, 0.0015], rump);
        }
        Form::Tiger => {
            let coat = var(*f.tiger);
            let (black, white) = (*f.tiger_stripes, *f.tiger_white);
            b.legs([0.0082, -0.0086], 0.0026, 0.0082, -0.0012, 0.003, 0.0034 * step, shade(coat, 0.95));
            // the long body and the deep chest before it, white under the belly and low on the
            // chest
            let trunk = Trunk { from: v(-0.0108, 0.0104, 0.0), to: v(0.0072, 0.0106, 0.0), a: [0.0066, 0.0068], b: [0.0072, 0.0082] };
            b.trunk(&trunk, coat);
            b.lump(v(0.0058, 0.0098, 0.0), v(0.0102, 0.01, 0.0), 0.0066, 0.0064, coat);
            b.lump(v(-0.0074, 0.0068, 0.0), v(0.0062, 0.0066, 0.0), 0.0058, 0.0016, white);
            b.lump(v(0.0068, 0.0072, 0.0), v(0.0104, 0.0076, 0.0), 0.0056, 0.0028, white);
            // its stripes, each over its back and down its sides, some longer, leaning back (none
            // finer than the far view draws, on a cub either)
            for (k, low) in [-0.55, -0.15, -0.7, -0.3, -0.6, -0.25].into_iter().enumerate() {
                let (t, w, lean) = (0.07 + 0.14 * k as f32, 0.062, 0.04 * (1.0 - low) * 0.5);
                b.mark(trunk.back([(t, -1.0), (t + w, -1.0), (t + w, 1.0), (t, 1.0)]), black);
                for side in [1.0, -1.0] {
                    b.mark(trunk.side(side, [(t, 1.0), (t + w, 1.0), (t + w - lean, low), (t - lean, low)]), black);
                }
            }
            // the broad head, held up to watch or down to drink, its muzzle and its cheeks white
            // and the top of its muzzle orange
            let head = Head::between([v(0.0112, 0.016, 0.0), v(0.0128, 0.0088, 0.0)], [-0.3, -1.2], 0.0084, h);
            b.limb(v(0.007, 0.0112, 0.0), head.at(0.25, -0.0006, 0.0), 0.0062, 0.0066, coat);
            let skull = Trunk { from: head.at(-0.05, 0.0, 0.0), to: head.at(0.62, 0.0, 0.0), a: [0.0068, 0.0066], b: [0.006, 0.0058] };
            b.trunk(&skull, coat);
            b.taper(head.at(0.56, -0.0012, 0.0), head.at(1.0, -0.0015, 0.0), [0.0046, 0.0038], [0.0036, 0.0026], white);
            b.taper(head.at(0.56, 0.0008, 0.0), head.at(0.95, 0.0001, 0.0), [0.0024, 0.0016], [0.0019, 0.0014], coat);
            for side in [1.0, -1.0] {
                b.lump(head.at(0.32, -0.0016, 0.003 * side), head.at(0.6, -0.0018, 0.0028 * side), 0.0014, 0.0026, white);
            }
            // the rounded ears, set wide, black behind
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0025, 0.0024 * side);
                let toward = (Vec3::Y * 0.7 + head.up * 0.2 + out * 0.45 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, [0.0026, 0.0012, 0.0028], white, black);
            }
            // the long tail, hanging in a curve, ringed black to its black tip (as many rings as
            // the far view can draw), each ring open where it meets the next and the tip closed
            let (p0, c, p2) = (v(-0.0104, 0.0128, 0.0), v(-0.0172, 0.0122, 0.0), v(-0.0176, 0.0036, 0.0));
            let curve = |t: f32| quad(p0, c, p2, t);
            let rings = [(0.0, coat), (0.3, black), (0.42, coat), (0.56, black), (0.68, coat), (0.82, black)];
            for (k, &(t, ring)) in rings.iter().enumerate() {
                let next = rings.get(k + 1).map_or(1.0, |r| r.0);
                let (w0, w1) = (0.0022 - 0.0004 * t, 0.0022 - 0.0004 * next);
                b.block(curve(t), curve(next), [w0, w0], [w1, w1], ring, next == 1.0);
            }
        }
        Form::FishingCat => {
            let coat = var(*f.fishing_cat);
            let (dark, pale) = (*f.fishing_cat_spots, *f.fishing_cat_pale);
            b.legs([0.0034, -0.0036], 0.0013, 0.0038, -0.001, 0.0015, 0.0016 * step, shade(coat, 0.9));
            // the stocky body, pale under the belly, and its rows of dark spots, the upper ones
            // drawn out into lines along its back
            let trunk = Trunk { from: v(-0.0052, 0.005, 0.0), to: v(0.0036, 0.0052, 0.0), a: [0.0036, 0.0038], b: [0.0038, 0.0044] };
            b.trunk(&trunk, coat);
            b.lump(v(-0.0036, 0.0031, 0.0), v(0.0026, 0.0031, 0.0), 0.003, 0.0012, pale);
            for s in [-0.45, 0.45] {
                for k in 0..3 {
                    let t = 0.08 + 0.3 * k as f32;
                    b.mark(trunk.back(patch([t, t + 0.2], [s - 0.3, s + 0.3])), dark);
                }
            }
            for side in [1.0, -1.0] {
                for k in 0..4 {
                    let t = 0.14 + 0.24 * k as f32;
                    b.mark(trunk.side(side, patch([t - 0.08, t + 0.08], [-0.26, 0.46])), dark);
                }
            }
            // the head, watching or down to the water's edge, its muzzle pale and the dark lines
            // from its brow back over its neck
            let head = Head::between([v(0.0052, 0.0082, 0.0), v(0.0058, 0.0044, 0.0)], [-0.25, -1.1], 0.0044, h);
            b.limb(v(0.0028, 0.0056, 0.0), head.at(0.25, -0.0003, 0.0), 0.0028, 0.0032, coat);
            let skull = Trunk { from: head.at(-0.05, 0.0, 0.0), to: head.at(0.65, 0.0, 0.0), a: [0.0036, 0.0034], b: [0.003, 0.0028] };
            b.trunk(&skull, coat);
            b.taper(head.at(0.6, -0.0006, 0.0), head.at(1.0, -0.0008, 0.0), [0.0022, 0.0018], [0.0016, 0.0013], pale);
            for s in [-0.42, 0.42] {
                b.mark(skull.back(patch([0.02, 0.7], [s - 0.34, s + 0.34])), dark);
            }
            // the short round ears, set low, dark behind
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.0012, 0.0012 * side);
                let toward = (Vec3::Y * 0.6 + head.up * 0.2 + out * 0.55 - head.dir * 0.25).normalize();
                b.ear(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, [0.0017, 0.001, 0.0015], pale, dark);
            }
            // the short thick tail, out behind and down, dark at its end; its root is in the body
            let (root, end, tip) = (v(-0.005, 0.0062, 0.0), v(-0.0084, 0.0044, 0.0), v(-0.0097, 0.0037, 0.0));
            b.block(root, end, [0.0017, 0.0017], [0.0016, 0.0016], coat, false);
            b.taper(end, tip, [0.0016, 0.0016], [0.0015, 0.0015], dark);
        }
        Form::WaterMonitor => {
            let coat = var(*f.monitor);
            let bands = *f.monitor_bands;
            // the legs out to the sides from the body and bent down to the mud, the near fore and
            // the far hind forward in a step as the others' are
            for (lx, side, sign) in [(0.0038, 1.0, 1.0), (0.0038, -1.0, -1.0), (-0.0036, 1.0, -1.0), (-0.0036, -1.0, 1.0)] {
                let (root, elbow) = (v(lx, 0.0028, 0.0016 * side), v(lx + 0.0008 * step * sign, 0.003, 0.0042 * side));
                b.limb(root, elbow, 0.0013, 0.0013, coat);
                b.limb(elbow - Vec3::Y * 0.0004, v(lx + 0.0022 * step * sign, -0.001, 0.0046 * side), 0.0012, 0.0012, coat);
            }
            // the long low body, wider than it is deep, and the pale bands across its back
            let trunk = Trunk { from: v(-0.0045, 0.0032, 0.0), to: v(0.0052, 0.0033, 0.0), a: [0.0042, 0.0026], b: [0.0044, 0.0028] };
            b.trunk(&trunk, coat);
            for k in 0..4 {
                let t = 0.1 + 0.22 * k as f32;
                b.mark(trunk.back(patch([t, t + 0.1], [-0.85, 0.85])), bands);
            }
            // the long neck, and the narrow head raised to watch or down to the ground
            let head = Head::between([v(0.0084, 0.0062, 0.0), v(0.0088, 0.003, 0.0)], [-0.15, -0.75], 0.0045, h);
            b.taper(v(0.0046, 0.0034, 0.0), head.at(0.12, -0.0002, 0.0), [0.0026, 0.0022], [0.0021, 0.0018], coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.7, -0.0003, 0.0), [0.0024, 0.002], [0.0017, 0.0015], shade(coat, 1.05));
            b.spike(head.at(0.7, -0.0003, 0.0), head.at(1.0, -0.0004, 0.0), [0.0017, 0.0015], shade(coat, 1.05));
            // the tail, more than half its length, flattened from side to side, banded pale, and
            // drawn out to its point
            let tail = [v(-0.0042, 0.0034, 0.0), v(-0.009, 0.0026, 0.0), v(-0.0138, 0.0015, 0.0), v(-0.0176, 0.0009, 0.0)];
            let size = [[0.0034, 0.0022], [0.0022, 0.0019], [0.0014, 0.0016]];
            for k in 0..2 {
                let seg = Trunk { from: tail[k], to: tail[k + 1], a: size[k], b: size[k + 1] };
                b.trunk(&seg, coat);
                for t in [0.2, 0.62] {
                    b.mark(seg.back(patch([t, t + 0.26], [-1.0, 1.0])), bands);
                }
            }
            b.spike(tail[2], tail[3], size[2], coat);
        }
        Form::Kangaroo | Form::SwampWallaby => {
            let wallaby = a.form == Form::SwampWallaby;
            let (coat, pale, dark) = if wallaby {
                (var(*f.swamp_wallaby), *f.swamp_wallaby_belly, *f.swamp_wallaby_dark)
            } else {
                (var(*f.kangaroo), *f.kangaroo_pale, *f.kangaroo_dark)
            };
            // the swamp wallaby three-quarters the grey doe's size; the grey's big males a third
            // as large again as the does, deeper in the chest and thicker in the arm (the
            // wallaby's drawn as its females). Nothing of the doe is finer than the far view
            // draws at the wallaby's size, so its paws, its nose and the stripe on the wallaby's
            // cheek are left out
            let buck = a.male && !wallaby;
            if wallaby {
                b.s *= 0.75;
            }
            if buck {
                b.s *= 1.3;
            }
            let r = roo(h, step, wallaby);
            // the long hind feet, side by side and flat on the ground, dark; the shins up to the
            // knees, and the haunches, the great muscles of the thighs, from the knees up to the
            // hips
            b.taper(r.heel, r.toe, [0.0044, 0.0017], [0.0042, 0.0015], mix(coat, dark, 0.5));
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0015 * side;
                b.limb(r.heel + z, r.knee + z * 1.2, 0.0013, 0.0013, shade(coat, 0.92));
                b.taper(r.knee + z * 1.2, r.hip + z, [0.0024, 0.0028], [0.0032, 0.0044], coat);
            }
            // the body, broad and deep at the hips and narrow at the chest, paler down its front
            let chest = if buck { [0.0038, 0.004] } else { [0.0032, 0.0034] };
            b.taper(r.hip, r.shoulder, [0.0046, 0.005], chest, coat);
            let spine = (r.shoulder - r.hip).normalize();
            let belly = Vec3::new(spine.y, -spine.x, 0.0);
            b.taper(r.hip.lerp(r.shoulder, 0.15) + belly * 0.0019, r.hip.lerp(r.shoulder, 0.88) + belly * 0.0012, [0.0034, 0.0014], [0.0026, 0.0014], pale);
            // the short arms, from the chest to the paws; a buck's thicker
            let root = r.hip.lerp(r.shoulder, 0.8) + belly * 0.001;
            let arm = if buck { 0.0017 } else { 0.0014 };
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0013 * side;
                b.limb(root + z, r.paw + z, arm, arm, coat);
            }
            // the head on its short neck: small and deer-like, narrowing to a long muzzle
            let head = Head::between([r.poll; 2], [r.angle; 2], 0.0032, 0.0);
            b.limb(r.shoulder - spine * 0.0004, head.at(0.25, -0.0003, 0.0), 0.0022, 0.0024, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.6, -0.0002, 0.0), [0.0024, 0.0024], [0.0019, 0.0018], shade(coat, 1.04));
            b.spike(head.at(0.55, -0.0002, 0.0), head.at(1.05, -0.0004, 0.0), [0.0019, 0.0018], shade(coat, 1.04));
            // the ears, tall and upright, pale inside (the wallaby's shorter and rounder)
            let ear = if wallaby { [0.0016, 0.0013, 0.0017] } else { [0.0015, 0.0012, 0.0019] };
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.0008, 0.0006 * side);
                let toward = (head.up * 0.85 + out * 0.3 - head.dir * 0.25).normalize();
                b.ear(root, (head.dir + out * 0.35).normalize(), toward, ear, pale, shade(coat, 0.85));
            }
            // the long thick tail, its root in the body, tapering to its dark tip
            let [root, mid, tip] = r.tail;
            let end = tip.lerp(mid, 0.25);
            b.block(root, mid, [0.0024, 0.0024], [0.0018, 0.0018], coat, false);
            b.block(mid, end, [0.0018, 0.0018], [0.0015, 0.0015], shade(coat, 0.96), false);
            b.spike(end, tip + (tip - mid).normalize() * 0.0008, [0.0015, 0.0015], dark);
        }
        Form::Koala => {
            let coat = var(*f.koala);
            let (white, nose) = (*f.koala_white, *f.koala_nose);
            // sitting up in a fork with its back to the stem (its feet on the site's origin is its
            // rump on the fork): its legs down in front, its feet gripping the stem below it, its
            // arms down to its lap; its body thick and round, its chest white
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0018 * side;
                let (hip, knee, foot) = (v(0.0022, 0.0014, 0.0) + z, v(0.0044, 0.0008, 0.0) + z * 1.05, v(0.0006, -0.0016, 0.0) + z * 0.9);
                b.limb(hip, knee, 0.0017, 0.0017, coat);
                b.limb(knee, foot, 0.0014, 0.0014, shade(coat, 0.9));
            }
            b.taper(v(0.0021, 0.0006, 0.0), v(0.0019, 0.0058, 0.0), [0.005, 0.0042], [0.004, 0.0034], coat);
            b.lump(v(0.0012, 0.0004, 0.0), v(0.003, 0.0007, 0.0), 0.0046, 0.0024, coat);
            b.taper(v(0.0035, 0.0034, 0.0), v(0.0034, 0.0055, 0.0), [0.0026, 0.0012], [0.0024, 0.0012], white);
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.002 * side;
                b.limb(v(0.0024, 0.0052, 0.0) + z, v(0.0042, 0.0024, 0.0) + z * 0.75, 0.0012, 0.0012, coat);
            }
            // the big round head, watching or bowed onto its chest as it drowses, its large nose
            // black, its round ears out to the sides and fringed white
            let head = Head::between([v(0.0015, 0.0068, 0.0), v(0.0026, 0.0056, 0.0)], [-0.1, -1.1], 0.0032, h);
            b.taper(head.at(-0.1, 0.0003, 0.0), head.at(0.75, -0.0002, 0.0), [0.0034, 0.003], [0.003, 0.0024], shade(coat, 1.05));
            b.lump(head.at(0.55, -0.0004, 0.0), head.at(0.95, -0.0006, 0.0), 0.0014, 0.0016, nose);
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.2, 0.001, 0.0013 * side);
                let toward = (out * 0.75 + head.up * 0.6 - head.dir * 0.1).normalize();
                b.ear(root, (head.dir * 0.9 + out * 0.3).normalize(), toward, [0.002, 0.0011, 0.0017], white, coat);
            }
        }
        Form::Wombat => {
            let coat = var(*f.wombat);
            // short thick legs under a barrel of a body, low to the ground, higher at the rump and
            // rounded behind, where its tail is too short to see
            b.legs([0.0026, -0.0034], 0.0017, 0.0022, -0.001, 0.0017, 0.0014 * step, shade(coat, 0.8));
            b.taper(v(-0.005, 0.003, 0.0), v(0.0034, 0.0026, 0.0), [0.0058, 0.0046], [0.0052, 0.0038], coat);
            b.lump(v(-0.0062, 0.0028, 0.0), v(-0.0046, 0.003, 0.0), 0.0048, 0.0038, coat);
            // the broad flat head, raised to watch or down to the grass, ending in its broad bare
            // nose, dark
            let head = Head::between([v(0.0046, 0.0046, 0.0), v(0.005, 0.0026, 0.0)], [-0.35, -1.1], 0.003, h);
            b.limb(v(0.003, 0.0029, 0.0), head.at(0.3, -0.0004, 0.0), 0.004, 0.0032, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.8, -0.0003, 0.0), [0.004, 0.0032], [0.0032, 0.0024], shade(coat, 1.04));
            b.taper(head.at(0.38, -0.0004, 0.0), head.at(1.08, -0.0005, 0.0), [0.0026, 0.002], [0.0024, 0.0019], *f.wombat_nose);
            // the small round ears (a young one's finer than the far view draws)
            if a.size >= 0.8 {
                for side in [1.0, -1.0] {
                    let out = Vec3::Z * side;
                    let root = head.at(0.12, 0.0012, 0.0013 * side);
                    let toward = (head.up * 0.7 + out * 0.5 - head.dir * 0.2).normalize();
                    b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0016, 0.0012, 0.0012], shade(coat, 0.8), shade(coat, 0.9));
                }
            }
        }
        Form::Echidna => {
            let (fur, spines) = (var(*f.echidna), *f.echidna_spines);
            // the short legs under it, its claws in the ground
            b.legs([0.0012, -0.0013], 0.0014, 0.001, -0.0006, 0.0012, 0.0008 * step, shade(fur, 0.9));
            // the low dome of its back, and its spines over it and down its sides, cream, standing
            // back and out (in tufts, as the far view draws them)
            let trunk = Trunk { from: v(-0.0022, 0.0012, 0.0), to: v(0.0014, 0.0012, 0.0), a: [0.0036, 0.0022], b: [0.003, 0.002] };
            b.trunk(&trunk, fur);
            for t in [0.12, 0.45, 0.78] {
                let (c, [w, hh]) = trunk.at(t);
                for s in [-0.55, 0.0, 0.55] {
                    let foot = c + Vec3::Z * (s * w * 0.5) + Vec3::Y * (hh * 0.5 - 0.0003);
                    b.spike(foot, foot + (Vec3::Y + Vec3::Z * s * 0.8 - Vec3::X * 0.5).normalize() * 0.0012, [0.0012, 0.0012], spines);
                }
                for side in [1.0, -1.0] {
                    let foot = c + Vec3::Z * ((w * 0.5 - 0.0003) * side) + Vec3::Y * (hh * 0.1);
                    b.spike(foot, foot + (Vec3::Z * side + Vec3::Y * 0.4 - Vec3::X * 0.5).normalize() * 0.0011, [0.0012, 0.0012], shade(spines, 0.95));
                }
            }
            // the small head drawn out into its long thin snout, forward and down, or down into the
            // ground
            let head = Head::between([v(0.0016, 0.0015, 0.0), v(0.0018, 0.0012, 0.0)], [-0.35, -0.95], 0.0023, h);
            b.taper(head.at(-0.3, 0.0, 0.0), head.at(0.45, -0.0002, 0.0), [0.0018, 0.0016], [0.0015, 0.0014], fur);
            b.spike(head.at(0.4, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [0.0011, 0.001], shade(fur, 0.8));
        }
        Form::Rabbit => {
            let coat = var(*f.rabbit);
            let white = *f.rabbit_white;
            // crouched, or in a hop: the whole of it off the ground in the air, its long hind feet
            // pushing off behind it and landing under it, its fore feet reaching ahead in the air
            // and on the ground as it lands
            let hop = step != 0.0;
            let up = Vec3::Y * if hop && step.abs() < 0.9 { 0.0012 } else { 0.0 };
            let t = (step + 1.0) * 0.5;
            let (heel, toe, fore) = if hop {
                (v(-0.0028, 0.0011, 0.0).lerp(v(-0.0018, 0.0004, 0.0), t), v(-0.0046, -0.0003, 0.0).lerp(v(0.0012, -0.0002, 0.0), t), v(0.0024, 0.0008, 0.0).lerp(v(0.0018, -0.0003, 0.0), t))
            } else {
                (v(-0.002, 0.0004, 0.0), v(0.0006, 0.0001, 0.0), v(0.0014, -0.0003, 0.0))
            };
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.001 * side;
                b.spike(heel + up + z, toe + up + z, [0.0011, 0.0011], shade(coat, 0.9));
                b.limb(v(-0.001, 0.0016, 0.0) + up + z * 0.9, heel + up + z, 0.0012, 0.0012, coat);
                b.limb(v(0.001, 0.0016, 0.0) + up + z * 0.7, fore + up + z * 0.7, 0.0012, 0.0012, shade(coat, 0.95));
            }
            // the rounded loaf of a body, highest at the rump, and the white of its tail
            b.taper(v(-0.0026, 0.0013, 0.0) + up, v(0.0012, 0.0014, 0.0) + up, [0.0028, 0.0026], [0.0022, 0.002], coat);
            b.lump(v(-0.0034, 0.0017, 0.0) + up, v(-0.0021, 0.0021, 0.0) + up, 0.0013, 0.0013, white);
            // the head, watching or down to the grass, and the long ears up, or laid back along it
            // as it grazes
            let head = Head::between([v(0.0012, 0.0026, 0.0) + up, v(0.0016, 0.0014, 0.0) + up], [-0.45, -1.2], 0.002, h);
            b.taper(head.at(-0.35, 0.0, 0.0), head.at(1.0, -0.0002, 0.0), [0.0016, 0.0016], [0.0013, 0.0013], shade(coat, 1.04));
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.15, 0.0006, 0.0005 * side);
                let toward = (Vec3::Y * (0.9 - 0.65 * h) - Vec3::X * (0.15 + 0.8 * h) + out * 0.18).normalize();
                let facing = (Vec3::X * (0.9 - 0.6 * h) + Vec3::Y * (0.15 + 0.8 * h) + out * 0.3).normalize();
                b.ear(root, facing, toward, [0.0011, 0.001, 0.0016], shade(coat, 1.15), shade(coat, 0.95));
            }
        }
        Form::GoldenWolf | Form::Wolf => {
            // the grey wolf the golden wolf's shape a third again as large, grey, paler and
            // thicker in winter, its ears the shorter for its size
            let grey = a.form == Form::Wolf;
            let (coat, saddle, rufous, pale, dark, ear) = if grey {
                b.s *= WOLF;
                (var(mix(*f.wolf, *f.wolf_winter, a.coat)), *f.wolf_saddle, *f.wolf_legs, *f.wolf_pale, *f.wolf_dark, 0.8)
            } else {
                (var(*f.golden_wolf), *f.golden_wolf_saddle, *f.golden_wolf_legs, *f.golden_wolf_pale, *f.golden_wolf_dark, 1.0)
            };
            // long in the leg, a little higher at the shoulders than the hips
            b.legs([0.004, -0.0042], 0.0012, 0.0064, -0.001, 0.0013, 0.0019 * step, shade(rufous, 0.95));
            let trunk = Trunk { from: v(-0.0056, 0.0074, 0.0), to: v(0.0048, 0.0077, 0.0), a: [0.0032, 0.0034], b: [0.0034, 0.0038] };
            b.trunk(&trunk, coat);
            // the darker saddle over its back and down the top of its sides, the cream under its
            // belly and at its throat
            b.mark(trunk.back(patch([0.12, 0.86], [-1.0, 1.0])), saddle);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.16, 0.82], [0.35, 1.0])), saddle);
            }
            b.lump(v(-0.0042, 0.0059, 0.0), v(0.0036, 0.006, 0.0), 0.0028, 0.0012, pale);
            b.lump(v(0.0042, 0.0068, 0.0), v(0.0058, 0.008, 0.0), 0.0026, 0.0022, pale);
            // the head, watching or nosing the ground, on its neck, and its long muzzle, blunter
            // than the fox's
            let head = Head::between([v(0.0068, 0.0102, 0.0), v(0.0084, 0.0055, 0.0)], [-0.3, -1.15], 0.0062, h);
            b.limb(v(0.004, 0.008, 0.0), head.at(0.3, 0.0, 0.0), 0.0024, 0.0026, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.55, -0.0003, 0.0), [0.0032, 0.0028], [0.0026, 0.0022], coat);
            b.taper(head.at(0.45, -0.0006, 0.0), head.at(1.0, -0.0009, 0.0), [0.0019, 0.0018], [0.0014, 0.0013], shade(coat, 1.04));
            // the ears, upright and pointed, pale inside and rufous behind
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.15, 0.0008, 0.0009 * side);
                let toward = (Vec3::Y * 0.85 + head.up * 0.2 + out * 0.3).normalize();
                b.ear(root, (head.dir + out * 0.25).normalize(), toward, [0.0017 * ear, 0.0011 * ear, 0.003 * ear], pale, rufous);
            }
            // the bushy tail, hanging, its tip black
            let (root, tip) = (v(-0.0048, 0.0076, 0.0), v(-0.0096, 0.0036, 0.0));
            let along = (tip - root).normalize();
            b.taper(root, tip, [0.0024, 0.0024], [0.0027, 0.0027], coat);
            b.taper(tip, tip + along * 0.0019, [0.0027, 0.0027], [0.0014, 0.0014], dark);
        }
        Form::Mongoose => {
            // (as fine as the far view draws its young behind their mother, at 0.6)
            let coat = var(*f.mongoose);
            let dark = *f.mongoose_dark;
            b.legs([0.0026, -0.0032], 0.0009, 0.0026, -0.001, 0.0015, 0.0012 * step, dark);
            // the long low body, a little higher at the hips, coarse and grizzled
            b.taper(v(-0.0046, 0.0032, 0.0), v(0.0034, 0.003, 0.0), [0.0026, 0.0028], [0.0024, 0.0026], coat);
            // the small pointed head, held up to watch on its neck or down to nose the ground, its
            // muzzle dark (its ears, small, round and close to its head, are finer than the far
            // view draws)
            let head = Head::between([v(0.0048, 0.0052, 0.0), v(0.0052, 0.0026, 0.0)], [-0.2, -1.0], 0.0034, h);
            b.limb(v(0.0026, 0.0034, 0.0), head.at(0.3, 0.0, 0.0), 0.0019, 0.0021, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(0.5, -0.0002, 0.0), [0.0024, 0.0023], [0.0021, 0.002], coat);
            b.spike(head.at(0.45, -0.0003, 0.0), head.at(1.0, -0.0005, 0.0), [0.0017, 0.0016], shade(dark, 1.3));
            // the tail, as long as its body, trailing low behind, and its black tuft, which closes
            // its end
            let (root, tip) = (v(-0.0042, 0.0034, 0.0), v(-0.0102, 0.0016, 0.0));
            let along = (tip - root).normalize();
            b.limb(root, tip, 0.0018, 0.0018, coat);
            b.spike(tip - along * 0.0001, tip + along * 0.0019, [0.002, 0.002], dark);
        }
        Form::CapeHare | Form::MountainHare | Form::SnowshoeHare => {
            // the hares of the north the Cape hare's shape: the mountain hare a ninth again as
            // large, the snowshoe hare a little smaller, each with shorter ears; grey-brown in
            // summer and white in winter, the tips of their ears dark the year round; the
            // mountain hare's tail white the year round, and the snowshoe hare's coloured above
            // as its back is, its hind feet long, broad and pale
            let (coat, white, dark, top, foot, ear, feet) = match a.form {
                Form::CapeHare => {
                    let coat = var(*f.cape_hare);
                    (coat, *f.cape_hare_white, *f.cape_hare_dark, Some(*f.cape_hare_dark), shade(coat, 0.9), 0.0027, None)
                }
                Form::MountainHare => {
                    b.s *= MOUNTAIN_HARE;
                    let coat = var(mix(*f.mountain_hare, *f.mountain_hare_winter, a.coat));
                    (coat, *f.mountain_hare_winter, *f.mountain_hare_dark, None, shade(coat, 0.9), 0.0019, None)
                }
                _ => {
                    b.s *= SNOWSHOE_HARE;
                    let coat = var(mix(*f.snowshoe_hare, *f.snowshoe_hare_winter, a.coat));
                    let pale = mix(*f.snowshoe_hare_feet, *f.snowshoe_hare_winter, a.coat);
                    (coat, *f.snowshoe_hare_winter, *f.snowshoe_hare_dark, Some(coat), pale, 0.0018, Some(SNOWSHOE_FEET))
                }
            };
            // crouched higher than the rabbit, or in a hop: off the ground in the air, its long
            // hind feet pushing off behind it and landing under it, its fore feet reaching ahead
            let hop = step != 0.0;
            let up = Vec3::Y * if hop && step.abs() < 0.9 { 0.0014 } else { 0.0 };
            let t = (step + 1.0) * 0.5;
            let (heel, toe, fore) = if hop {
                (v(-0.0032, 0.0013, 0.0).lerp(v(-0.0021, 0.0005, 0.0), t), v(-0.0054, -0.0003, 0.0).lerp(v(0.0014, -0.0002, 0.0), t), v(0.003, 0.001, 0.0).lerp(v(0.0024, -0.0003, 0.0), t))
            } else {
                (v(-0.0024, 0.0005, 0.0), v(0.0008, 0.0001, 0.0), v(0.0019, -0.0003, 0.0))
            };
            let (toe, sole) = match feet {
                Some(k) => (heel + (toe - heel) * k, 0.0015),
                None => (toe, 0.0012),
            };
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0011 * side;
                b.spike(heel + up + z, toe + up + z, [sole, 0.0012], foot);
                b.limb(v(-0.0013, 0.0021, 0.0) + up + z * 0.9, heel + up + z, 0.0013, 0.0013, coat);
                b.limb(v(0.0012, 0.0021, 0.0) + up + z * 0.7, fore + up + z * 0.7, 0.0012, 0.0012, shade(coat, 0.95));
            }
            // the body, higher at the shoulders than the rabbit's, and its tail, white below and
            // black above
            b.taper(v(-0.0031, 0.0019, 0.0) + up, v(0.0015, 0.0023, 0.0) + up, [0.0029, 0.0028], [0.0022, 0.0022], coat);
            let tail = Trunk { from: v(-0.0041, 0.0021, 0.0) + up, to: v(-0.0026, 0.0026, 0.0) + up, a: [0.0014, 0.0013], b: [0.0014, 0.0013] };
            b.trunk(&tail, white);
            if let Some(top) = top {
                b.mark(tail.back(patch([0.0, 1.0], [-1.0, 1.0])), top);
            }
            // the head, watching or down to the grass, and the long ears up, or laid back along it
            // as it grazes, their tips black
            let head = Head::between([v(0.0016, 0.0035, 0.0) + up, v(0.0021, 0.0018, 0.0) + up], [-0.4, -1.2], 0.0023, h);
            b.taper(head.at(-0.35, 0.0, 0.0), head.at(1.0, -0.0002, 0.0), [0.0017, 0.0017], [0.0013, 0.0013], shade(coat, 1.04));
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.15, 0.0006, 0.0006 * side);
                let toward = (Vec3::Y * (0.9 - 0.65 * h) - Vec3::X * (0.15 + 0.8 * h) + out * 0.2).normalize();
                let facing = (Vec3::X * (0.9 - 0.6 * h) + Vec3::Y * (0.15 + 0.8 * h) + out * 0.3).normalize();
                // (its black tip, finer than the far view draws as a part of its own, is the ear
                // shading to black toward its point)
                b.ear_tipped(root, facing, toward, [0.0012, 0.0009, ear], shade(coat, 1.15), shade(coat, 0.95), dark);
            }
        }
        Form::Tamarin => {
            let (coat, white, face) = (var(*f.tamarin), *f.tamarin_white, *f.tamarin_face);
            // sitting up in a fork with its back to the stem, as the koala sits (its feet on the
            // site's origin is its rump on the fork): its legs drawn up before it, its feet gripping
            // the bark below, its hands on its knees; its hind parts brown, its shoulders and its
            // arms white
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0007 * side;
                let (hip, knee, foot) = (v(0.0011, 0.0006, 0.0) + z, v(0.003, 0.0012, 0.0) + z * 1.1, v(0.0026, -0.0008, 0.0) + z);
                b.limb(hip, knee, 0.00105, 0.00105, coat);
                b.limb(knee, foot, 0.00105, 0.00105, shade(coat, 0.9));
            }
            b.taper(v(0.00095, 0.0003, 0.0), v(0.001, 0.0019, 0.0), [0.0019, 0.0019], [0.0018, 0.0018], coat);
            b.taper(v(0.001, 0.0016, 0.0), v(0.0012, 0.0029, 0.0), [0.0018, 0.0018], [0.0017, 0.0016], white);
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0009 * side;
                b.limb(v(0.0014, 0.0025, 0.0) + z, v(0.0031, 0.0013, 0.0) + z * 0.8, 0.00105, 0.00105, white);
            }
            // the small round head, bare and black, watching or looking down (its ears, large for
            // its head, are finer than the far view draws)
            let head = Head::between([v(0.0012, 0.0039, 0.0), v(0.0024, 0.0026, 0.0)], [0.1, -1.25], 0.0017, h);
            b.taper(head.at(-0.15, 0.0001, 0.0), head.at(1.0, -0.0003, 0.0), [0.0017, 0.0017], [0.0014, 0.0013], face);
            // the long tail, hanging straight down from under it
            b.limb(v(0.0013, 0.0005, 0.0), v(0.0015, -0.004, 0.0), 0.00105, 0.00105, coat);
            b.spike(v(0.0015, -0.004, 0.0), v(0.0016, -0.0056, 0.0), [0.00105, 0.00105], shade(coat, 0.9));
        }
        Form::Howler => {
            let coat = var(*f.howler);
            let face = *f.howler_face;
            // sitting hunched in a fork with its back to the stem: its legs drawn up before it, its
            // feet gripping the bark below, its long arms down over its knees
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0013 * side;
                let (hip, knee, foot) = (v(0.002, 0.0009, 0.0) + z, v(0.0052, 0.0016, 0.0) + z * 1.1, v(0.0046, -0.0014, 0.0) + z);
                b.limb(hip, knee, 0.0014, 0.0014, coat);
                b.limb(knee, foot, 0.0012, 0.0012, shade(coat, 0.9));
            }
            b.taper(v(0.00185, 0.0004, 0.0), v(0.0023, 0.0054, 0.0), [0.0036, 0.0037], [0.0033, 0.0032], coat);
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0017 * side;
                b.limb(v(0.0027, 0.0048, 0.0) + z, v(0.0054, 0.0021, 0.0) + z * 0.85, 0.0011, 0.0011, shade(coat, 0.94));
            }
            // the head low between its shoulders, coppery over the bare black face, watching or
            // bowed; and the beard over the swollen throat that roars
            let head = Head::between([v(0.0026, 0.0068, 0.0), v(0.0038, 0.0052, 0.0)], [-0.25, -1.25], 0.003, h);
            b.taper(head.at(-0.15, 0.0003, 0.0), head.at(0.55, 0.0, 0.0), [0.0028, 0.0028], [0.0026, 0.0024], coat);
            b.taper(head.at(0.45, -0.0004, 0.0), head.at(1.0, -0.0008, 0.0), [0.0022, 0.0022], [0.0018, 0.0015], face);
            b.lump(head.at(0.3, -0.0014, 0.0), head.at(0.75, -0.0021, 0.0), 0.0024, 0.0018, shade(coat, 0.82));
            // the long tail, hanging from under it and curling at its end, as it grips a limb
            let (root, low, end) = (v(0.0017, 0.0006, 0.0), v(0.002, -0.0068, 0.0), v(0.0036, -0.0088, 0.0));
            b.limb(root, low, 0.0011, 0.0011, coat);
            b.limb(low, end, 0.0011, 0.0011, coat);
            b.spike(end, end + v(0.0006, 0.0012, 0.0), [0.0011, 0.0011], shade(coat, 0.95));
        }
        Form::SquirrelMonkey => {
            let (coat, limbs) = (var(*f.squirrel_monkey), *f.squirrel_monkey_limbs);
            let (white, dark) = (*f.squirrel_monkey_face, *f.squirrel_monkey_dark);
            // sitting up in a fork with its back to the stem, its yellow-orange legs drawn up and
            // its arms on its knees, its back olive-grey
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0008 * side;
                let (hip, knee, foot) = (v(0.0012, 0.0007, 0.0) + z, v(0.0035, 0.0014, 0.0) + z * 1.1, v(0.003, -0.0009, 0.0) + z);
                b.limb(hip, knee, 0.0011, 0.0011, limbs);
                b.limb(knee, foot, 0.001, 0.001, shade(limbs, 0.92));
            }
            b.taper(v(0.00105, 0.0003, 0.0), v(0.0013, 0.0034, 0.0), [0.0021, 0.0021], [0.0019, 0.0018], coat);
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.001 * side;
                b.limb(v(0.0015, 0.003, 0.0) + z, v(0.0036, 0.0016, 0.0) + z * 0.8, 0.001, 0.001, limbs);
            }
            // the round head: the white mask of its face under a dark cap, and its black muzzle
            let head = Head::between([v(0.0014, 0.0044, 0.0), v(0.0025, 0.0033, 0.0)], [0.0, -1.25], 0.002, h);
            b.taper(head.at(-0.15, 0.0001, 0.0), head.at(0.75, 0.0, 0.0), [0.0019, 0.0019], [0.0016, 0.0015], white);
            b.lump(head.at(-0.25, 0.0005, 0.0), head.at(0.55, 0.0006, 0.0), 0.0018, 0.0012, dark);
            b.taper(head.at(0.45, -0.0003, 0.0), head.at(1.1, -0.0004, 0.0), [0.0015, 0.0014], [0.0014, 0.0013], dark);
            // the long tail, hanging straight down from under it to its black tip
            b.limb(v(0.0014, 0.0005, 0.0), v(0.0016, -0.0042, 0.0), 0.001, 0.001, coat);
            b.spike(v(0.0016, -0.0042, 0.0), v(0.0017, -0.0062, 0.0), [0.001, 0.001], dark);
        }
        Form::Sloth => {
            let coat = var(*f.sloth);
            let face = *f.sloth_face;
            // curled in a fork with its back to the stem, asleep or looking out: a ball of shaggy
            // fur, its legs drawn up, its feet gripping the bark below, its long arms round its
            // knees, its hooked hands at its feet
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0015 * side;
                let (hip, knee, foot) = (v(0.0024, 0.001, 0.0) + z, v(0.0048, 0.0018, 0.0) + z * 1.05, v(0.0042, -0.0012, 0.0) + z * 0.9);
                b.limb(hip, knee, 0.0016, 0.0016, coat);
                b.limb(knee, foot, 0.0013, 0.0013, shade(coat, 0.9));
            }
            b.taper(v(0.0022, 0.0004, 0.0), v(0.0024, 0.0048, 0.0), [0.0046, 0.0044], [0.0042, 0.0038], coat);
            b.lump(v(0.0016, 0.0009, 0.0), v(0.0032, 0.0012, 0.0), 0.0044, 0.003, coat);
            for side in [1.0, -1.0] {
                let z = Vec3::Z * 0.0019 * side;
                let (shoulder, elbow, hand) = (v(0.003, 0.0042, 0.0) + z, v(0.0056, 0.0026, 0.0) + z * 0.75, v(0.0052, 0.001, 0.0) + z * 0.35);
                b.limb(shoulder, elbow, 0.0012, 0.0012, shade(coat, 0.95));
                b.limb(elbow, hand, 0.0011, 0.0011, shade(coat, 0.95));
            }
            // the small round head, looking out or bowed onto its chest, its face pale
            let head = Head::between([v(0.0032, 0.0058, 0.0), v(0.0043, 0.0042, 0.0)], [-0.15, -1.3], 0.0022, h);
            b.taper(head.at(-0.2, 0.0002, 0.0), head.at(0.6, 0.0, 0.0), [0.0026, 0.0026], [0.0024, 0.0022], coat);
            b.taper(head.at(0.35, -0.0002, 0.0), head.at(1.05, -0.0004, 0.0), [0.0021, 0.0019], [0.0016, 0.0014], face);
        }
        Form::Agouti => {
            let (coat, rump) = (var(*f.agouti), var(*f.agouti_rump));
            // on long slender legs, higher at the rump, the rump rounded and bright orange-red
            b.legs([0.0024, -0.0024], 0.0009, 0.0034, -0.0008, 0.00093, 0.0012 * step, shade(coat, 0.75));
            b.taper(v(-0.0028, 0.0042, 0.0), v(0.0026, 0.0034, 0.0), [0.0032, 0.0034], [0.0026, 0.0025], coat);
            b.taper(v(-0.0042, 0.004, 0.0), v(-0.0016, 0.0044, 0.0), [0.0032, 0.0032], [0.0034, 0.0036], rump);
            // the small head, held up to watch or down to the fallen fruit (its short round ears
            // and the stub of its tail are finer than the far view draws)
            let head = Head::between([v(0.0034, 0.0055, 0.0), v(0.004, 0.0032, 0.0)], [-0.35, -1.2], 0.0028, h);
            b.limb(v(0.0022, 0.0036, 0.0), head.at(0.25, -0.0003, 0.0), 0.0016, 0.0018, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.7, -0.0002, 0.0), [0.0021, 0.0023], [0.0016, 0.0017], shade(coat, 1.04));
            b.spike(head.at(0.65, -0.0002, 0.0), head.at(1.0, -0.0004, 0.0), [0.0016, 0.0017], shade(coat, 1.04));
        }
        Form::Peccary => {
            let coat = var(*f.peccary);
            let (dark, collar) = (*f.peccary_dark, *f.peccary_collar);
            b.legs([0.0032, -0.0034], 0.0011, 0.004, -0.001, 0.001, 0.0014 * step, dark);
            // the body, deep and high at the shoulders, and the crest of longer bristles along its
            // back
            let trunk = Trunk { from: v(-0.0048, 0.0048, 0.0), to: v(0.0032, 0.0053, 0.0), a: [0.0036, 0.004], b: [0.0042, 0.0048] };
            b.trunk(&trunk, coat);
            b.taper(v(-0.003, 0.0068, 0.0), v(0.003, 0.0077, 0.0), [0.0014, 0.0013], [0.0014, 0.0015], dark);
            // the pale collar, from over its shoulders down and forward round its throat
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, [(0.78, 1.0), (0.92, 1.0), (0.99, -0.5), (0.85, -0.5)]), collar);
            }
            // the wedge of its head, held low, or down to root, ending in the disc of its snout
            let head = Head::between([v(0.0048, 0.0066, 0.0), v(0.0058, 0.0036, 0.0)], [-0.5, -1.2], 0.0056, h);
            b.limb(v(0.0018, 0.005, 0.0), head.at(0.25, 0.0, 0.0), 0.0034, 0.0042, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.75, -0.0004, 0.0), [0.0034, 0.004], [0.0017, 0.0019], coat);
            b.taper(head.at(0.72, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0017, 0.0019], [0.0015, 0.0017], dark);
            b.lump(head.at(0.0, -0.0019, 0.0), head.at(0.34, -0.0016, 0.0), 0.0028, 0.0013, collar);
            // the small upright ears
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.0015, 0.0012 * side);
                let toward = (Vec3::Y * 0.8 + head.up * 0.2 + out * 0.3 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir + out * 0.3).normalize(), toward, [0.0018, 0.0013, 0.0018], shade(coat, 0.8), dark);
            }
        }
        Form::Caiman => {
            let coat = var(*f.caiman);
            let bands = *f.caiman_bands;
            // the legs out to the sides from the body and bent down to the mud, as the water
            // monitor's, thicker
            for (lx, side, sign) in [(0.0036, 1.0, 1.0), (0.0036, -1.0, -1.0), (-0.0036, 1.0, -1.0), (-0.0036, -1.0, 1.0)] {
                let (root, elbow) = (v(lx, 0.0024, 0.0022 * side), v(lx + 0.0008 * step * sign, 0.0026, 0.0048 * side));
                b.limb(root, elbow, 0.0016, 0.0016, coat);
                b.limb(elbow - Vec3::Y * 0.0004, v(lx + 0.0022 * step * sign, -0.001, 0.0052 * side), 0.0015, 0.0015, coat);
            }
            // the long low body, broad and flat, banded dark across its back
            let trunk = Trunk { from: v(-0.005, 0.0028, 0.0), to: v(0.0052, 0.003, 0.0), a: [0.0054, 0.0028], b: [0.0056, 0.003] };
            b.trunk(&trunk, coat);
            for k in 0..4 {
                let t = 0.1 + 0.22 * k as f32;
                b.mark(trunk.back(patch([t, t + 0.1], [-0.85, 0.85])), bands);
            }
            // the neck, and the long flat snout raised to watch or laid on the mud
            let head = Head::between([v(0.0068, 0.0048, 0.0), v(0.007, 0.0024, 0.0)], [-0.05, -0.32], 0.0066, h);
            b.taper(v(0.0046, 0.003, 0.0), head.at(0.15, -0.0003, 0.0), [0.0044, 0.0026], [0.0036, 0.0022], coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.4, -0.0002, 0.0), [0.0036, 0.0022], [0.0026, 0.0016], shade(coat, 1.05));
            b.taper(head.at(0.38, -0.0002, 0.0), head.at(1.0, -0.0004, 0.0), [0.0026, 0.0016], [0.0018, 0.0011], shade(coat, 1.05));
            // the tail, as long as the rest of it, flattened from side to side, banded, drawn out to
            // its point
            let tail = [v(-0.0046, 0.003, 0.0), v(-0.0086, 0.0024, 0.0), v(-0.0124, 0.0015, 0.0), v(-0.0158, 0.0009, 0.0)];
            let size = [[0.0036, 0.0026], [0.0024, 0.0022], [0.0016, 0.0017]];
            for k in 0..2 {
                let seg = Trunk { from: tail[k], to: tail[k + 1], a: size[k], b: size[k + 1] };
                b.trunk(&seg, coat);
                for t in [0.15, 0.58] {
                    b.mark(seg.back(patch([t, t + 0.3], [-1.0, 1.0])), bands);
                }
            }
            b.spike(tail[2], tail[3], size[2], coat);
        }
        Form::Wildebeest => {
            let young = a.size < YOUNG;
            let coat = var(*f.wildebeest);
            let (dark, horn) = (*f.wildebeest_dark, *f.horn);
            b.legs([0.0074, -0.0088], 0.0024, 0.0125, -0.0012, 0.0017, 0.0028 * step, mix(coat, dark, 0.5));
            // high at the shoulders and sloping down to the rump, a hump over the shoulders, and
            // the darker bands down its forequarters (a calf's coat is plain)
            let trunk = Trunk { from: v(-0.0125, 0.0142, 0.0), to: v(0.0095, 0.0158, 0.0), a: [0.0066, 0.0084], b: [0.0074, 0.0104] };
            b.trunk(&trunk, coat);
            b.taper(v(0.0012, 0.0194, 0.0), v(0.0094, 0.0198, 0.0), [0.0054, 0.003], [0.0064, 0.0054], coat);
            if !young {
                for side in [1.0, -1.0] {
                    for k in 0..4 {
                        let t = 0.6 + 0.095 * k as f32;
                        b.mark(trunk.side(side, [(t, 1.0), (t + 0.052, 1.0), (t + 0.037, -0.3), (t - 0.015, -0.3)]), shade(coat, 0.7));
                    }
                }
            }
            // the broad dark head, held low to watch or down to graze, on its thick neck
            let head = Head::between([v(0.0128, 0.0205, 0.0), v(0.0142, 0.0082, 0.0)], [-1.0, -1.45], 0.0078, h);
            let (from, to) = (v(0.0078, 0.0168, 0.0), head.at(0.3, -0.0006, 0.0));
            b.limb(from, to, 0.0052, 0.0066, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(1.0, -0.0004, 0.0), [0.0044, 0.0046], [0.0036, 0.0034], dark);
            if !young {
                // the upright black mane along the top of its neck, and the white beard hanging
                // down its throat
                let (_, up) = frame(to - from);
                b.limb(from + up * 0.0024 - (to - from).normalize() * 0.002, head.at(-0.02, 0.0018, 0.0), 0.0011, 0.0022, dark);
                b.lump(head.at(0.2, -0.0024, 0.0), v(0.0104, 0.0132, 0.0), 0.0016, 0.0018, *f.wildebeest_beard);
            }
            // its small ears out to the sides, and its horns over them, out to the sides from the
            // top of its head and then up
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.18, 0.0004, 0.0018 * side);
                let toward = (out * 0.85 - head.dir * 0.3 + head.up * 0.1).normalize();
                b.ear(root, (head.dir * 0.7 + out * 0.4).normalize(), toward, [0.0019, 0.0014, 0.0026], shade(coat, 1.2), dark);
                if !young {
                    let root = head.at(0.1, 0.0016, 0.0012 * side);
                    let bend = root + out * 0.0032 - head.dir * 0.0004;
                    let tip = bend + (head.up * 0.5 - head.dir * 0.6).normalize() * 0.0034 - out * 0.0004;
                    b.lump(root - out * 0.001, bend, 0.0015, 0.0015, horn);
                    b.spike(bend, tip, [0.0015, 0.0015], horn);
                }
            }
            // the long black tail, hanging nearly to its hocks
            if !young {
                b.limb(v(-0.0122, 0.0176, 0.0), v(-0.0134, 0.0092, 0.0), 0.0012, 0.0012, dark);
                b.spike(v(-0.0134, 0.0092, 0.0), v(-0.0136, 0.0068, 0.0), [0.0016, 0.0016], dark);
            }
        }
        Form::Zebra => {
            let young = a.size < YOUNG;
            let (white, black) = (var(*f.zebra), *f.zebra_stripes);
            // its legs, striped to the hooves
            b.legs_banded([0.0078, -0.0084], 0.0024, 0.013, -0.0012, 0.0019, 0.0028 * step, &[white, white, black, white, black, white, black]);
            // the round body, as high at the rump as at the withers
            let trunk = Trunk { from: v(-0.0118, 0.0152, 0.0), to: v(0.0108, 0.0154, 0.0), a: [0.0078, 0.0098], b: [0.0074, 0.0098] };
            b.trunk(&trunk, white);
            // its stripes, broad and slanting back as they go down its haunch, upright over its
            // back and down its sides from the flank to the shoulder, and the black line along its
            // back (no finer than the far view draws, on a foal either)
            for t in [0.12, 0.25, 0.38] {
                b.mark(trunk.back(patch([t, t + 0.07], [-1.0, 1.0])), black);
                for side in [1.0, -1.0] {
                    b.mark(trunk.side(side, [(t, 1.0), (t + 0.07, 1.0), (t - 0.03, -0.8), (t - 0.1, -0.8)]), black);
                }
            }
            for t in [0.5, 0.62, 0.74, 0.86] {
                b.mark(trunk.back(patch([t, t + 0.066], [-1.0, 1.0])), black);
                for side in [1.0, -1.0] {
                    b.mark(trunk.side(side, patch([t, t + 0.066], [-1.0, 1.0])), black);
                }
            }
            b.mark(trunk.back(patch([0.02, 0.98], [-0.2, 0.2])), black);
            // the head, held up on its deep neck or down to graze, the neck striped round, the
            // upright black mane along its top, and the black muzzle
            let head = Head::between([v(0.0148, 0.0256, 0.0), v(0.0162, 0.009, 0.0)], [-0.85, -1.45], 0.0085, h);
            let neck = Trunk { from: v(0.0084, 0.0172, 0.0), to: head.at(0.15, -0.0004, 0.0), a: [0.0056, 0.0096], b: [0.0038, 0.0054] };
            b.trunk(&neck, white);
            for t in [0.18, 0.48, 0.78] {
                for side in [1.0, -1.0] {
                    b.mark(neck.side(side, patch([t, t + 0.17], [-1.0, 1.0])), black);
                }
            }
            let (_, up) = frame(neck.to - neck.from);
            b.limb(neck.from + up * 0.0036 - (neck.to - neck.from).normalize() * 0.002, head.at(-0.02, 0.0018, 0.0), 0.0014, 0.0024, black);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.7, -0.0004, 0.0), [0.004, 0.0052], [0.003, 0.0038], white);
            b.taper(head.at(0.66, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.003, 0.0038], [0.0028, 0.0032], black);
            // its large ears, upright, their tips black
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0012, 0.0013 * side);
                let toward = (Vec3::Y * 0.8 + head.up * 0.2 + out * 0.35 - head.dir * 0.1).normalize();
                b.ear_tipped(root, (head.dir + out * 0.35).normalize(), toward, [0.0022, 0.0014, 0.0036], white, shade(white, 0.92), black);
            }
            // the tail, and the black switch at its end
            if !young {
                b.limb(v(-0.0116, 0.0186, 0.0), v(-0.013, 0.0108, 0.0), 0.0013, 0.0013, white);
                b.spike(v(-0.013, 0.0108, 0.0), v(-0.0133, 0.0072, 0.0), [0.0018, 0.0018], black);
            }
        }
        Form::ThomsonsGazelle => {
            let coat = var(*f.thomsons_gazelle);
            let (band, white) = (*f.thomsons_band, *f.thomsons_white);
            b.legs([0.0052, -0.0056], 0.0013, 0.0098, -0.0012, 0.0011, 0.0022 * step, shade(coat, 0.92));
            let trunk = Trunk { from: v(-0.0066, 0.0097, 0.0), to: v(0.0062, 0.01, 0.0), a: [0.0036, 0.0048], b: [0.0038, 0.0054] };
            b.trunk(&trunk, coat);
            // the black band along its flank, the white of its belly under it, its white rump and
            // its short black tail
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.14, 0.86], [-0.56, -0.08])), band);
                b.mark(trunk.side(side, patch([0.08, 0.92], [-1.0, -0.56])), white);
            }
            b.lump(v(-0.0072, 0.0098, 0.0), v(-0.0061, 0.0099, 0.0), 0.0032, 0.0038, white);
            b.limb(v(-0.0064, 0.0116, 0.0), v(-0.0073, 0.0096, 0.0), 0.0011, 0.0011, band);
            b.spike(v(-0.0073, 0.0096, 0.0), v(-0.0075, 0.0084, 0.0), [0.0013, 0.0013], band);
            // the head, high on its slender neck or down to graze, and the white of its throat
            let head = Head::between([v(0.0076, 0.0158, 0.0), v(0.0088, 0.0052, 0.0)], [-0.55, -1.4], 0.0044, h);
            b.limb(v(0.0046, 0.0108, 0.0), head.at(0.35, 0.0, 0.0), 0.0019, 0.0024, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.0026, 0.003], [0.0017, 0.0018], shade(coat, 1.04));
            b.lump(head.at(0.04, -0.0013, 0.0), head.at(0.38, -0.0014, 0.0), 0.0018, 0.0014, white);
            // its ears, up and out, white inside
            b.gazelle_ears(&head, [0.0016, 0.0011, 0.0027], white, shade(coat, 0.9));
            if a.male {
                // ringed, rising up and back from the brow, their tips turned forward
                b.gazelle_horns(&head, 0.0006, [0.0032, 0.0014, 0.0005], [0.0026, 0.0007, 0.0001], 0.0013, *f.horn);
            }
        }
        Form::Impala => {
            let young = a.size < YOUNG;
            let coat = var(*f.impala);
            let (flank, white, dark) = (var(*f.impala_flank), *f.impala_white, *f.impala_dark);
            b.legs([0.0068, -0.0074], 0.0018, 0.0118, -0.0012, 0.0014, 0.0026 * step, shade(flank, 0.92));
            let trunk = Trunk { from: v(-0.0092, 0.0122, 0.0), to: v(0.0084, 0.0127, 0.0), a: [0.005, 0.0062], b: [0.0052, 0.0068] };
            b.trunk(&trunk, coat);
            // the tan of its flanks under the red-brown of its back, the white under its belly,
            // and the black line down the back of each thigh
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.1, 0.98], [-1.0, -0.1])), flank);
                if !young {
                    b.mark(trunk.side(side, [(0.03, 0.7), (0.088, 0.7), (0.078, -0.7), (0.02, -0.7)]), dark);
                }
            }
            b.lump(v(-0.0066, 0.0094, 0.0), v(0.006, 0.0097, 0.0), 0.0042, 0.0016, white);
            // the tail, white beneath and black down its top
            if !young {
                let tail = Trunk { from: v(-0.0086, 0.0146, 0.0), to: v(-0.0104, 0.0114, 0.0), a: [0.0015, 0.0014], b: [0.0014, 0.0013] };
                b.trunk(&tail, white);
                b.mark(tail.back(patch([0.0, 1.0], [-0.9, 0.9])), dark);
            }
            // the head, high on its neck or down to graze, the white of its throat, and its large
            // ears, white inside and tipped black
            let head = Head::between([v(0.0106, 0.0214, 0.0), v(0.0124, 0.006, 0.0)], [-0.6, -1.4], 0.0052, h);
            b.limb(v(0.0062, 0.0138, 0.0), head.at(0.4, 0.0, 0.0), 0.0024, 0.003, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.0031, 0.0036], [0.002, 0.0021], coat);
            b.lump(head.at(0.06, -0.0017, 0.0), head.at(0.42, -0.0018, 0.0), 0.0022, 0.0018, white);
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0009, 0.0011 * side);
                let toward = (Vec3::Y * 0.55 + head.up * 0.25 + out * 0.7 - head.dir * 0.15).normalize();
                b.ear_tipped(root, (head.dir + out * 0.4).normalize(), toward, [0.002, 0.0013, 0.0032], white, coat, dark);
            }
            if a.male && !young {
                let horn = *f.horn;
                for side in [1.0, -1.0] {
                    // up, back and out, then up and forward, and up again at their tips: a lyre
                    let out = Vec3::Z * side;
                    let root = head.at(0.2, 0.0011, 0.0007 * side);
                    let p1 = root + head.up * 0.0042 - head.dir * 0.0026 + out * 0.0016;
                    let p2 = p1 + head.up * 0.0034 + head.dir * 0.0014 + out * 0.0008;
                    let tip = p2 + head.up * 0.0022 - head.dir * 0.0002 - out * 0.0005;
                    b.taper(root - head.up * 0.0006, p1, [0.0015, 0.0015], [0.0014, 0.0014], horn);
                    b.taper(p1, p2, [0.0014, 0.0014], [0.0013, 0.0013], horn);
                    b.spike(p2, tip, [0.0013, 0.0013], horn);
                }
            }
        }
        Form::Buffalo => {
            let young = a.size < YOUNG;
            let bull = a.male && !young;
            let coat = var(if young {
                *f.buffalo_calf
            } else if bull {
                *f.buffalo
            } else {
                *f.buffalo_cow
            });
            let horn = *f.horn;
            b.legs([0.0098, -0.0108], 0.0032, 0.0122, -0.0012, 0.0027, 0.003 * step, shade(coat, 0.85));
            // the heavy body, deep at the chest, and the hump of its shoulders
            let trunk = Trunk { from: v(-0.0145, 0.0152, 0.0), to: v(0.0138, 0.016, 0.0), a: [0.01, 0.0112], b: [0.0108, 0.0124] };
            b.trunk(&trunk, coat);
            b.taper(v(0.002, 0.0206, 0.0), v(0.0126, 0.021, 0.0), [0.0074, 0.003], [0.0084, 0.0046], coat);
            // the head held low and its nose out to watch, or down to graze, on its thick neck;
            // its muzzle broad, and darker
            let head = Head::between([v(0.0168, 0.0186, 0.0), v(0.0178, 0.0094, 0.0)], [-0.7, -1.35], 0.0084, h);
            b.limb(v(0.0118, 0.0168, 0.0), head.at(0.3, -0.0006, 0.0), 0.0068, 0.0084, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.82, -0.0004, 0.0), [0.0058, 0.0058], [0.0046, 0.0042], coat);
            b.taper(head.at(0.78, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0046, 0.0042], [0.0044, 0.0038], shade(coat, 0.75));
            // its broad ears, drooping out from under its horns
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.18, 0.0, 0.0027 * side);
                let toward = (out * 0.85 - head.up * 0.35 - head.dir * 0.25).normalize();
                b.ear(root, (head.dir * 0.6 + out * 0.6).normalize(), toward, [0.0024, 0.0014, 0.0036], shade(coat, 1.3), coat);
            }
            if !young {
                // the bull's horns from the boss across the top of his head, down and out and up
                // to their points; the cow's smaller, and with no boss
                let k = if bull { 1.0 } else { 0.75 };
                if bull {
                    b.lump(head.at(0.12, 0.0027, -0.0024), head.at(0.12, 0.0027, 0.0024), 0.0034, 0.0018, shade(horn, 1.15));
                }
                for side in [1.0, -1.0] {
                    let out = Vec3::Z * side;
                    let root = head.at(0.12, 0.0022, 0.0018 * side);
                    let p1 = root + (out * 0.0036 - head.up * 0.0014 + head.dir * 0.0004) * k;
                    let p2 = p1 + (out * 0.0018 + head.up * 0.0026 - head.dir * 0.0008) * k;
                    let tip = p2 + (head.up * 0.0016 - out * 0.0008 - head.dir * 0.0006) * k;
                    b.taper(root - out * 0.0012, p1, [0.0024, 0.002], [0.002, 0.0018], horn);
                    b.taper(p1, p2, [0.002, 0.0018], [0.0017, 0.0016], horn);
                    b.spike(p2, tip, [0.0016, 0.0016], horn);
                }
                // the tail, and its tuft
                b.limb(v(-0.0142, 0.0198, 0.0), v(-0.0156, 0.0096, 0.0), 0.0012, 0.0012, coat);
                b.spike(v(-0.0156, 0.0096, 0.0), v(-0.0158, 0.0072, 0.0), [0.0017, 0.0017], shade(coat, 0.7));
            }
        }
        Form::Giraffe => {
            let young = a.size < YOUNG;
            let cream = var(*f.giraffe);
            let (spot, dark) = (*f.giraffe_patch, *f.giraffe_dark);
            // a number from -0.5 to 0.5 for each corner of each patch, to make them uneven
            let jit = |n: f32| ((n * 12.9898).sin() * 43_758.547).rem_euclid(1.0) - 0.5;
            // a patch's corners, from `t` to `t + dt` along a trunk and `u` to `u + du` over it,
            // each moved a little
            let jagged = |t: f32, dt: f32, u: f32, du: f32, n: f32| -> [(f32, f32); 4] {
                let c = |i: f32, ct: f32, cu: f32| (ct + 0.022 * jit(n * 7.0 + i), cu + 0.09 * jit(n * 7.0 + i + 3.5));
                [c(0.0, t, u), c(1.0, t + dt, u), c(2.0, t + dt, u + du), c(3.0, t, u + du)]
            };
            // the long legs, patched above the knees and pale below
            b.legs_banded([0.0074, -0.0088], 0.0022, 0.0212, -0.0012, 0.0015, 0.0034 * step, &[mix(cream, spot, 0.55), cream]);
            // the short body, high at the withers and sloping to the rump, patched over its back and
            // down its sides
            let trunk = Trunk { from: v(-0.0108, 0.0205, 0.0), to: v(0.0096, 0.0238, 0.0), a: [0.0072, 0.006], b: [0.0078, 0.0098] };
            b.trunk(&trunk, cream);
            for k in 0..6 {
                let n = k as f32;
                for (row, u) in [-0.86, 0.06].into_iter().enumerate() {
                    for side in [1.0, -1.0] {
                        b.mark(trunk.side(side, jagged(0.035 + 0.155 * n, 0.12, u, 0.78, n * 4.0 + row as f32 * 2.0 + side)), spot);
                    }
                }
                for s in [-0.92, 0.08] {
                    b.mark(trunk.back(jagged(0.1 + 0.155 * n, 0.12, s, 0.84, n * 5.0 + s * 3.0 + 40.0).map(|(t, s)| (t.min(0.98), s))), spot);
                }
            }
            // the long neck, patched down its sides, up to watch or reaching down to browse
            let head = Head::between([v(0.0172, 0.0436, 0.0), v(0.0276, 0.0285, 0.0)], [-0.55, -1.15], 0.0058, h);
            let neck = Trunk { from: v(0.0062, 0.0252, 0.0), to: head.at(0.1, -0.0006, 0.0), a: [0.0036, 0.0062], b: [0.0022, 0.0028] };
            b.trunk(&neck, cream);
            for k in 0..6 {
                for side in [1.0, -1.0] {
                    b.mark(neck.side(side, jagged(0.04 + 0.155 * k as f32, 0.12, -0.72, 1.44, k as f32 * 3.0 + side + 80.0)), spot);
                }
            }
            if !young {
                // the short mane down the back of its neck
                let (_, up) = frame(neck.to - neck.from);
                b.limb(neck.from + up * 0.0026 - (neck.to - neck.from).normalize() * 0.002, head.at(-0.02, 0.0012, 0.0), 0.0011, 0.0016, mix(cream, spot, 0.7));
            }
            // the head, pale, its ears out to the sides and its two horns tufted black
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(1.0, -0.0002, 0.0), [0.0027, 0.0031], [0.0021, 0.0024], mix(cream, spot, 0.25));
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.2, 0.0005, 0.0011 * side);
                let toward = (out * 0.85 + head.up * 0.25 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.7 + out * 0.5).normalize(), toward, [0.0021, 0.0018, 0.0027], cream, mix(cream, spot, 0.5));
                if !young {
                    let foot = head.at(0.1, 0.0008, 0.0007 * side);
                    let top = foot + head.up * 0.0026 - head.dir * 0.0004;
                    b.limb(foot, top, 0.001, 0.001, mix(cream, spot, 0.5));
                    b.lump(top - head.up * 0.0002, top + head.up * 0.0012, 0.0014, 0.0014, dark);
                }
            }
            // the tail, and the black tassel at its end
            if !young {
                b.limb(v(-0.0104, 0.0228, 0.0), v(-0.0116, 0.0136, 0.0), 0.0011, 0.0011, cream);
                b.spike(v(-0.0116, 0.0136, 0.0), v(-0.0118, 0.0098, 0.0), [0.0018, 0.0018], dark);
            }
        }
        Form::Elephant => {
            let young = a.size < YOUNG;
            let bull = a.male && !young;
            if bull {
                b.s *= 1.2;
            }
            let coat = var(*f.elephant);
            // the pillars of its legs
            b.legs([0.0108, -0.0128], 0.0052, 0.017, -0.0012, 0.0048, 0.0032 * step, shade(coat, 0.94));
            // the deep body, highest at the shoulders, its barrel, and its rounded rump
            let trunk = Trunk { from: v(-0.0182, 0.0205, 0.0), to: v(0.0142, 0.0214, 0.0), a: [0.017, 0.014], b: [0.0136, 0.0158] };
            b.trunk(&trunk, coat);
            b.lump(v(-0.0124, 0.0198, 0.0), v(0.0058, 0.0206, 0.0), 0.0188, 0.0136, coat);
            b.lump(v(-0.0194, 0.0202, 0.0), v(-0.0168, 0.0206, 0.0), 0.0146, 0.0124, coat);
            // the great head on its short neck, its forehead high, held up to watch or a little
            // down to feed
            let head = Head::between([v(0.0168, 0.0298, 0.0), v(0.0178, 0.0262, 0.0)], [-1.15, -1.45], 0.0092, h);
            b.limb(v(0.012, 0.0232, 0.0), head.at(0.3, -0.002, 0.0), 0.011, 0.0112, coat);
            b.taper(head.at(-0.08, -0.0005, 0.0), head.at(0.85, -0.0012, 0.0), [0.0118, 0.0112], [0.0076, 0.0068], coat);
            // its great ears, hanging flat against its shoulders from the sides of its head
            for side in [1.0, -1.0] {
                let at = |along: f32, up: f32, out: f32| head.at(along, up, out * side);
                let (r0, r1) = (at(0.02, -0.0004, 0.0062), at(0.6, -0.0026, 0.0056));
                let (top, back, lobe) = (at(-0.04, -0.0118, 0.0108), at(0.45, -0.0138, 0.0114), at(1.1, -0.0072, 0.0092));
                let ear = shade(coat, 0.96);
                b.tri(r0, top, back, ear);
                b.tri(r0, back, r1, ear);
                b.tri(r1, back, lobe, ear);
            }
            // the trunk, hanging nearly to the ground as it watches, or reaching down to the grass
            // ahead to feed: a curve from its face, thinning to its tip, which is closed
            let root = head.at(0.75, -0.0016, 0.0);
            let bend = v(0.0232, 0.0128, 0.0).lerp(v(0.0262, 0.0068, 0.0), h);
            let tip = v(0.0236, 0.0038, 0.0).lerp(v(0.029, 0.0011, 0.0), h);
            let curve = |t: f32| quad(root, bend, tip, t);
            for k in 0..6 {
                let (t0, t1) = (k as f32 / 6.0, (k + 1) as f32 / 6.0);
                let (w0, w1) = (0.0046 - 0.0022 * t0, 0.0046 - 0.0022 * t1);
                b.block(curve(t0), curve(t1), [w0, w0], [w1, w1], coat, false);
            }
            b.spike(tip, tip + (tip - curve(0.9)).normalize() * 0.0016, [0.0024, 0.0024], shade(coat, 0.9));
            if !young {
                // the tusks, curving down and forward out of its upper lip and up at their points;
                // a bull's longer and heavier
                let (k, w) = if bull { (1.7, 0.0024) } else { (1.0, 0.0016) };
                for side in [1.0, -1.0] {
                    let root = head.at(0.7, -0.0034, 0.0022 * side);
                    let p1 = root + (head.dir * 0.0034 + head.up * 0.0008) * k + Vec3::Z * (0.0004 * side);
                    let point = p1 + (head.up * 0.0026 + head.dir * 0.0008) * k + Vec3::Z * (0.0002 * side);
                    b.taper(root, p1, [w, w], [w * 0.9, w * 0.9], *f.tusk);
                    b.spike(p1, point, [w * 0.9, w * 0.9], *f.tusk);
                }
                // the thin tail, and its tuft
                b.limb(v(-0.0188, 0.0254, 0.0), v(-0.0198, 0.0152, 0.0), 0.0012, 0.0012, coat);
                b.spike(v(-0.0198, 0.0152, 0.0), v(-0.0199, 0.0128, 0.0), [0.0016, 0.0016], shade(coat, 0.5));
            }
        }
        Form::Warthog => {
            let young = a.size < YOUNG;
            let coat = var(*f.warthog);
            let (mane, legs) = (*f.warthog_mane, shade(coat, 0.85));
            // it kneels on its fore knees to graze, its front lowered
            let low = Vec3::Y * (-0.0034 * h);
            // the hind legs; and the fore legs in two, the knee halfway down as it stands, or on
            // the ground as it kneels, the foot tucked back under it
            for (z, sign) in [(0.0017, -1.0), (-0.0017, 1.0)] {
                b.limb(v(-0.0058, 0.0086, z), v(-0.0058 + 0.0022 * step * sign, -0.0012, z), 0.0017, 0.0017, legs);
            }
            for (z, sign) in [(0.0017, 1.0), (-0.0017, -1.0)] {
                let top = v(0.0052, 0.009, z) + low;
                let knee = v(0.0052 + 0.0011 * step * sign, 0.0042, z).lerp(v(0.0074, -0.0004, z), h);
                let foot = v(0.0052 + 0.0022 * step * sign, -0.0012, z).lerp(v(0.0036, -0.0007, z), h);
                b.limb(top, knee, 0.0017, 0.0017, legs);
                b.limb(knee, foot, 0.0016, 0.0016, legs);
            }
            // the body, deep at the shoulders
            let trunk = Trunk { from: v(-0.0078, 0.0092, 0.0), to: v(0.007, 0.0099, 0.0) + low, a: [0.0058, 0.0058], b: [0.0064, 0.0068] };
            b.trunk(&trunk, coat);
            // the long flat head, held low to watch or down to the grass, ending in the dark disc
            // of its snout
            let head = Head::between([v(0.0088, 0.0122, 0.0), v(0.0102, 0.0072, 0.0)], [-0.55, -1.3], 0.0074, h);
            b.limb(v(0.0048, 0.0098, 0.0) + low, head.at(0.25, -0.0004, 0.0), 0.004, 0.0048, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.76, -0.0004, 0.0), [0.0054, 0.005], [0.003, 0.0028], coat);
            b.taper(head.at(0.74, -0.0004, 0.0), head.at(1.0, -0.0005, 0.0), [0.003, 0.0028], [0.0028, 0.0026], *f.warthog_snout);
            // its small upright ears
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0018, 0.0017 * side);
                let toward = (Vec3::Y * 0.5 + head.up * 0.3 + out * 0.6 - head.dir * 0.3).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.002, 0.0015, 0.0022], shade(coat, 0.8), coat);
            }
            if !young {
                // the mane of long bristles down its neck and back, the warts under its eyes, its
                // tusks curving up and out of the sides of its snout, and its thin tail and its tuft
                b.limb(v(-0.0038, 0.0118, 0.0), head.at(0.0, 0.0018, 0.0), 0.0013, 0.0026, mane);
                for side in [1.0, -1.0] {
                    let out = Vec3::Z * side;
                    let wart = head.at(0.42, 0.0002, 0.0018 * side);
                    b.spike(wart, wart + out * 0.0016 + head.up * 0.0004, [0.0012, 0.0012], coat);
                    let root = head.at(0.8, -0.0006, 0.0011 * side);
                    let bend = root + out * 0.0012 + head.up * 0.0008 - head.dir * 0.0002;
                    b.taper(root, bend, [0.0014, 0.0014], [0.0013, 0.0013], *f.tusk);
                    b.spike(bend, bend + out * 0.0004 + head.up * 0.002 - head.dir * 0.001, [0.0013, 0.0013], *f.tusk);
                }
                b.limb(v(-0.0074, 0.011, 0.0), v(-0.0084, 0.0066, 0.0), 0.001, 0.001, coat);
                b.spike(v(-0.0084, 0.0066, 0.0), v(-0.0086, 0.0052, 0.0), [0.0014, 0.0014], mane);
            }
        }
        Form::Hippo => {
            let young = a.size < YOUNG;
            let coat = var(*f.hippo);
            let pink = *f.hippo_pink;
            // short thick legs under the great barrel of its body, pink low on its sides
            b.legs([0.0098, -0.0105], 0.0048, 0.008, -0.0012, 0.0042, 0.0026 * step, shade(coat, 0.85));
            let trunk = Trunk { from: v(-0.0155, 0.0115, 0.0), to: v(0.0138, 0.012, 0.0), a: [0.0145, 0.0135], b: [0.0152, 0.014] };
            b.trunk(&trunk, coat);
            b.lump(v(-0.0168, 0.0112, 0.0), v(-0.0148, 0.0115, 0.0), 0.0124, 0.0112, coat);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.08, 0.94], [-1.0, -0.6])), pink);
            }
            // the head, held level to watch or down to the grass, on its short thick neck: its
            // eyes and its small ears high on it, its muzzle broader than the rest of it, pink at
            // the jaw
            let head = Head::between([v(0.0162, 0.0172, 0.0), v(0.017, 0.0118, 0.0)], [-0.3, -1.2], 0.0102, h);
            b.limb(v(0.0118, 0.0128, 0.0), head.at(0.25, -0.002, 0.0), 0.0105, 0.0098, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.55, 0.0, 0.0), [0.0082, 0.0074], [0.0068, 0.0064], coat);
            b.lump(head.at(0.5, -0.0008, 0.0), head.at(1.0, -0.0012, 0.0), 0.0094, 0.0068, coat);
            b.lump(head.at(0.38, -0.0034, 0.0), head.at(0.96, -0.0036, 0.0), 0.0084, 0.0026, pink);
            for side in [1.0, -1.0] {
                b.lump(head.at(0.18, 0.0036, 0.0024 * side), head.at(0.42, 0.0036, 0.0024 * side), 0.0024, 0.0022, coat);
                let out = Vec3::Z * side;
                let root = head.at(0.06, 0.0034, 0.0024 * side);
                let toward = (Vec3::Y * 0.7 + head.up * 0.2 + out * 0.4 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir + out * 0.3).normalize(), toward, [0.0024, 0.0016, 0.0022], pink, coat);
            }
            // the short flat tail
            if !young {
                b.limb(v(-0.0165, 0.0146, 0.0), v(-0.0182, 0.011, 0.0), 0.0018, 0.0016, coat);
                b.spike(v(-0.0182, 0.011, 0.0), v(-0.0184, 0.0098, 0.0), [0.0018, 0.0016], coat);
            }
        }
        Form::Lion => {
            let young = a.size < YOUNG;
            let male = a.male && !young;
            if male {
                b.s *= 1.12;
            }
            let coat = var(*f.lion);
            let (pale, dark) = (*f.lion_pale, *f.lion_dark);
            b.legs([0.0076, -0.0086], 0.0026, 0.0102, -0.0012, 0.0028, 0.0032 * step, shade(coat, 0.95));
            // the long body, deep at the chest, pale under its belly
            let trunk = Trunk { from: v(-0.0108, 0.0128, 0.0), to: v(0.0088, 0.0134, 0.0), a: [0.0072, 0.0074], b: [0.0078, 0.009] };
            b.trunk(&trunk, coat);
            b.lump(v(-0.0078, 0.0094, 0.0), v(0.0068, 0.0092, 0.0), 0.006, 0.0016, pale);
            // the broad head, held up to watch or down to drink, its muzzle pale, its round ears
            // black behind
            let head = Head::between([v(0.0118, 0.0193, 0.0), v(0.0132, 0.0098, 0.0)], [-0.35, -1.2], 0.0072, h);
            b.limb(v(0.0074, 0.0142, 0.0), head.at(0.25, -0.0006, 0.0), 0.0058, 0.0064, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.6, 0.0, 0.0), [0.0062, 0.006], [0.0054, 0.0052], coat);
            b.taper(head.at(0.55, -0.0012, 0.0), head.at(1.0, -0.0016, 0.0), [0.0044, 0.0036], [0.0034, 0.0026], pale);
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                // (a male's set higher, out of his mane)
                let root = head.at(0.12, if male { 0.0032 } else { 0.0024 }, 0.0022 * side);
                let toward = (Vec3::Y * 0.7 + head.up * 0.2 + out * 0.45 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, [0.0024, 0.0013, 0.0024], pale, dark);
            }
            if male {
                // his mane, dark, over the back of his head and his neck, and down his chest
                b.lump(head.at(-0.32, 0.0002, 0.0), head.at(0.4, -0.0002, 0.0), 0.0094, 0.0088, *f.lion_mane);
                b.lump(v(0.0074, 0.0122, 0.0), v(0.0112, 0.0112, 0.0), 0.0072, 0.0086, *f.lion_mane);
            }
            // the long tail, hanging in a curve, and its black tuft
            let (p0, c, p2) = (v(-0.0104, 0.0156, 0.0), v(-0.0168, 0.0146, 0.0), v(-0.0176, 0.0058, 0.0));
            let curve = |t: f32| quad(p0, c, p2, t);
            for k in 0..4 {
                b.limb(curve(k as f32 / 4.0), curve((k + 1) as f32 / 4.0), 0.0016, 0.0016, coat);
            }
            let along = (p2 - curve(0.9)).normalize();
            b.lump(p2 - along * 0.0004, p2 + along * 0.0022, 0.0024, 0.0024, dark);
        }
        Form::Hyena => {
            let coat = var(*f.hyena);
            let (spots, dark) = (*f.hyena_spots, *f.hyena_dark);
            // high at the shoulders and sloping down to its rump, its dark spots in rows along its
            // sides
            b.legs([0.0062, -0.0068], 0.0019, 0.0086, -0.0012, 0.0022, 0.0026 * step, shade(coat, 0.9));
            let trunk = Trunk { from: v(-0.0088, 0.0096, 0.0), to: v(0.0074, 0.0112, 0.0), a: [0.0054, 0.0054], b: [0.0062, 0.0074] };
            b.trunk(&trunk, coat);
            for side in [1.0, -1.0] {
                for (row, u) in [0.35, -0.4].into_iter().enumerate() {
                    for k in 0..5 {
                        let t = 0.1 + 0.8 * (k as f32 + 0.25 + 0.5 * row as f32) / 5.0;
                        b.mark(trunk.side(side, patch([t - 0.05, t + 0.05], [u - 0.26, u + 0.26])), spots);
                    }
                }
            }
            // the head, held level to watch or down to the ground, its muzzle dark, its round ears;
            // and the short dark crest along its neck and back
            let head = Head::between([v(0.0098, 0.0163, 0.0), v(0.011, 0.0066, 0.0)], [-0.45, -1.2], 0.0058, h);
            b.limb(v(0.0058, 0.0116, 0.0), head.at(0.3, -0.0004, 0.0), 0.0044, 0.0052, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.6, 0.0, 0.0), [0.0048, 0.0046], [0.004, 0.0038], coat);
            b.taper(head.at(0.56, -0.0006, 0.0), head.at(1.0, -0.0009, 0.0), [0.0032, 0.003], [0.0024, 0.0022], dark);
            b.limb(v(-0.0006, 0.0132, 0.0), head.at(-0.05, 0.0016, 0.0), 0.0012, 0.0016, dark);
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0019, 0.0017 * side);
                let toward = (Vec3::Y * 0.75 + head.up * 0.2 + out * 0.4 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, [0.0022, 0.0012, 0.0024], shade(coat, 0.85), dark);
            }
            // the short bushy tail, hanging, its end dark
            let (root, end) = (v(-0.0084, 0.0112, 0.0), v(-0.0104, 0.0072, 0.0));
            let along = (end - root).normalize();
            b.taper(root, end, [0.0018, 0.0018], [0.0022, 0.0022], coat);
            b.spike(end, end + along * 0.0022, [0.0022, 0.0022], dark);
        }
        Form::Ostrich => {
            // the cock black, his neck and his thighs pink; the hen grey-brown, her neck grey
            let cock = a.male;
            let (body, bare) = if cock { (var(*f.ostrich), *f.ostrich_pink) } else { (var(*f.ostrich_hen), *f.ostrich_hen_neck) };
            let plumes = if cock { *f.ostrich_white } else { shade(body, 1.2) };
            // its two long legs, the bare thighs back and down to the joint and the long shanks
            // forward to the feet, the near one forward in a step
            for (z, sign) in [(0.0019, 1.0), (-0.0019, -1.0)] {
                let hip = v(0.0006, 0.0112, z);
                let joint = v(-0.0012 + 0.0014 * step * sign, 0.006, z * 1.1);
                let foot = v(0.0008 + 0.0036 * step * sign, -0.0012, z * 1.1);
                b.taper(hip, joint, [0.0028, 0.003], [0.0017, 0.0017], bare);
                b.limb(joint + (hip - joint).normalize() * 0.0006, foot, 0.0014, 0.0014, shade(bare, 0.9));
            }
            // the round body, the plumes of its wings along its sides and its tail
            let trunk = Trunk { from: v(-0.0074, 0.0138, 0.0), to: v(0.006, 0.0148, 0.0), a: [0.0066, 0.0076], b: [0.0062, 0.0084] };
            b.trunk(&trunk, body);
            b.lump(v(-0.0042, 0.0174, 0.0), v(0.0034, 0.0178, 0.0), 0.0054, 0.0026, body);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.04, 0.52], [-0.3, 0.8])), plumes);
            }
            b.lump(v(-0.0088, 0.0134, 0.0), v(-0.0068, 0.0138, 0.0), 0.0044, 0.0048, plumes);
            // the long bare neck, up to watch or down to peck at the ground, the cock's ring of
            // white feathers at its foot, and the small flat head
            let head = Head::between([v(0.0092, 0.0296, 0.0), v(0.0132, 0.0032, 0.0)], [-0.15, -1.25], 0.0026, h);
            let (foot, top) = (v(0.0052, 0.0156, 0.0), head.at(0.15, -0.0002, 0.0));
            b.limb(foot, top, 0.0017, 0.0019, bare);
            if cock {
                let along = (top - foot).normalize();
                b.lump(foot + along * 0.0028, foot + along * 0.0046, 0.003, 0.003, plumes);
            }
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.55, -0.0002, 0.0), [0.002, 0.0022], [0.0016, 0.0016], bare);
            b.spike(head.at(0.5, -0.0003, 0.0), head.at(1.0, -0.0004, 0.0), [0.0016, 0.0013], shade(bare, 0.85));
        }
        Form::RedDeer | Form::Maral | Form::YarkandDeer | Form::Sambar => {
            // the red deer, and drawn as it the maral, the Yarkand deer and the sambar: each kind's
            // size; its colours (its summer coat and its winter one, its neck's, its rump
            // patch's); whether its patch is the larger, reaching further onto its haunches; and
            // its stags' antlers, the maral's own (none) or the red deer's, with a trez tine or
            // none (the sambar's) and so many points at the top of each beam (the Yarkand deer's
            // and the sambar's a fork)
            let (big, [summer, winter, neck, rump], larger_patch, tines) = match a.form {
                Form::Maral => (MARAL, [*f.maral, *f.maral_winter, *f.maral_neck, *f.maral_rump], true, None),
                Form::YarkandDeer => (1.0, [*f.yarkand_deer, *f.yarkand_deer_winter, *f.yarkand_deer_neck, *f.yarkand_deer_rump], true, Some((true, 2))),
                Form::Sambar => (SAMBAR, [*f.sambar, *f.sambar, *f.sambar_neck, *f.sambar_rump], false, Some((false, 2))),
                _ => (1.0, [*f.red_deer, *f.red_deer_winter, *f.red_deer_neck, *f.red_deer_rump], false, Some((true, 3))),
            };
            let young = a.size < YOUNG;
            let stag = a.male && !young;
            b.s *= big;
            if stag {
                b.s *= RED_STAG;
            }
            let coat = var(mix(summer, winter, a.coat));
            let dark = mix(neck, shade(winter, 0.8), a.coat);
            b.legs([0.0068, -0.0071], 0.0022, 0.0124, -0.0012, 0.0021, 0.0028 * step, shade(coat, 0.82));
            b.taper(v(-0.0094, 0.0141, 0.0), v(0.0078, 0.0147, 0.0), [0.0055, 0.0059], [0.0059, 0.0064], coat);
            // the pale buff patch over its rump, and the short tail on it
            if larger_patch {
                b.lump(v(-0.0105, 0.0141, 0.0), v(-0.0081, 0.0144, 0.0), 0.0052, 0.005, rump);
            } else {
                b.lump(v(-0.0104, 0.0141, 0.0), v(-0.0087, 0.0143, 0.0), 0.0046, 0.0046, rump);
            }
            if !young {
                b.taper(v(-0.0101, 0.0163, 0.0), v(-0.0111, 0.0146, 0.0), [0.0017, 0.0014], [0.0014, 0.0012], shade(coat, 0.86));
            }
            // the long neck, darker than the body, up to watch or down to graze; a stag's mane
            // shaggy over the length of it
            let head = Head::between([v(0.0132, 0.0262, 0.0), v(0.0148, 0.0084, 0.0)], [-0.55, -1.4], 0.0072, h);
            b.limb(v(0.0062, 0.0156, 0.0), head.at(0.4, 0.0, 0.0), 0.003, 0.0038, dark);
            if stag {
                b.lump(v(0.0072, 0.0152, 0.0), head.at(0.15, -0.0016, 0.0), 0.0042, 0.0058, dark);
            }
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0004, 0.0), [0.0036, 0.0042], [0.0025, 0.0026], shade(coat, 1.04));
            // its ears, up and out to the sides
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0009, 0.0012 * side);
                let toward = (Vec3::Y * 0.6 + head.up * 0.25 + out * 0.65 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0024, 0.0014, 0.0042], rump, shade(coat, 0.9));
            }
            if stag && tines.is_none() {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // each beam long, up and swept well back from the top of the head and out;
                    // low over the face the brow tine and the bez close over it, then the trez,
                    // the long royal where the beam bends back, and the fork at its top: six
                    // points to a side
                    let out = Vec3::Z * side;
                    let root = head.at(0.22, 0.0012, 0.0008 * side);
                    let mid = root + head.up * 0.0068 + out * 0.0032 - head.dir * 0.0036;
                    let top = mid + head.up * 0.0062 + out * 0.0012 - head.dir * 0.0018;
                    b.limb(root - head.up * 0.0006, mid, 0.0014, 0.0014, horn);
                    b.limb(mid, top, 0.0012, 0.0012, horn);
                    for (at, ahead, up) in [(0.1, 0.0044, 0.001), (0.24, 0.0038, 0.0014), (0.62, 0.0032, 0.0016), (1.0, 0.0044, 0.0026)] {
                        let from = root + (mid - root) * at;
                        b.spike(from, from + head.dir * ahead + head.up * up + out * 0.0004, [0.0011, 0.0011], horn);
                    }
                    for (up, ahead, wide) in [(0.0026, 0.0008, 0.0004), (0.0018, -0.0018, 0.0005)] {
                        b.spike(top, top + head.up * up + head.dir * ahead + out * wide, [0.0011, 0.0011], horn);
                    }
                }
            } else if let Some((trez_tine, points)) = tines.filter(|_| stag) {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // each beam up and back from the top of the head and out, bending forward
                    // again at the top; a brow tine and a trez tine forward, and the crown's
                    // three points at its top (Doñana's stags thin of antler, eight to ten points);
                    // the Yarkand deer's top a fork of two, and the sambar's, over its brow tine
                    // alone
                    let out = Vec3::Z * side;
                    let root = head.at(0.22, 0.0012, 0.0008 * side);
                    let mid = root + head.up * 0.0062 + out * 0.003 - head.dir * 0.003;
                    let top = mid + head.up * 0.0058 + out * 0.0012 - head.dir * 0.0006;
                    b.limb(root - head.up * 0.0006, mid, 0.0013, 0.0013, horn);
                    b.limb(mid, top, 0.0012, 0.0012, horn);
                    let brow = root + (mid - root) * 0.14;
                    b.spike(brow, brow + head.dir * 0.0038 + head.up * 0.0012 + out * 0.0004, [0.0011, 0.0011], horn);
                    if trez_tine {
                        let trez = root + (mid - root) * 0.6;
                        b.spike(trez, trez + head.dir * 0.0032 + head.up * 0.0014 + out * 0.0004, [0.0011, 0.0011], horn);
                    }
                    let crown = [(0.0028, 0.0012, 0.0004), (0.0022, -0.0016, 0.0006), (0.0018, 0.0002, -0.0016)];
                    for &(up, ahead, wide) in &crown[..points] {
                        b.spike(top, top + head.up * up + head.dir * ahead + out * wide, [0.0011, 0.0011], horn);
                    }
                }
            }
        }
        Form::FallowDeer => {
            let young = a.size < YOUNG;
            let coat = var(mix(*f.fallow_deer, *f.fallow_deer_winter, a.coat));
            let (white, dark) = (*f.fallow_white, *f.fallow_dark);
            b.legs([0.0056, -0.0058], 0.0019, 0.0102, -0.0012, 0.0016, 0.0024 * step, shade(coat, 0.88));
            let trunk = Trunk { from: v(-0.0077, 0.0114, 0.0), to: v(0.0064, 0.0119, 0.0), a: [0.0047, 0.005], b: [0.005, 0.0055] };
            b.trunk(&trunk, coat);
            // the paler belly, the dark line down its back, and in its summer coat its white
            // spots in rows along its sides over a white line low on its flank (its winter coat
            // plain)
            b.lump(v(-0.0048, 0.0092, 0.0), v(0.0036, 0.0095, 0.0), 0.0041, 0.0016, mix(white, coat, 0.35 + 0.4 * a.coat));
            b.mark(trunk.back(patch([0.03, 0.97], [-0.3, 0.3])), dark);
            if a.coat < 0.5 {
                for side in [1.0, -1.0] {
                    for (row, u) in [0.45, 0.0].into_iter().enumerate() {
                        for k in 0..4 {
                            let t = 0.12 + 0.76 * (k as f32 + 0.25 + 0.5 * row as f32) / 4.0;
                            b.mark(trunk.side(side, patch([t - 0.075, t + 0.075], [u - 0.36, u + 0.36])), white);
                        }
                    }
                    if !young {
                        b.mark(trunk.side(side, patch([0.2, 0.78], [-0.76, -0.38])), white);
                    }
                }
            }
            // the white rump framed in black, and the tail, longer than a red deer's, black
            // above, hanging over it (a fawn's frame and tail finer than the far view draws)
            b.lump(v(-0.0088, 0.0115, 0.0), v(-0.0072, 0.0117, 0.0), 0.0038, 0.0036, white);
            if !young {
                for side in [1.0, -1.0] {
                    b.lump(v(-0.0087, 0.0117, 0.0021 * side), v(-0.0072, 0.0118, 0.0021 * side), 0.0012, 0.0034, dark);
                }
                b.taper(v(-0.0083, 0.0137, 0.0), v(-0.0099, 0.0104, 0.0), [0.0017, 0.0015], [0.0014, 0.0013], dark);
            }
            // the head high on its neck, or down to graze
            let head = Head::between([v(0.0097, 0.0196, 0.0), v(0.0113, 0.0066, 0.0)], [-0.62, -1.4], 0.0056, h);
            b.limb(v(0.0049, 0.0127, 0.0), head.at(0.4, 0.0, 0.0), 0.0025, 0.003, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.003, 0.0034], [0.0021, 0.0022], shade(coat, 1.04));
            // its large ears, out to the sides and up, pale inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0008, 0.0011 * side);
                let toward = (Vec3::Y * 0.55 + head.up * 0.25 + out * 0.75 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0022, 0.0013, 0.0036], white, shade(coat, 0.9));
            }
            if a.male && !young {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // each beam up, out and back from the top of the head, a brow tine and a trez
                    // tine forward from it, and on it the palm: broad and flat, rising and
                    // reaching back, points along its back edge
                    let out = Vec3::Z * side;
                    let root = head.at(0.2, 0.001, 0.0007 * side);
                    let foot = root + head.up * 0.0036 + out * 0.0018 - head.dir * 0.0014;
                    b.limb(root - head.up * 0.0006, foot, 0.0012, 0.0012, horn);
                    let brow = root + (foot - root) * 0.2;
                    b.spike(brow, brow + head.dir * 0.0026 + head.up * 0.0009 + out * 0.0003, [0.001, 0.001], horn);
                    b.spike(foot, foot + head.dir * 0.0022 + head.up * 0.0008 + out * 0.0003, [0.001, 0.001], horn);
                    let (front, crown, back) = (foot + head.up * 0.0048 + out * 0.0008 + head.dir * 0.0004, foot + head.up * 0.0058 + out * 0.0018 - head.dir * 0.0028, foot + head.up * 0.0018 + out * 0.0014 - head.dir * 0.0024);
                    b.tri(foot, front, crown, horn);
                    b.tri(foot, crown, back, shade(horn, 0.95));
                    b.limb(foot - head.up * 0.0004, crown, 0.0011, 0.001, horn);
                    for k in [0.25, 0.6] {
                        let at = crown + (back - crown) * k;
                        b.spike(at - head.dir * 0.0002, at - head.dir * 0.0018 + head.up * 0.0006 + out * 0.0004, [0.001, 0.001], horn);
                    }
                    b.spike(crown, crown + head.up * 0.0014 - head.dir * 0.0006 + out * 0.0004, [0.001, 0.001], horn);
                }
            }
        }
        Form::Lynx => {
            let young = a.size < YOUNG;
            let coat = var(*f.lynx);
            let (spots, pale) = (*f.lynx_spots, *f.lynx_pale);
            // long in the leg and short in the body, its big paws
            b.legs([0.0043, -0.0047], 0.0016, 0.0075, -0.001, 0.0019, 0.0022 * step, shade(coat, 0.95));
            let trunk = Trunk { from: v(-0.0058, 0.0086, 0.0), to: v(0.0042, 0.0083, 0.0), a: [0.0044, 0.0046], b: [0.0046, 0.0052] };
            b.trunk(&trunk, coat);
            b.lump(v(-0.0044, 0.0064, 0.0), v(0.0032, 0.0063, 0.0), 0.0038, 0.0016, pale);
            // its bold black spots, in rows down its sides and over its back (a kitten's finer
            // than the far view draws)
            if !young {
                for side in [1.0, -1.0] {
                    for (row, u) in [0.6, 0.0, -0.6].into_iter().enumerate() {
                        for k in 0..4 {
                            let t = 0.1 + 0.8 * (k as f32 + 0.3 + 0.4 * (row % 2) as f32) / 4.0;
                            b.mark(trunk.side(side, patch([t - 0.075, t + 0.075], [u - 0.26, u + 0.26])), spots);
                        }
                    }
                }
                for s in [-0.45, 0.45] {
                    for k in 0..3 {
                        let t = 0.15 + 0.3 * k as f32;
                        b.mark(trunk.back(patch([t - 0.075, t + 0.075], [s - 0.3, s + 0.3])), spots);
                    }
                }
            }
            // the round head, watching or down to sniff the ground, its muzzle pale, and the ruff
            // hanging from its cheeks in two points either side of its throat
            let head = Head::between([v(0.0062, 0.0122, 0.0), v(0.0072, 0.0072, 0.0)], [-0.3, -1.1], 0.0048, h);
            b.limb(v(0.0036, 0.0088, 0.0), head.at(0.25, -0.0004, 0.0), 0.0032, 0.0036, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.62, 0.0, 0.0), [0.0044, 0.0042], [0.0038, 0.0036], coat);
            b.taper(head.at(0.55, -0.0008, 0.0), head.at(1.0, -0.001, 0.0), [0.003, 0.0026], [0.0024, 0.0021], pale);
            for side in [1.0, -1.0] {
                b.spike(head.at(0.3, -0.0012, 0.0019 * side), head.at(0.42, -0.0044, 0.0024 * side), [0.0018, 0.0014], pale);
            }
            // the tall pointed ears, black behind, their tips drawn out black into the tufts
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.14, 0.0016, 0.0014 * side);
                let toward = (Vec3::Y * 0.85 + head.up * 0.2 + out * 0.3 - head.dir * 0.1).normalize();
                let long = if young { 0.0026 } else { 0.0036 };
                b.ear_tipped(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, [0.0019, 0.0012, long], pale, spots, spots);
            }
            // the short tail, its tip black (a kitten's finer than the far view draws)
            if !young {
                let (root, end, tip) = (v(-0.0056, 0.0098, 0.0), v(-0.0071, 0.0088, 0.0), v(-0.0082, 0.0081, 0.0));
                b.block(root, end, [0.0016, 0.0016], [0.0015, 0.0015], coat, false);
                b.taper(end, tip, [0.0015, 0.0015], [0.0014, 0.0014], spots);
            }
        }
        Form::Badger => {
            let coat = var(*f.badger);
            let (black, white) = (*f.badger_black, *f.badger_white);
            // short black legs under a low, broad wedge of a body, grey and darker beneath
            b.legs([0.0034, -0.0036], 0.0016, 0.0028, -0.0008, 0.0017, 0.0012 * step, black);
            b.taper(v(-0.0054, 0.0037, 0.0), v(0.0024, 0.0035, 0.0), [0.0058, 0.0044], [0.0048, 0.0036], coat);
            b.lump(v(-0.0042, 0.0019, 0.0), v(0.0018, 0.0019, 0.0), 0.0044, 0.0012, black);
            // the pointed head, white, a black stripe from its nose back through each eye and
            // over each ear; held up to watch or down to nose the ground
            let head = Head::between([v(0.0036, 0.0048, 0.0), v(0.004, 0.0028, 0.0)], [-0.15, -0.95], 0.0044, h);
            b.limb(v(0.0016, 0.0037, 0.0), head.at(0.25, -0.0003, 0.0), 0.0036, 0.0032, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.85, -0.0003, 0.0), [0.0036, 0.0032], [0.0014, 0.0013], white);
            b.spike(head.at(0.8, -0.0003, 0.0), head.at(1.08, -0.0004, 0.0), [0.0013, 0.0012], black);
            for side in [1.0, -1.0] {
                b.lump(head.at(-0.04, 0.0007, 0.0013 * side), head.at(0.74, 0.0001, 0.0007 * side), 0.0012, 0.0016, black);
            }
            // the small round ears, white-edged
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0012, 0.0013 * side);
                let toward = (Vec3::Y * 0.5 + head.up * 0.2 + out * 0.7 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, [0.0017, 0.0011, 0.0015], white, black);
            }
            // the short tail, grey-white
            b.taper(v(-0.0052, 0.0047, 0.0), v(-0.0068, 0.004, 0.0), [0.0018, 0.0015], [0.0015, 0.0013], shade(coat, 1.12));
        }
        Form::Takhi => {
            let young = a.size < YOUNG;
            let coat = var(mix(*f.takhi, *f.takhi_winter, a.coat));
            let (dark, pale) = (*f.takhi_dark, *f.takhi_pale);
            // short, stout legs, dun above and dark below the knees
            b.legs_banded([0.0074, -0.008], 0.0024, 0.012, -0.0012, 0.002, 0.0026 * step, &[coat, coat, shade(coat, 0.9), dark, dark]);
            // the deep barrel of its body, the mealy pale of its belly, and the dark line along
            // its back
            let trunk = Trunk { from: v(-0.0112, 0.0142, 0.0), to: v(0.0102, 0.0145, 0.0), a: [0.0078, 0.0094], b: [0.0076, 0.0098] };
            b.trunk(&trunk, coat);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.12, 0.88], [-1.0, -0.62])), pale);
            }
            b.mark(trunk.back(patch([0.02, 0.98], [-0.2, 0.2])), dark);
            // the large head on its thick neck, watching or down to graze; the short, upright
            // dark mane along the top of the neck, with no forelock, and the mealy muzzle
            let head = Head::between([v(0.0142, 0.0248, 0.0), v(0.0154, 0.0082, 0.0)], [-0.85, -1.45], 0.0088, h);
            let neck = Trunk { from: v(0.0078, 0.0154, 0.0), to: head.at(0.15, -0.0004, 0.0), a: [0.006, 0.0096], b: [0.004, 0.0058] };
            b.trunk(&neck, coat);
            let (_, up) = frame(neck.to - neck.from);
            b.limb(neck.from + up * 0.0036 - (neck.to - neck.from).normalize() * 0.002, head.at(-0.02, 0.0019, 0.0), 0.0015, 0.0026, dark);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.7, -0.0004, 0.0), [0.0043, 0.0056], [0.0034, 0.0042], shade(coat, 1.03));
            b.taper(head.at(0.66, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0034, 0.0042], [0.003, 0.0036], pale);
            // its small ears, upright, dark at their tips
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0012, 0.0013 * side);
                let toward = (Vec3::Y * 0.8 + head.up * 0.2 + out * 0.35 - head.dir * 0.1).normalize();
                b.ear_tipped(root, (head.dir + out * 0.35).normalize(), toward, [0.002, 0.0014, 0.003], pale, coat, dark);
            }
            // the tail, dun at its root and its long dark hair below (a foal's finer than the far
            // view draws)
            if !young {
                b.limb(v(-0.011, 0.0176, 0.0), v(-0.0124, 0.0134, 0.0), 0.0016, 0.0016, coat);
                b.taper(v(-0.0124, 0.0138, 0.0), v(-0.013, 0.0064, 0.0), [0.0022, 0.0022], [0.0016, 0.0016], dark);
            }
        }
        Form::Sheep => {
            let young = a.size < YOUNG;
            b.s *= FARM;
            // its coat's kind by its own number: two in three white-faced, the third dark in the
            // face and the legs
            let face = if a.tint > 2.0 / 3.0 { *f.sheep_dark } else { *f.sheep_face };
            // a lamb's short white coat; a ewe's fleece, short once she is shorn and long by winter
            let full = if young { 0.0 } else { a.coat };
            let fleece = shade(if young { *f.sheep_shorn } else { mix(*f.sheep_shorn, *f.sheep_fleece, a.coat) }, 0.96 + 0.08 * (a.tint * 7.0).fract());
            let (hip, leg) = if young { (0.0068, 0.0018) } else { (0.0062, 0.0014) };
            b.legs([0.0044, -0.0048], 0.0016, hip, -0.0012, leg, 0.0016 * step, face);
            // the body in its fleece, square and deep, and a ewe's rounded over the back
            let slim = if young { 0.8 } else { 1.0 };
            let wide = |x: f32| slim * (x + 0.0016 * full);
            b.taper(v(-0.0068 - 0.0004 * full, 0.0078, 0.0), v(0.0054, 0.008, 0.0), [wide(0.0058), wide(0.0058)], [wide(0.0052), wide(0.0056)], fleece);
            // the stub of a tail; a lamb's long still, hanging
            if young {
                b.lump(v(-0.0074, 0.0092, 0.0), v(-0.0088, 0.0056, 0.0), 0.0026, 0.0026, fleece);
            } else {
                b.taper(v(-0.0056, 0.0082 + 0.5 * wide(0.0058), 0.0), v(0.0042, 0.0084 + 0.5 * wide(0.0056), 0.0), [0.62 * wide(0.0058), 0.0018], [0.62 * wide(0.0052), 0.0018], shade(fleece, 1.03));
                b.lump(v(-0.0084 - 0.0004 * full, 0.0078, 0.0), v(-0.0064, 0.0088, 0.0), 0.0021, 0.0026, fleece);
            }
            // the head on its short neck, up to look or down to graze, a ewe's wool to behind her ears
            let head = Head::between([v(0.0078, 0.0124, 0.0), v(0.0086, 0.0046, 0.0)], [-0.5, -1.25], 0.0046, h);
            b.limb(v(0.0036, 0.0088, 0.0), head.at(0.2, -0.0002, 0.0), 0.003 + 0.0008 * full, 0.0034 + 0.0008 * full, fleece);
            if !young {
                b.taper(head.at(-0.1, 0.0002, 0.0), head.at(0.3, 0.0002, 0.0), [0.003, 0.0032], [0.0028, 0.003], fleece);
            }
            b.taper(head.at(if young { 0.0 } else { 0.24 }, 0.0, 0.0), head.at(1.0, -0.0004, 0.0), [0.0026, 0.0028], if young { [0.0026, 0.0026] } else { [0.002, 0.0021] }, face);
            // its ears out to the sides, a little down
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.22, 0.0004, 0.0009 * side);
                let toward = (out * 0.95 - head.up * 0.15 - head.dir * 0.1).normalize();
                b.ear(root, (head.dir * 0.7 + head.up * 0.5).normalize(), toward, [0.0021, 0.0017, 0.0027], shade(face, 1.1), face);
            }
        }
        Form::Cattle => {
            let young = a.size < YOUNG;
            b.s *= FARM;
            // its coat by its own number: red, red and white, or black and white
            let (red, black, white) = (shade(*f.cattle_red, 0.92 + 0.16 * (a.tint * 7.0).fract()), *f.cattle_black, *f.cattle_white);
            let kind = ((a.tint * 3.0) as usize).min(2);
            let coat = [red, red, black][kind];
            let (face, legs) = ([red, white, black][kind], [shade(red, 0.9), white, white][kind]);
            b.legs_banded([0.0082, -0.0098], 0.0027, 0.0116, -0.0012, 0.0022, 0.0026 * step, &[coat, legs, legs]);
            // the long body, level along the back, deep in the belly
            let trunk = Trunk { from: v(-0.0128, 0.0143, 0.0), to: v(0.0106, 0.0143, 0.0), a: [0.0086, 0.0092], b: [0.008, 0.009] };
            b.trunk(&trunk, coat);
            match kind {
                // white along the back and along the belly
                1 => {
                    b.mark(trunk.back(patch([0.0, 1.0], [-0.34, 0.34])), white);
                    for side in [1.0, -1.0] {
                        b.mark(trunk.side(side, patch([0.06, 0.94], [-1.0, -0.52])), white);
                    }
                }
                // white patches, no two alike: one over the shoulders and down both sides, further
                // back on the one than on the other; one on the hips, down the near side alone; and
                // one low on the far flank
                2 => {
                    b.mark(trunk.back(patch([0.56, 0.8], [-1.0, 1.0])), white);
                    b.mark(trunk.side(1.0, patch([0.62, 0.88], [-0.1, 1.0])), white);
                    b.mark(trunk.side(-1.0, patch([0.5, 0.78], [-1.0, 1.0])), white);
                    b.mark(trunk.back(patch([0.06, 0.3], [-0.2, 1.0])), white);
                    b.mark(trunk.side(1.0, patch([0.1, 0.42], [-0.6, 1.0])), white);
                    b.mark(trunk.side(-1.0, patch([0.12, 0.36], [-1.0, 0.1])), white);
                }
                _ => {}
            }
            // the cow's udder, before her hind legs
            if !young {
                b.taper(v(-0.0092, 0.0095, 0.0), v(-0.0054, 0.0097, 0.0), [0.0036, 0.0028], [0.003, 0.0016], *f.cattle_muzzle);
            }
            // the head on its thick neck, level with her back or down to graze; her broad muzzle pink
            let head = Head::between([v(0.0152, 0.0186, 0.0), v(0.0162, 0.0084, 0.0)], [-0.65, -1.35], 0.0076, h);
            b.limb(v(0.0092, 0.0156, 0.0), head.at(0.3, -0.0004, 0.0), 0.0044, 0.0062, coat);
            b.taper(head.at(-0.06, 0.0, 0.0), head.at(0.7, -0.0004, 0.0), [0.0046, 0.0048], [0.0034, 0.0036], face);
            b.taper(head.at(0.66, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0036, 0.0036], [0.0032, 0.003], *f.cattle_muzzle);
            if kind == 2 {
                // a white blaze down her face
                b.lump(head.at(0.1, 0.0022, 0.0), head.at(0.66, 0.0018, 0.0), 0.0026, 0.0022, white);
            }
            // her ears, out to the sides under her horns
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.14, 0.0004, 0.002 * side);
                let toward = (out * 0.95 - head.up * 0.1 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.6 + head.up * 0.4).normalize(), toward, [0.0027, 0.0019, 0.0034], shade(coat, 1.25), coat);
                if !young {
                    // the short horns, out from the poll and up, dark at their points
                    let foot = head.at(0.0, 0.0016, 0.0014 * side);
                    let bend = foot + out * 0.0024 + head.up * 0.0006;
                    b.taper(foot, bend, [0.0018, 0.0018], [0.0018, 0.0018], *f.cattle_horn);
                    b.spike(bend, bend + Vec3::Y * 0.0026 + out * 0.0004, [0.0018, 0.0018], *f.horn);
                }
            }
            // the tail hanging to her hocks, and its tuft
            if !young {
                b.limb(v(-0.0126, 0.0178, 0.0), v(-0.0138, 0.0092, 0.0), 0.0012, 0.0012, coat);
                b.taper(v(-0.0138, 0.0096, 0.0), v(-0.0139, 0.0062, 0.0), [0.002, 0.002], [0.0018, 0.0018], if kind == 0 { shade(red, 0.7) } else { white });
            }
        }
        Form::Khulan | Form::Kiang => {
            // the wild asses, on the takhi's shape at their own sizes, slighter, their legs
            // longer and their ears long, white below where the takhi is mealy
            let young = a.size < YOUNG;
            let kiang = a.form == Form::Kiang;
            b.s *= if kiang { KIANG } else { KHULAN };
            let (summer, winter, dark, pale) = if kiang { (*f.kiang, *f.kiang_winter, *f.kiang_dark, *f.wild_ass_white) } else { (*f.khulan, *f.khulan_winter, *f.khulan_dark, *f.wild_ass_white) };
            let coat = var(mix(summer, winter, a.coat));
            // slim legs, white below the flank
            b.legs_banded([0.0072, -0.0078], 0.0023, 0.0124, -0.0012, 0.0018, 0.0026 * step, &[coat, mix(coat, pale, 0.5), pale, pale, pale]);
            // the barrel of its body, slighter than the takhi's, white high up its flanks (the
            // kiang's the higher), and the dark stripe along its back
            let trunk = Trunk { from: v(-0.0108, 0.0148, 0.0), to: v(0.0098, 0.015, 0.0), a: [0.007, 0.0086], b: [0.0068, 0.009] };
            b.trunk(&trunk, coat);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.06, 0.94], [-1.0, if kiang { -0.3 } else { -0.45 }])), pale);
            }
            b.mark(trunk.back(patch([0.02, 0.98], [-0.18, 0.18])), dark);
            // the long head on its slimmer neck, watching or down to graze, the neck white
            // beneath; the short, upright dark mane, and the white muzzle
            let head = Head::between([v(0.0138, 0.0252, 0.0), v(0.015, 0.0082, 0.0)], [-0.85, -1.45], 0.0088, h);
            let neck = Trunk { from: v(0.0076, 0.0158, 0.0), to: head.at(0.15, -0.0004, 0.0), a: [0.0054, 0.0088], b: [0.0036, 0.0054] };
            b.trunk(&neck, coat);
            for side in [1.0, -1.0] {
                b.mark(neck.side(side, patch([0.1, 0.9], [-1.0, if kiang { -0.25 } else { -0.5 }])), pale);
            }
            let (_, up) = frame(neck.to - neck.from);
            b.limb(neck.from + up * 0.0034 - (neck.to - neck.from).normalize() * 0.002, head.at(-0.02, 0.0018, 0.0), 0.0013, 0.0022, dark);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.68, -0.0004, 0.0), [0.004, 0.0052], [0.0031, 0.0039], coat);
            b.taper(head.at(0.64, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0031, 0.0039], [0.0027, 0.0034], pale);
            // its long ears, upright, white inside and dark at their tips
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0012, 0.0013 * side);
                let toward = (Vec3::Y * 0.85 + head.up * 0.2 + out * 0.35 - head.dir * 0.15).normalize();
                b.ear_tipped(root, (head.dir + out * 0.35).normalize(), toward, [0.0021, 0.0014, 0.0046], pale, coat, dark);
            }
            // the thin tail with its dark tuft at the end (a foal's finer than the far view draws)
            if !young {
                b.limb(v(-0.0106, 0.018, 0.0), v(-0.0118, 0.0124, 0.0), 0.0014, 0.0014, coat);
                b.taper(v(-0.0117, 0.0128, 0.0), v(-0.0121, 0.0082, 0.0), [0.002, 0.002], [0.0016, 0.0016], dark);
            }
        }
        Form::Marmot => {
            let coat = var(*f.marmot);
            let (dark, pale) = (*f.marmot_dark, *f.marmot_pale);
            // short dark legs under a low, heavy body, higher and rounder at the rump
            b.legs([0.0015, -0.0017], 0.0011, 0.0012, -0.0008, 0.0013, 0.0009 * step, dark);
            b.taper(v(-0.0025, 0.0019, 0.0), v(0.0019, 0.0018, 0.0), [0.0032, 0.0028], [0.0028, 0.0024], coat);
            b.lump(v(-0.0033, 0.0018, 0.0), v(-0.002, 0.0019, 0.0), 0.0028, 0.0024, coat);
            // the broad, blunt head, held high to watch, as a marmot does by its burrow, or down
            // to the grass; the top of it dark and its muzzle pale
            let head = Head::between([v(0.0025, 0.0038, 0.0), v(0.0028, 0.0016, 0.0)], [-0.3, -1.1], 0.0024, h);
            b.limb(v(0.0014, 0.002, 0.0), head.at(0.3, -0.0002, 0.0), 0.0022, 0.002, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.7, -0.0002, 0.0), [0.0024, 0.0021], [0.002, 0.0017], mix(coat, dark, 0.55));
            b.taper(head.at(0.5, -0.0003, 0.0), head.at(1.05, -0.0004, 0.0), [0.0016, 0.0014], [0.0015, 0.0013], pale);
            // (its small round ears close against its head, finer than the far view draws)
            // the short tail, out behind, dark at its end
            b.limb(v(-0.0032, 0.0023, 0.0), v(-0.0044, 0.0025, 0.0), 0.0014, 0.0014, coat);
            b.taper(v(-0.0044, 0.0025, 0.0), v(-0.0056, 0.0027, 0.0), [0.0014, 0.0014], [0.0014, 0.0014], dark);
        }
        Form::MongolianGazelle => {
            let young = a.size < YOUNG;
            let coat = var(mix(*f.mongolian_gazelle, *f.mongolian_gazelle_winter, a.coat));
            let white = *f.mongolian_gazelle_white;
            b.legs([0.0054, -0.0058], 0.0014, 0.0096, -0.0012, 0.0015, 0.0022 * step, shade(coat, 0.9));
            // its body, deeper than a Thomson's gazelle's, white beneath
            let trunk = Trunk { from: v(-0.0071, 0.0099, 0.0), to: v(0.0065, 0.0102, 0.0), a: [0.0042, 0.0052], b: [0.0042, 0.0058] };
            b.trunk(&trunk, coat);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.08, 0.92], [-1.0, -0.5])), white);
            }
            // the white heart over its rump, and its short tail in it
            b.lump(v(-0.0077, 0.0099, 0.0), v(-0.0066, 0.0101, 0.0), 0.0036, 0.0042, white);
            if !young {
                b.limb(v(-0.0074, 0.0119, 0.0), v(-0.0083, 0.0101, 0.0), 0.0013, 0.0013, shade(coat, 0.9));
            }
            // the head, high on its neck or down to graze, and the white of its throat
            let head = Head::between([v(0.0079, 0.0156, 0.0), v(0.0091, 0.0052, 0.0)], [-0.55, -1.4], 0.0046, h);
            b.limb(v(0.0048, 0.0108, 0.0), head.at(0.35, 0.0, 0.0), 0.0022, 0.0027, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.0028, 0.0032], [0.0019, 0.002], shade(coat, 1.04));
            b.lump(head.at(0.04, -0.0013, 0.0), head.at(0.38, -0.0014, 0.0), 0.002, 0.0015, white);
            // its ears, up and out, smaller than the Serengeti gazelles', white inside
            b.gazelle_ears(&head, [0.0015, 0.001, 0.0022], white, shade(coat, 0.9));
            if a.male {
                // ringed, rising up and back from the brow and out, their tips turned up and in:
                // a lyre
                b.gazelle_horns(&head, 0.0007, [0.003, 0.0016, 0.0011], [0.0022, -0.0002, -0.0006], 0.0012, *f.horn);
            }
        }
        Form::Corsac => {
            let coat = var(mix(*f.corsac, *f.corsac_winter, a.coat));
            let (pale, dark) = (*f.corsac_pale, *f.corsac_dark);
            // a small fox, long in the leg for its size, and its pale chest
            b.legs([0.0028, -0.0028], 0.0011, 0.004, -0.001, 0.0011, 0.0014 * step, shade(coat, 0.88));
            b.taper(v(-0.0039, 0.0048, 0.0), v(0.0034, 0.005, 0.0), [0.0028, 0.0027], [0.003, 0.003], coat);
            b.lump(v(0.0026, 0.0041, 0.0), v(0.004, 0.0052, 0.0), 0.0023, 0.0019, pale);
            // the head, watching or nosing the ground, and its short, pointed muzzle, pale
            let head = Head::between([v(0.0049, 0.0072, 0.0), v(0.0059, 0.0037, 0.0)], [-0.26, -1.15], 0.0045, h);
            b.limb(v(0.0028, 0.0054, 0.0), head.at(0.3, 0.0, 0.0), 0.002, 0.002, coat);
            b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.55, -0.0003, 0.0), [0.0027, 0.0024], [0.0022, 0.0018], coat);
            b.spike(head.at(0.45, -0.0004, 0.0), head.at(1.0, -0.0005, 0.0), [0.0014, 0.0012], mix(coat, pale, 0.5));
            // its large ears, upright, pale inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.15, 0.0006, 0.0008 * side);
                let toward = (Vec3::Y * 0.8 + head.up * 0.2 + out * 0.35).normalize();
                b.ear(root, (head.dir + out * 0.25).normalize(), toward, [0.0017, 0.001, 0.0027], pale, shade(coat, 0.85));
            }
            // the long brush, low, its end dark
            let (root, tip) = (v(-0.0032, 0.0049, 0.0), v(-0.0078, 0.0022, 0.0));
            let along = (tip - root).normalize();
            b.taper(root, tip, [0.0022, 0.0022], [0.0026, 0.0026], coat);
            b.taper(tip, tip + along * 0.0018, [0.0026, 0.0026], [0.0013, 0.0013], dark);
        }
        Form::GoiteredGazelle => {
            let young = a.size < YOUNG;
            let coat = var(mix(*f.goitered_gazelle, *f.goitered_gazelle_winter, a.coat));
            let (white, black) = (*f.goitered_gazelle_white, *f.goitered_gazelle_tail);
            // slender, on legs longer than a Thomson's gazelle's
            b.legs([0.0053, -0.0057], 0.0013, 0.0106, -0.0012, 0.0011, 0.0023 * step, shade(coat, 0.92));
            let trunk = Trunk { from: v(-0.0067, 0.0105, 0.0), to: v(0.0063, 0.0108, 0.0), a: [0.0035, 0.0046], b: [0.0037, 0.0052] };
            b.trunk(&trunk, coat);
            // the white of its belly up the lower half of its flanks
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.08, 0.92], [-1.0, -0.5])), white);
            }
            // its white rump, and the short black tail on it, down, or up when it walks or runs
            b.lump(v(-0.0073, 0.0106, 0.0), v(-0.0062, 0.0107, 0.0), 0.0031, 0.0037, white);
            if !young {
                let (root, end) = if step != 0.0 { (v(-0.0068, 0.0127, 0.0), v(-0.0074, 0.0146, 0.0)) } else { (v(-0.0064, 0.0124, 0.0), v(-0.0073, 0.0104, 0.0)) };
                b.limb(root, end, 0.0011, 0.0011, black);
                b.spike(end, end + (end - root).normalize() * 0.0012, [0.0013, 0.0013], black);
            }
            // the head, high on its long, slender neck or down to graze, and the white of its
            // throat; a buck's throat swollen under it
            let head = Head::between([v(0.0077, 0.0168, 0.0), v(0.0089, 0.0056, 0.0)], [-0.55, -1.4], 0.0044, h);
            b.limb(v(0.0046, 0.0116, 0.0), head.at(0.35, 0.0, 0.0), 0.0019, 0.0024, coat);
            if a.male && !young {
                b.lump(v(0.0058, 0.0122, 0.0), head.at(0.05, -0.0018, 0.0), 0.0021, 0.0023, shade(coat, 1.03));
            }
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.0026, 0.003], [0.0017, 0.0018], shade(coat, 1.04));
            b.lump(head.at(0.04, -0.0013, 0.0), head.at(0.38, -0.0014, 0.0), 0.0018, 0.0014, white);
            // its ears, up and out, white inside
            b.gazelle_ears(&head, [0.0016, 0.0011, 0.0027], white, shade(coat, 0.9));
            if a.male {
                // long and ringed, a lyre: up and back from the brow and out, then up again, their
                // tips turned in and forward
                b.gazelle_horns(&head, 0.0006, [0.0036, 0.0019, 0.0013], [0.003, 0.0006, -0.0007], 0.0012, *f.horn);
            }
        }
        Form::Reindeer => {
            let young = a.size < YOUNG;
            let coat = var(mix(*f.reindeer, *f.reindeer_winter, a.coat));
            let pale = mix(*f.reindeer_pale, shade(*f.reindeer_winter, 1.06), a.coat);
            let legs = mix(shade(*f.reindeer, 0.8), shade(*f.reindeer_winter, 0.85), a.coat);
            // short, thick legs under a deep, stocky body
            b.legs([0.0058, -0.006], 0.0021, 0.009, -0.0012, 0.0021, 0.0024 * step, legs);
            b.taper(v(-0.0082, 0.0108, 0.0), v(0.0066, 0.0112, 0.0), [0.0058, 0.0064], [0.006, 0.0068], coat);
            // the pale of its belly and its rump, and the short tail
            b.lump(v(-0.0052, 0.0081, 0.0), v(0.0042, 0.0083, 0.0), 0.005, 0.0016, pale);
            b.lump(v(-0.0092, 0.0108, 0.0), v(-0.0076, 0.011, 0.0), 0.0044, 0.0046, pale);
            if !young {
                b.taper(v(-0.0092, 0.0128, 0.0), v(-0.01, 0.0114, 0.0), [0.0019, 0.0015], [0.0016, 0.0013], pale);
            }
            // the thick neck, paler than the body, and the long hair under the throat; the short
            // head, held up to watch or down to the grasses and the lichens, darker
            let head = Head::between([v(0.0102, 0.0184, 0.0), v(0.0116, 0.0062, 0.0)], [-0.7, -1.45], 0.0056, h);
            b.limb(v(0.0056, 0.0118, 0.0), head.at(0.35, 0.0, 0.0), 0.0034, 0.0044, mix(pale, coat, 0.45));
            b.lump(v(0.0072, 0.0098, 0.0), head.at(0.1, -0.0022, 0.0), 0.0034, 0.0034, pale);
            let face = mix(*f.reindeer_face, shade(coat, 0.9), 0.25 + 0.5 * a.coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0005, 0.0), [0.0034, 0.0038], [0.0026, 0.0028], face);
            // its ears, short and round, out to the sides
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0009, 0.0013 * side);
                let toward = (Vec3::Y * 0.45 + head.up * 0.2 + out * 0.8 - head.dir * 0.25).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.002, 0.0014, 0.0026], pale, shade(coat, 0.9));
            }
            if !young {
                // in velvet through the summer, hard and pale in the winter
                let horn = mix(*f.reindeer_velvet, *f.antler, a.coat);
                for side in [1.0, -1.0] {
                    let out = Vec3::Z * side;
                    let root = head.at(0.2, 0.0012, 0.0009 * side);
                    if a.male {
                        // each beam up and well back from the top of the head and out, then on up
                        // and forward at its top into a palm of points; a tine back from its bend,
                        // the bez forward low over the brow, and the brow tine a shovel down over
                        // the face on the near side, a single point on the other
                        let bend = root + head.up * 0.0042 - head.dir * 0.0048 + out * 0.0024;
                        let high = bend + head.up * 0.0052 - head.dir * 0.0016 + out * 0.0016;
                        let top = high + head.up * 0.002 + head.dir * 0.0032 + out * 0.0002;
                        b.limb(root - head.up * 0.0006, bend, 0.0013, 0.0013, horn);
                        b.limb(bend, high, 0.0012, 0.0012, horn);
                        b.limb(high, top, 0.0011, 0.0011, horn);
                        b.tri(high, top, top + head.up * 0.0018 - head.dir * 0.0008, horn);
                        for (up, ahead) in [(0.0016, 0.0012), (0.0006, 0.0018)] {
                            b.spike(top, top + head.up * up + head.dir * ahead, [0.001, 0.001], horn);
                        }
                        b.spike(bend, bend - head.dir * 0.0022 + head.up * 0.0012, [0.0011, 0.0011], horn);
                        let bez = root + (bend - root) * 0.45;
                        b.spike(bez, bez + head.dir * 0.0036 + head.up * 0.0016, [0.0011, 0.0011], horn);
                        let brow = root + (bend - root) * 0.12;
                        if side > 0.0 {
                            b.tri(brow, brow + head.dir * 0.0046 + head.up * 0.0004 - out * 0.0008, brow + head.dir * 0.0036 + head.up * 0.0026 - out * 0.0004, horn);
                        } else {
                            b.spike(brow, brow + head.dir * 0.0036 + head.up * 0.0008, [0.001, 0.001], horn);
                        }
                    } else {
                        // a cow's beam slender, up and back and a little forward at its top, a
                        // tine back from its bend and a short brow tine
                        let bend = root + head.up * 0.0036 - head.dir * 0.0024 + out * 0.0016;
                        let top = bend + head.up * 0.0028 + head.dir * 0.0012 + out * 0.0006;
                        b.limb(root - head.up * 0.0005, bend, 0.001, 0.001, horn);
                        b.spike(bend, top, [0.0011, 0.0011], horn);
                        b.spike(bend, bend - head.dir * 0.0014 + head.up * 0.0016, [0.001, 0.001], horn);
                        let brow = root + (bend - root) * 0.2;
                        b.spike(brow, brow + head.dir * 0.0024 + head.up * 0.0008, [0.001, 0.001], horn);
                    }
                }
            }
        }
        Form::ArcticFox => {
            let coat = var(mix(*f.arctic_fox, *f.arctic_fox_winter, a.coat));
            let pale = mix(*f.arctic_fox_pale, *f.arctic_fox_winter, a.coat);
            let legs = mix(shade(*f.arctic_fox, 0.85), *f.arctic_fox_winter, a.coat);
            // low on its short legs, its body thick in its fur, and the paler underside
            b.legs([0.0029, -0.003], 0.0011, 0.0034, -0.001, 0.0012, 0.0014 * step, legs);
            b.taper(v(-0.0041, 0.0046, 0.0), v(0.0036, 0.0047, 0.0), [0.0032, 0.0032], [0.0033, 0.0034], coat);
            b.lump(v(-0.0026, 0.0034, 0.0), v(0.0042, 0.0042, 0.0), 0.0027, 0.0016, pale);
            // the round head, watching or nosing the ground, and its short muzzle
            let head = Head::between([v(0.0051, 0.0068, 0.0), v(0.006, 0.0034, 0.0)], [-0.3, -1.15], 0.0042, h);
            b.limb(v(0.0031, 0.0051, 0.0), head.at(0.3, 0.0, 0.0), 0.0022, 0.0022, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(0.6, -0.0003, 0.0), [0.003, 0.0027], [0.0024, 0.002], coat);
            b.spike(head.at(0.5, -0.0004, 0.0), head.at(1.0, -0.0005, 0.0), [0.0015, 0.0013], mix(coat, pale, 0.4));
            // the small round ears, close to the head
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.15, 0.0007, 0.0009 * side);
                let toward = (Vec3::Y * 0.7 + head.up * 0.2 + out * 0.5 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.3).normalize(), toward, [0.0016, 0.0011, 0.0017], pale, shade(coat, 0.9));
            }
            // the thick brush, low, near as long as the body
            let (root, tip) = (v(-0.0036, 0.0045, 0.0), v(-0.0082, 0.0022, 0.0));
            let along = (tip - root).normalize();
            b.taper(root, tip, [0.0026, 0.0026], [0.0034, 0.0034], coat);
            b.taper(tip, tip + along * 0.0016, [0.0034, 0.0034], [0.0018, 0.0018], coat);
        }
        Form::Ptarmigan => {
            // mottled grey-brown above in summer over its white wings and belly, and white all
            // over in winter but for its tail, black the year round; its short bill finer than
            // the far view draws
            let body = var(mix(*f.ptarmigan, *f.ptarmigan_winter, a.coat));
            let (white, black) = (*f.ptarmigan_white, *f.ptarmigan_tail);
            // two short legs, feathered white to the toes, the near one forward in a step
            for (z, sign) in [(0.0005, 1.0), (-0.0005, -1.0)] {
                b.limb(v(0.0002, 0.0015, z), v(0.0002 + 0.0008 * step * sign, -0.0005, z * 1.2), 0.001, 0.001, white);
            }
            // the plump body, its breast forward, the white of its belly and its folded wings,
            // and the tail fanned behind, black, its coverts over the most of it in the body's
            // colour, so that the black shows at its end and its sides (a winter's flock on the
            // ground white, but for a dark edge here and there)
            let trunk = Trunk { from: v(-0.0018, 0.002, 0.0), to: v(0.0015, 0.0019, 0.0), a: [0.0018, 0.0017], b: [0.002, 0.0019] };
            b.trunk(&trunk, body);
            b.lump(v(-0.001, 0.0013, 0.0), v(0.0011, 0.0013, 0.0), 0.0016, 0.0011, white);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.06, 0.6], [-0.9, 0.5])), white);
            }
            b.taper(v(-0.0018, 0.0022, 0.0), v(-0.0032, 0.0025, 0.0), [0.0015, 0.0013], [0.0018, 0.0012], black);
            b.taper(v(-0.0016, 0.0025, 0.0), v(-0.0028, 0.0029, 0.0), [0.0017, 0.0013], [0.0019, 0.0013], body);
            // the small round head on its short neck, up to watch or down to peck
            let head = Head::between([v(0.0016, 0.0036, 0.0), v(0.0024, 0.0012, 0.0)], [-0.2, -1.2], 0.0016, h);
            b.limb(v(0.001, 0.0023, 0.0), head.at(0.25, 0.0, 0.0), 0.0013, 0.0013, body);
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.75, -0.0001, 0.0), [0.0014, 0.0014], [0.0014, 0.0014], body);
        }
        Form::Capercaillie | Form::BlackGrouse | Form::HazelGrouse | Form::RuffedGrouse | Form::SpruceGrouse => {
            // the grouse of the northern forests, each on the ptarmigan's shape at its own size,
            // the cocks drawn apart where they differ: the capercaillie's, the black grouse's and
            // the spruce grouse's; their short bills finer than the far view draws, but the
            // capercaillie's cock's, pale and hooked
            let young = a.size < YOUNG;
            let cock = a.male && !young && a.form.males_apart();
            let big = match a.form {
                Form::Capercaillie => CAPERCAILLIE * if cock { 1.0 } else { CAPERCAILLIE_HEN },
                Form::BlackGrouse => BLACK_GROUSE * if cock { 1.0 } else { BLACK_GROUSE_HEN },
                Form::HazelGrouse => HAZEL_GROUSE,
                Form::RuffedGrouse => RUFFED_GROUSE,
                _ => SPRUCE_GROUSE * if cock { 1.0 } else { SPRUCE_GROUSE_HEN },
            };
            // its back's colour, its breast's and belly's beneath, its folded wing's, its tail's,
            // and the band across its tail's end, the ruffed grouse's (the hazel grouse's band
            // and the spruce grouse's rusty tip finer than the far view draws on tails as short as
            // theirs, the hazel grouse's tail drawn the darker grey for it)
            let (body, pale, wing, tail, band) = match (a.form, cock) {
                (Form::Capercaillie, true) => {
                    let slate = var(*f.capercaillie);
                    (slate, *f.capercaillie_breast, *f.capercaillie_wing, shade(slate, 0.85), None)
                }
                (Form::Capercaillie, false) => {
                    let brown = var(*f.capercaillie_hen);
                    (brown, *f.capercaillie_hen_breast, shade(brown, 0.9), shade(brown, 0.85), None)
                }
                (Form::BlackGrouse, true) => {
                    let black = var(*f.black_grouse);
                    (black, black, black, shade(black, 0.9), None)
                }
                (Form::BlackGrouse, false) => {
                    let brown = var(*f.black_grouse_hen);
                    (brown, shade(brown, 1.1), shade(brown, 0.92), shade(brown, 0.85), None)
                }
                (Form::HazelGrouse, _) => {
                    let grey = var(*f.hazel_grouse);
                    (grey, *f.hazel_grouse_pale, *f.hazel_grouse_wing, shade(grey, 0.72), None)
                }
                (Form::RuffedGrouse, _) => {
                    let brown = var(*f.ruffed_grouse);
                    (brown, *f.ruffed_grouse_pale, shade(brown, 0.9), brown, Some(*f.grouse_black))
                }
                (_, true) => {
                    let slate = var(*f.spruce_grouse);
                    (slate, *f.grouse_black, shade(slate, 0.9), *f.grouse_black, None)
                }
                _ => {
                    let brown = var(*f.spruce_grouse_hen);
                    (brown, shade(brown, 1.12), shade(brown, 0.92), shade(brown, 0.8), None)
                }
            };
            b.s *= big;
            // two short legs, feathered in the body's colour, the near one forward in a step
            for (z, sign) in [(0.0005, 1.0), (-0.0005, -1.0)] {
                b.limb(v(0.0002, 0.0015, z), v(0.0002 + 0.0008 * step * sign, -0.0005, z * 1.2), 0.001, 0.001, shade(pale, 0.92));
            }
            // the plump body, its breast and belly beneath, and its folded wing along its side
            let trunk = Trunk { from: v(-0.0018, 0.002, 0.0), to: v(0.0015, 0.0019, 0.0), a: [0.0018, 0.0017], b: [0.002, 0.0019] };
            b.trunk(&trunk, body);
            b.lump(v(-0.001, 0.0013, 0.0), v(0.0011, 0.0013, 0.0), 0.0016, 0.0011, pale);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.06, 0.6], [-0.8, 0.5])), wing);
                if a.form == Form::BlackGrouse && cock {
                    // the white bar across his folded wing
                    b.mark(trunk.side(side, patch([0.38, 0.6], [-0.5, 0.45])), *f.grouse_white);
                }
            }
            if a.form == Form::Capercaillie && cock {
                // the green gloss of his breast, forward and low
                b.lump(v(0.0008, 0.0017, 0.0), v(0.0016, 0.0019, 0.0), 0.0017, 0.0014, *f.capercaillie_breast);
            }
            if a.form == Form::BlackGrouse && cock {
                // the white under his tail, its coverts fluffed out as he stands
                b.lump(v(-0.0015, 0.0017, 0.0), v(-0.0027, 0.0021, 0.0), 0.0012, 0.001, *f.grouse_white);
            }
            // the tail: the capercaillie's cock's fanned up behind him in a half wheel as he
            // stands to display; the black grouse's cock's lyre, its outer feathers curled out to
            // each side; the ruffed grouse's long and spread, the black band across its end; the
            // rest folded, low behind
            let display = cock && step == 0.0 && h < 0.5;
            if a.form == Form::Capercaillie && display {
                let hub = v(-0.0018, 0.0026, 0.0);
                let (r1, r2) = (0.0022, 0.0031);
                let n = 7;
                for k in 0..n {
                    let ang = |k: f32| -1.35 + 2.7 * k / n as f32;
                    let ray = |a: f32, r: f32| hub + v(-0.0004 * r / r2, a.cos() * r, a.sin() * r);
                    let (a0, a1) = (ang(k as f32), ang(k as f32 + 1.0));
                    b.tri(hub, ray(a0, r1), ray(a1, r1), tail);
                    b.tri(ray(a0, r1), ray(a0, r2), ray(a1, r2), shade(tail, 0.85));
                    b.tri(ray(a0, r1), ray(a1, r2), ray(a1, r1), shade(tail, 0.85));
                }
            } else if a.form == Form::BlackGrouse && cock {
                b.taper(v(-0.0018, 0.0022, 0.0), v(-0.0028, 0.0025, 0.0), [0.0015, 0.0012], [0.0016, 0.0011], tail);
                for side in [1.0, -1.0] {
                    let root = v(-0.0026, 0.0025, 0.0004 * side);
                    let mid = v(-0.0034, 0.0028, 0.0014 * side);
                    b.taper(root, mid, [0.0012, 0.001], [0.0011, 0.001], tail);
                    b.taper(mid, v(-0.0036, 0.0034, 0.0026 * side), [0.0011, 0.001], [0.001, 0.001], tail);
                }
            } else {
                let (end, wide) = match a.form {
                    Form::Capercaillie => (v(-0.0042, 0.0022, 0.0), 0.0021),
                    Form::RuffedGrouse => (v(-0.0039, 0.0023, 0.0), 0.0026),
                    _ => (v(-0.0034, 0.0024, 0.0), 0.0018),
                };
                let root = v(-0.0018, 0.0022, 0.0);
                match band {
                    // (the band the tail's outer half, as long along it as the far view's grain
                    // lets it be drawn)
                    Some(c) => {
                        let at = root.lerp(end, 0.5);
                        b.taper(root, at, [0.0015, 0.0012], [wide * 0.92, 0.0012], tail);
                        b.taper(at, end, [wide * 0.92, 0.0012], [wide, 0.0012], c);
                    }
                    None => b.taper(root, end, [0.0015, 0.0012], [wide, 0.0011], tail),
                }
            }
            // the round head on its short neck, up to watch or down to peck: the capercaillie's
            // cock's held high on his longer neck; his shaggy beard, the ruffed grouse's black
            // ruffs at the neck's sides, the spruce grouse's cock's black throat, and the cocks'
            // red brows
            let (poll, neck) = if a.form == Form::Capercaillie && cock { (v(0.0019, 0.0043, 0.0), 0.0015) } else { (v(0.0016, 0.0036, 0.0), 0.0013) };
            let head = Head::between([poll, v(0.0024, 0.0012, 0.0)], [-0.2, -1.2], 0.0016, h);
            let face = if a.form == Form::SpruceGrouse && cock { shade(body, 0.85) } else { body };
            b.limb(v(0.001, 0.0023, 0.0), head.at(0.25, 0.0, 0.0), neck, neck, body);
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.75, -0.0001, 0.0), [0.0014, 0.0014], [0.0014, 0.0014], face);
            if a.form == Form::RuffedGrouse {
                for side in [1.0, -1.0] {
                    let at = head.at(-0.1, -0.0004, 0.0).lerp(v(0.001, 0.0023, 0.0), 0.45) + Vec3::Z * 0.0005 * side;
                    b.lump(at, at + v(-0.0005, -0.0007, 0.0005 * side), 0.0012, 0.0012, *f.grouse_black);
                }
            }
            if cock {
                let throat = head.at(0.35, -0.0006, 0.0);
                match a.form {
                    Form::Capercaillie => {
                        b.lump(throat, throat + v(0.0001, -0.0011, 0.0), 0.0011, 0.001, shade(body, 0.8));
                        b.spike(head.at(0.65, -0.0002, 0.0), head.at(1.05, -0.0005, 0.0), [0.001, 0.001], *f.grouse_bill);
                    }
                    Form::SpruceGrouse => b.lump(throat, throat + v(-0.0006, -0.0009, 0.0), 0.0011, 0.001, *f.grouse_black),
                    _ => {}
                }
                // (each brow as small as the far view's grain lets it be drawn, whatever the
                // bird's size: the spruce grouse's along the most of his head, the capercaillie's
                // a spot over his eye)
                let (w, half) = (0.00135 / big, 0.4 / big);
                for side in [1.0, -1.0] {
                    b.lump(head.at(0.35 - half, 0.0005, 0.0005 * side), head.at(0.35 + half, 0.0005, 0.0005 * side), w, w, *f.grouse_red);
                }
            }
        }
        Form::BarnacleGoose => {
            let young = a.size < YOUNG;
            // grey over its back and folded wings, barred black and white, finer than the far view
            // draws: the grey they make together
            let grey = var(*f.barnacle_goose);
            // a gosling's black and white still dull, greyed
            let dull = |c: Rgba| if young { mix(c, grey, 0.4) } else { c };
            let (black, white, pale) = (dull(*f.barnacle_goose_black), dull(*f.barnacle_goose_white), *f.barnacle_goose_pale);
            if a.flying {
                // in flight: grey wings, the flight feathers dark, the neck black and the face white
                let w = Wings { goose: true, body: grey, tail: black, coverts: grey, secondaries: shade(grey, 0.62), hand: shade(grey, 0.55), neck: vec![black], head: white, bill: black, bill_len: 0.6, head_len: 0.0022, legs: None, neck_len: 0.9, thin: FINE };
                b.flight(&w, step);
                return;
            }
            // black legs, the body grey, pale beneath, white under the tail, and the black tail
            b.goose_body(step, young, [black, grey, pale, white, black], None);
            // the black breast and the long black neck, up to watch or down to graze, and the
            // white face under the black crown (a gosling's head grey all over); its short bill
            // finer than the far view draws
            b.lump(v(0.0011, 0.0031, 0.0), v(0.0025, 0.0033, 0.0), 0.0022, 0.0022, black);
            let head = Head::between([v(0.0038, 0.0083, 0.0), v(0.0051, 0.001, 0.0)], [-0.1, -1.3], 0.0022, h);
            b.limb(v(0.0018, 0.0038, 0.0), head.at(0.2, -0.0001, 0.0), 0.0012, 0.0013, black);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(0.85, -0.0001, 0.0), [0.0016, 0.0018], [0.0016, 0.0015], white);
            if !young {
                b.lump(head.at(-0.2, 0.0005, 0.0), head.at(0.5, 0.0005, 0.0), 0.0017, 0.0012, black);
            }
        }
        Form::Greylag | Form::CanadaGoose | Form::SwanGoose => {
            let young = a.size < YOUNG;
            // the barnacle goose's body at its own size, its neck and its bill the longer against
            // the barnacle goose's; its back's colour, and its marks', a gosling's dull, greyed
            // toward its back
            let (big, neck, bill_len, back) = match a.form {
                Form::Greylag => (GREYLAG, 1.05, 1.0, var(*f.greylag)),
                Form::CanadaGoose => (CANADA_GOOSE, 1.2, 0.9, var(*f.canada_goose)),
                _ => (SWAN_GOOSE, 1.35, 1.3, var(*f.swan_goose)),
            };
            let dull = |c: Rgba| if young { mix(c, back, 0.5) } else { c };
            let white = dull(*f.goose_white);
            // its breast's colour, its neck's in front and behind, its head's, its crown's, its
            // tail's, its bill's and its legs'
            let (breast, fore, hind, face, crown, tail, bill, legs) = match a.form {
                Form::Greylag => {
                    let grey = shade(back, 0.92);
                    (*f.greylag_pale, grey, grey, grey, grey, shade(back, 0.8), *f.greylag_bill, *f.greylag_legs)
                }
                Form::CanadaGoose => {
                    let black = dull(*f.canada_goose_black);
                    (*f.canada_goose_pale, black, black, black, black, *f.canada_goose_black, *f.canada_goose_black, *f.canada_goose_black)
                }
                _ => {
                    let (pale, dark) = (dull(*f.swan_goose_neck), dull(*f.swan_goose_dark));
                    (*f.swan_goose_pale, pale, dark, pale, dark, shade(back, 0.8), *f.swan_goose_bill, *f.swan_goose_legs)
                }
            };
            b.s *= big;
            if a.flying {
                // in flight: the greylag's forewing paler, each one's flight feathers darker
                let coverts = if a.form == Form::Greylag { shade(back, 1.18) } else { back };
                let w = Wings { goose: true, body: back, tail, coverts, secondaries: shade(back, 0.72), hand: shade(back, 0.62), neck: vec![fore], head: face, bill, bill_len: 0.8 * bill_len, head_len: 0.0022, legs: None, neck_len: neck, thin: FINE };
                b.flight(&w, step);
                return;
            }
            // the barnacle goose's body, its folded wing darker along its side (the white line
            // along the flank's edge under it finer than the far view draws)
            b.goose_body(step, young, [legs, back, breast, white, tail], Some(shade(back, 0.82)));
            // the breast, and the long neck up to watch or out and down to graze, its front's
            // colour and its back's (the swan goose's dark down the back of its neck)
            b.lump(v(0.0011, 0.0031, 0.0), v(0.0025, 0.0033, 0.0), 0.0022, 0.0022, breast);
            let foot = v(0.0018, 0.0038, 0.0);
            let head = Head::between([foot + v(0.002, 0.0045, 0.0) * neck, v(0.0018 + 0.0033 * neck, 0.001, 0.0)], [-0.1, -1.3], 0.0022, h);
            b.limb(foot, head.at(0.2, -0.0001, 0.0), 0.0012, 0.0013, fore);
            if hind != fore {
                b.limb(foot + v(-0.0005, 0.0003, 0.0), head.at(0.05, 0.0004, 0.0), 0.0011, 0.001, hind);
            }
            // the head, its crown (the swan goose's dark), the Canada goose's white chinstrap
            // across its cheeks and under its chin, and the bill: the greylag's thick and orange,
            // the Canada goose's black, the swan goose's long and black
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(0.85, -0.0001, 0.0), [0.0016, 0.0018], [0.0016, 0.0015], face);
            if crown != face {
                b.lump(head.at(-0.2, 0.0005, 0.0), head.at(0.5, 0.0005, 0.0), 0.0017, 0.0012, crown);
            }
            if a.form == Form::CanadaGoose && !young {
                b.lump(head.at(0.05, -0.0006, 0.0), head.at(0.5, -0.0007, 0.0), 0.0019, 0.001, white);
            }
            b.spike(head.at(0.6, -0.0003, 0.0), head.at(0.85 + 0.45 * bill_len, -0.0005, 0.0), [0.0013, 0.0013], bill);
        }
        Form::Gaur => {
            let young = a.size < YOUNG;
            let bull = a.male && !young;
            let coat = var(if young {
                *f.gaur_calf
            } else if bull {
                *f.gaur
            } else {
                *f.gaur_cow
            });
            let (socks, pale) = (*f.gaur_socks, *f.gaur_pale);
            if bull {
                b.s *= GAUR_BULL;
            }
            // the long legs, white from the knees down
            let leg = shade(coat, 0.85);
            b.legs_banded([0.0098, -0.0106], 0.0032, 0.0146, -0.0012, 0.0027, 0.003 * step, &[leg, leg, socks]);
            // the deep body, and over the shoulders the ridge of its spine, high at the withers
            // and falling to the middle of its back
            let trunk = Trunk { from: v(-0.0142, 0.0186, 0.0), to: v(0.0132, 0.0192, 0.0), a: [0.0098, 0.0104], b: [0.0106, 0.0122] };
            b.trunk(&trunk, coat);
            b.taper(v(-0.002, 0.0234, 0.0), v(0.0118, 0.0258, 0.0), [0.006, 0.0018], [0.0074, 0.005], coat);
            // the head held low on its thick neck, watching or down to graze; its brow ash-grey
            // between its horns and its muzzle pale
            let head = Head::between([v(0.0168, 0.0222, 0.0), v(0.0176, 0.0106, 0.0)], [-0.85, -1.4], 0.0088, h);
            b.limb(v(0.0118, 0.0198, 0.0), head.at(0.3, -0.0006, 0.0), 0.0066, 0.0086, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.8, -0.0004, 0.0), [0.0056, 0.0058], [0.0044, 0.0042], coat);
            b.taper(head.at(0.76, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0044, 0.0042], [0.0042, 0.0036], pale);
            if !young {
                b.lump(head.at(0.02, 0.0024, -0.0024), head.at(0.02, 0.0024, 0.0024), 0.0032, 0.0024, pale);
                b.lump(head.at(0.04, 0.0022, 0.0), head.at(0.42, 0.0018, 0.0), 0.0036, 0.0014, pale);
            }
            // its broad ears, out to the sides under its horns
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.16, 0.0, 0.0026 * side);
                let toward = (out * 0.9 - head.up * 0.2 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.6 + out * 0.6).normalize(), toward, [0.0026, 0.0014, 0.0036], shade(coat, 1.3), coat);
            }
            if !young {
                // the horns out from the sides of its brow, curving up and in, their points
                // turned a little back; pale, dark at their points; the cow's slighter
                let k = if bull { 1.0 } else { 0.8 };
                let (horn, point) = (*f.gaur_horn, *f.horn);
                for side in [1.0, -1.0] {
                    let out = Vec3::Z * side;
                    let root = head.at(0.05, 0.0022, 0.0022 * side);
                    let p1 = root + (out * 0.0034 + head.up * 0.0006) * k;
                    let p2 = p1 + (out * 0.0008 + head.up * 0.0032 - head.dir * 0.0006) * k;
                    let tip = p2 + (head.up * 0.0018 - out * 0.0016 - head.dir * 0.0008) * k;
                    b.taper(root - out * 0.0012, p1, [0.0024, 0.0022], [0.002, 0.0019], horn);
                    b.taper(p1, p2, [0.002, 0.0019], [0.0017, 0.0016], horn);
                    b.spike(p2, tip, [0.0016, 0.0016], point);
                }
                // the tail, down to its hocks, and its tuft
                b.limb(v(-0.0142, 0.0232, 0.0), v(-0.0158, 0.0112, 0.0), 0.0012, 0.0012, coat);
                b.spike(v(-0.0158, 0.0112, 0.0), v(-0.016, 0.0086, 0.0), [0.0017, 0.0017], shade(coat, 0.7));
            }
        }
        Form::SlothBear => {
            let coat = var(*f.sloth_bear);
            let (muzzle, chest) = (*f.sloth_bear_muzzle, *f.sloth_bear_chest);
            b.legs([0.0036, -0.004], 0.0022, 0.0088, -0.0012, 0.0024, 0.0022 * step, shade(coat, 0.9));
            // the heavy body under its long shaggy coat, and the mane over its shoulders and neck
            let trunk = Trunk { from: v(-0.0058, 0.0108, 0.0), to: v(0.0044, 0.0104, 0.0), a: [0.0068, 0.0066], b: [0.0068, 0.0072] };
            b.trunk(&trunk, coat);
            b.lump(v(0.0008, 0.0124, 0.0), v(0.0058, 0.0118, 0.0), 0.0078, 0.0044, coat);
            // the pale V on its chest, under the mane
            b.lump(v(0.005, 0.0098, 0.0), v(0.0064, 0.01, 0.0), 0.0036, 0.0026, chest);
            // the head low on its short neck, up to look or down to nose the ground, its long
            // muzzle pale grey to its dark nose
            let head = Head::between([v(0.0074, 0.012, 0.0), v(0.0078, 0.0062, 0.0)], [-0.35, -1.25], 0.0062, h);
            b.limb(v(0.0048, 0.0112, 0.0), head.at(0.3, -0.0004, 0.0), 0.0048, 0.005, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.5, -0.0002, 0.0), [0.0052, 0.005], [0.0044, 0.004], coat);
            b.taper(head.at(0.45, -0.0006, 0.0), head.at(0.82, -0.001, 0.0), [0.0028, 0.0026], [0.0021, 0.0019], muzzle);
            b.taper(head.at(0.8, -0.001, 0.0), head.at(1.0, -0.001, 0.0), [0.0021, 0.0019], [0.0019, 0.0017], shade(coat, 0.8));
            // its big round ears, shaggy, out to the sides
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0018, 0.0022 * side);
                let toward = (Vec3::Y * 0.6 + out * 0.7 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.7 + out * 0.5).normalize(), toward, [0.0026, 0.0014, 0.0024], shade(coat, 1.15), coat);
            }
        }
        Form::Langur => {
            let (coat, pale, dark) = (var(*f.langur), *f.langur_pale, *f.langur_dark);
            // (drawn a fifth larger than the frame below: longer of limb and of body than the
            // rhesus macaque)
            b.s *= 1.2;
            // on all fours on its long limbs, its hands and feet black
            b.legs_banded([0.003, -0.003], 0.0012, 0.0052, -0.001, 0.0012, 0.0016 * step, &[coat, coat, dark]);
            // the slim body, grey above and paler beneath
            let trunk = Trunk { from: v(-0.0038, 0.0062, 0.0), to: v(0.0034, 0.0066, 0.0), a: [0.0032, 0.0034], b: [0.003, 0.0036] };
            b.trunk(&trunk, coat);
            b.lump(v(-0.0026, 0.0052, 0.0), v(0.0026, 0.0054, 0.0), 0.0028, 0.0012, pale);
            // the round head, pale about its black face, watching or down to forage
            let head = Head::between([v(0.0042, 0.0099, 0.0), v(0.0048, 0.0058, 0.0)], [-0.15, -1.0], 0.0036, h);
            b.limb(v(0.0028, 0.0068, 0.0), head.at(0.3, -0.0002, 0.0), 0.0022, 0.0024, coat);
            b.taper(head.at(-0.05, 0.0002, 0.0), head.at(0.62, 0.0, 0.0), [0.0034, 0.0034], [0.0032, 0.003], pale);
            b.taper(head.at(0.5, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0026, 0.0026], [0.0021, 0.002], dark);
            // the long tail, from its root up and back over the rump in an arch and forward over
            // its back, in a few straight lengths; its root is in the body
            let (p0, c, p2) = (v(-0.0034, 0.0068, 0.0), v(-0.0082, 0.0146, 0.0), v(-0.0012, 0.0118, 0.0));
            let curve = |t: f32| quad(p0, c, p2, t);
            let lengths = [0.0, 0.3, 0.55, 0.78, 1.0];
            for k in 0..4 {
                let w = 0.0015 - 0.0001 * k as f32;
                b.block(curve(lengths[k]), curve(lengths[k + 1]), [w, w], [w - 0.0001, w - 0.0001], coat, k == 3);
            }
        }
        Form::BactrianCamel | Form::Dromedary => {
            let young = a.size < YOUNG;
            let two = a.form == Form::BactrianCamel;
            // the Bactrian's coat brown, thicker and darker in winter, its long hair darker still;
            // the dromedary's sandy and short the year round; their muzzles pale
            let (coat, wool, pale) = if two {
                (var(mix(*f.bactrian, *f.bactrian_winter, a.coat)), *f.bactrian_wool, *f.bactrian_pale)
            } else {
                (var(*f.dromedary), *f.dromedary, *f.dromedary_pale)
            };
            // how long the Bactrian's long hair is: some in summer, the most in winter, none on a
            // calf or a dromedary
            let shag = if two && !young { 0.4 + 0.6 * a.coat } else { 0.0 };
            // (the dromedary stands a little higher on its longer legs)
            let y = if two { 0.0 } else { 0.0008 };
            // the long legs, and the Bactrian's forearms in their long hair
            let (fore, track, top, w) = (0.0098, 0.0027, 0.0176 + y, 0.0021);
            b.legs([fore, -0.0104], track, top, -0.0012, w, 0.0036 * step, shade(coat, 0.95));
            if shag > 0.0 {
                for (z, sign) in [(track, 1.0), (-track, -1.0)] {
                    let (from, to) = (v(fore, top, z), v(fore + 0.0036 * step * sign, -0.0012, z));
                    let thick = w + 0.0012 + 0.001 * shag;
                    b.lump(from.lerp(to, 0.08), from.lerp(to, 0.3 + 0.1 * shag), thick, thick, wool);
                }
            }
            // the body, deepest at the chest, the withers lower than the humps
            let trunk = Trunk { from: v(-0.0128, 0.0214 + y, 0.0), to: v(0.0118, 0.0204 + y, 0.0), a: [0.0076, 0.0094], b: [0.0086, 0.0104] };
            b.trunk(&trunk, coat);
            // the humps, rounded: the Bactrian's two over its shoulders and its loins, the
            // dromedary's one over the middle of its back; a calf's low; long hair on the
            // Bactrian's tops
            let humps: &[(f32, [f32; 2])] = if two { &[(0.0044, [0.0068, 0.0072]), (-0.0064, [0.0068, 0.0072])] } else { &[(-0.0008, [0.0076, 0.013])] };
            for &(x, [across, long]) in humps {
                let foot = v(x, 0.0248 + y, 0.0);
                let (mid, crest) = (foot + Vec3::Y * 0.0052, foot + Vec3::Y * 0.0082);
                let (waist, top) = ([across * 0.82, long * 0.76], [across * 0.45, long * 0.36]);
                if young {
                    // (a calf's in one piece, no finer than the far view draws)
                    b.taper(foot, foot + Vec3::Y * 0.0037, [across, long], top, coat);
                    continue;
                }
                b.taper(foot, mid, [across, long], waist, coat);
                b.taper(mid, crest, waist, top, coat);
                if shag > 0.0 {
                    b.lump(crest - Vec3::Y * 0.0018, crest + Vec3::Y * (0.0004 + 0.0008 * shag), across * 0.6, long * 0.55, wool);
                }
            }
            // the long neck, forward and down from the chest and up again to the head, held high
            // to watch or reaching down to the ground's shrubs
            let head = Head::between([v(0.0236, 0.0328 + y, 0.0), v(0.0236, 0.0078, 0.0)], [-0.12, -1.35], 0.0082, h);
            let base = v(0.0106, 0.0218 + y, 0.0);
            let bend = v(0.0186, 0.021 + y, 0.0).lerp(v(0.0196, 0.0138, 0.0), h);
            let throat = head.at(0.14, -0.0006, 0.0);
            let waist = [0.0042, 0.0054];
            b.taper(base, bend + (bend - base).normalize() * 0.0012, [0.0052, 0.0078], waist, coat);
            b.taper(bend - (throat - bend).normalize() * 0.0012, throat, waist, [0.0036, 0.0046], coat);
            if shag > 0.0 {
                // the Bactrian's long hair hanging under its neck, and on its crown
                let deep = 0.0016 + 0.003 * shag;
                let (p, q) = (base.lerp(bend, 0.3), bend);
                b.taper(p - Vec3::Y * (0.0024 + deep * 0.5), q - Vec3::Y * (0.0018 + deep * 0.4), [0.0036, deep], [0.0032, deep * 0.8], wool);
                b.taper(head.at(-0.04, 0.0022, 0.0), head.at(0.3, 0.0018, 0.0), [0.0034, 0.0016 + 0.0012 * shag], [0.003, 0.0014 + 0.001 * shag], wool);
            }
            // the long head, its muzzle pale and its lip over its chin
            b.taper(head.at(-0.06, 0.0, 0.0), head.at(0.6, -0.0004, 0.0), [0.0038, 0.0046], [0.003, 0.0034], coat);
            b.taper(head.at(0.56, -0.0006, 0.0), head.at(1.0, -0.0009, 0.0), [0.003, 0.0034], [0.0027, 0.003], pale);
            // its small round ears, set back and out to the sides
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.06, 0.0016, 0.0013 * side);
                let toward = (Vec3::Y * 0.5 + head.up * 0.2 + out * 0.6 - head.dir * 0.45).normalize();
                b.ear(root, (head.dir * 0.4 + out * 0.8).normalize(), toward, [0.002, 0.0016, 0.002], shade(coat, 0.85), coat);
            }
            // the thin tail to its hocks, and its tuft (a calf's finer than the far view draws)
            if !young {
                b.limb(v(-0.0126, 0.0248 + y, 0.0), v(-0.0136, 0.0176 + y, 0.0), 0.0014, 0.0014, coat);
                b.spike(v(-0.0136, 0.0182 + y, 0.0), v(-0.0138, 0.0148 + y, 0.0), [0.002, 0.002], shade(coat, 0.7));
            }
        }
        Form::Bison | Form::Wisent => {
            let young = a.size < YOUNG;
            let bull = a.male && !young;
            let wisent = a.form == Form::Wisent;
            // the cape over the head, the hump and the forelegs, darker than the hindquarters, the
            // more so in summer as the bison sheds; the calves red-brown all over
            let (coat, cape) = if young {
                (var(*f.bison_calf), var(*f.bison_calf))
            } else if wisent {
                (var(mix(*f.wisent, *f.wisent_winter, a.coat)), var(*f.wisent_cape))
            } else {
                (var(mix(*f.bison, *f.bison_winter, a.coat)), var(*f.bison_cape))
            };
            if bull {
                b.s *= BISON_BULL;
            }
            // (the wisent stands higher on its longer legs)
            let y = if wisent { 0.0018 } else { 0.0 };
            let (fore, track, top) = (0.0078, 0.0026, 0.0122 + y);
            b.legs([fore, -0.0088], track, top, -0.0012, 0.0026, 0.003 * step, shade(coat, 0.8));
            // the body, deep at the shoulders and falling to the small rump
            let trunk = Trunk { from: v(-0.0124, 0.0156 + y, 0.0), to: v(0.0096, 0.0166 + y, 0.0), a: [0.008, 0.009], b: [0.0096, 0.012] };
            b.trunk(&trunk, coat);
            // the cape standing out over the forequarters, the hump high over the shoulders (the
            // wisent's lower, a calf's low), and the long hair of the forelegs to the knees (the
            // bison's chaps; the wisent's slighter)
            b.taper(v(-0.0008, 0.0164 + y, 0.0), v(0.0102, 0.0166 + y, 0.0), [0.0102, 0.0124], [0.0104, 0.0128], cape);
            let hump = if young {
                0.4
            } else if wisent {
                0.6
            } else {
                1.0
            };
            b.taper(v(-0.0046, 0.0204 + y, 0.0), v(0.0072, 0.0208 + y + 0.0012 * hump, 0.0), [0.0074, 0.002], [0.0088, 0.004 + 0.003 * hump], cape);
            let chaps = if wisent || young { 0.0032 } else { 0.0042 };
            for (z, sign) in [(track, 1.0), (-track, -1.0)] {
                let (from, to) = (v(fore, top, z), v(fore + 0.003 * step * sign, -0.0012, z));
                b.lump(from.lerp(to, 0.1), from.lerp(to, 0.5), chaps, chaps, cape);
            }
            // the great head held low, its brow to the front, watching or down to graze (the
            // wisent's carried higher), on its short thick neck; the long hair over its brow, and
            // its muzzle dark
            let head = if wisent {
                Head::between([v(0.0136, 0.0198 + y, 0.0), v(0.0142, 0.0094, 0.0)], [-0.95, -1.45], 0.0084, h)
            } else {
                Head::between([v(0.0132, 0.0172, 0.0), v(0.0138, 0.0092, 0.0)], [-1.1, -1.45], 0.0086, h)
            };
            b.limb(v(0.0092, 0.0188 + y, 0.0), head.at(0.25, -0.0004, 0.0), 0.0072, 0.0092, cape);
            b.taper(head.at(-0.06, 0.0006, 0.0), head.at(0.74, -0.0002, 0.0), [0.0066, 0.0074], [0.005, 0.0052], cape);
            b.taper(head.at(0.7, -0.0004, 0.0), head.at(1.0, -0.0006, 0.0), [0.0044, 0.0044], [0.0038, 0.0036], shade(cape, 0.75));
            // its ears out to the sides under its horns
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.18, 0.0, 0.0028 * side);
                let toward = (out * 0.9 - head.up * 0.2 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.6 + out * 0.6).normalize(), toward, [0.0026, 0.0014, 0.003], shade(cape, 1.2), cape);
            }
            if !young {
                // the beard hanging from its chin (the wisent's shorter), the less as it grazes
                let chin = head.at(0.55, -0.003, 0.0);
                let long = if wisent { 0.0024 } else { 0.004 } * (1.0 - 0.5 * h);
                b.taper(chin + Vec3::Y * 0.0008, chin - Vec3::Y * long, [0.003, 0.0034], [0.0024, 0.0024], cape);
                // the short horns out from the sides of its head and curving up and back, black
                // (the wisent's longer and turned forward at their points); the cow's slighter
                let k = if bull { 1.0 } else { 0.8 } * if wisent { 1.3 } else { 1.0 };
                let rise = (head.up * 0.35 - head.dir * 0.65).normalize();
                let ahead = if wisent { 0.0008 } else { 0.0 };
                for side in [1.0, -1.0] {
                    let out = Vec3::Z * side;
                    let root = head.at(0.1, 0.0016, 0.0026 * side);
                    let bend = root + (out * 0.0022 + rise * 0.0004) * k;
                    let tip = bend + (rise * 0.0022 - out * 0.0006 + head.up * ahead) * k;
                    b.taper(root - out * 0.0012, bend, [0.002, 0.002], [0.0018, 0.0018], *f.bison_horn);
                    b.spike(bend, tip, [0.0018, 0.0018], *f.bison_horn);
                }
                // the tail, and its tuft
                b.limb(v(-0.0124, 0.0186 + y, 0.0), v(-0.0134, 0.0118 + y, 0.0), 0.0012, 0.0012, coat);
                b.spike(v(-0.0134, 0.0122 + y, 0.0), v(-0.0136, 0.0094 + y, 0.0), [0.0018, 0.0018], cape);
            }
        }
        Form::MuskOx => {
            let young = a.size < YOUNG;
            let bull = a.male && !young;
            let coat = var(*f.musk_ox);
            let (saddle, legs, horn) = (*f.musk_ox_saddle, *f.musk_ox_legs, *f.musk_ox_horn);
            if bull {
                b.s *= MUSK_OX_BULL;
            }
            // the short legs, pale below the skirt
            b.legs([0.0062, -0.0068], 0.0022, 0.0092, -0.0012, 0.0022, 0.0024 * step, legs);
            // the body, and over it the coat of long guard hair hanging in a skirt nearly to the
            // ground (the longer in winter, a calf's short); the hump over the shoulders, and the
            // pale saddle behind it
            let trunk = Trunk { from: v(-0.0108, 0.0124, 0.0), to: v(0.0074, 0.0128, 0.0), a: [0.0086, 0.009], b: [0.0094, 0.0108] };
            b.trunk(&trunk, coat);
            let hang = if young { 0.0012 } else { 0.0028 + 0.0012 * a.coat };
            b.taper(v(-0.0114, 0.0122 - hang * 0.5, 0.0), v(0.008, 0.0126 - hang * 0.5, 0.0), [0.0104, 0.0084 + hang], [0.0112, 0.0098 + hang], coat);
            b.taper(v(-0.0026, 0.0168, 0.0), v(0.0066, 0.0176, 0.0), [0.0074, 0.0028], [0.0088, 0.005], coat);
            if !young {
                b.mark(trunk.back(patch([0.12, 0.5], [-0.45, 0.45])), mix(coat, saddle, 0.6));
            }
            // the head held low on its short neck, watching or down to graze, its muzzle pale,
            // and the long hair hanging from its throat
            let head = Head::between([v(0.0104, 0.0138, 0.0), v(0.0112, 0.0068, 0.0)], [-1.15, -1.45], 0.0066, h);
            b.limb(v(0.0066, 0.0146, 0.0), head.at(0.25, -0.0004, 0.0), 0.0064, 0.0074, coat);
            b.taper(head.at(-0.05, 0.0004, 0.0), head.at(0.76, -0.0002, 0.0), [0.005, 0.0054], [0.0038, 0.0038], coat);
            b.taper(head.at(0.72, -0.0003, 0.0), head.at(1.0, -0.0004, 0.0), [0.0036, 0.0034], [0.0032, 0.0028], saddle);
            b.lump(head.at(0.15, -0.0026, 0.0), head.at(0.6, -0.0028, 0.0), 0.0042, 0.0036, coat);
            if !young {
                // the horns, pale and dark at their points: the bull's meet in a boss across his
                // brow, the cow's are smaller with hair between them; each goes down beside the
                // face and hooks out and up at its point
                let k = if bull { 1.0 } else { 0.75 };
                if bull {
                    b.taper(head.at(-0.02, 0.0024, 0.0), head.at(0.22, 0.0022, 0.0), [0.0064, 0.0022], [0.0062, 0.002], horn);
                }
                for side in [1.0, -1.0] {
                    let out = Vec3::Z * side;
                    let root = head.at(0.08, 0.0022, if bull { 0.0026 } else { 0.0018 } * side);
                    let p1 = root + out * 0.0018 * k - head.up * 0.0002;
                    let p2 = p1 + (head.dir * 0.0026 - head.up * 0.0008) * k + out * 0.0004;
                    let tip = p2 + (out * 0.0012 + head.up * 0.0012 - head.dir * 0.0004) * k;
                    b.taper(root, p1, [0.0026, 0.0022], [0.0022, 0.0019], horn);
                    b.taper(p1, p2, [0.0022, 0.0019], [0.0018, 0.0016], horn);
                    b.spike(p2, tip, [0.0016, 0.0016], *f.horn);
                }
            }
        }
        Form::Guanaco | Form::Vicuna => {
            let young = a.size < YOUNG;
            let vicuna = a.form == Form::Vicuna;
            // cinnamon over a white belly, the guanaco's head grey-black and the vicuña's its
            // coat's colour
            let coat = var(if vicuna { *f.vicuna } else { *f.guanaco });
            let white = *f.guanaco_white;
            let face = if vicuna { shade(coat, 0.94) } else { *f.guanaco_face };
            if vicuna {
                b.s *= VICUNA;
            }
            // the long, slender legs
            b.legs([0.0058, -0.0064], 0.0018, 0.0118, -0.0012, 0.0016, 0.0026 * step, coat);
            let trunk = Trunk { from: v(-0.0082, 0.0142, 0.0), to: v(0.0068, 0.0148, 0.0), a: [0.0056, 0.0066], b: [0.0058, 0.0074] };
            b.trunk(&trunk, coat);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.08, 0.92], [-1.0, -0.5])), white);
            }
            // the long neck, upright to watch or bent down to graze, pale down the front of its
            // lower part (no further up than the far view can draw the stripe)
            let head = Head::between([v(0.0116, 0.0262, 0.0), v(0.0136, 0.0054, 0.0)], [-0.35, -1.35], 0.0048, h);
            let neck = Trunk { from: v(0.0056, 0.0154, 0.0), to: head.at(0.12, -0.0004, 0.0), a: [0.0034, 0.0054], b: [0.0024, 0.0028] };
            b.trunk(&neck, coat);
            for side in [1.0, -1.0] {
                b.mark(neck.side(side, patch([0.05, 0.7], [-1.0, -0.2])), mix(coat, white, 0.6));
            }
            // the vicuña's bib of long white hair, on its chest between its forelegs
            if vicuna && !young {
                b.taper(v(0.0064, 0.0136, 0.0), v(0.0072, 0.0092, 0.0), [0.0036, 0.0028], [0.003, 0.0022], white);
            }
            // the small head, and its long pointed ears, upright
            b.taper(head.at(-0.06, 0.0, 0.0), head.at(0.62, -0.0003, 0.0), [0.0026, 0.003], [0.0022, 0.0024], face);
            b.taper(head.at(0.58, -0.0004, 0.0), head.at(1.0, -0.0005, 0.0), [0.0022, 0.0024], [0.002, 0.002], face);
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.06, 0.0009, 0.0008 * side);
                let toward = (Vec3::Y * 0.85 + head.up * 0.2 + out * 0.3 + head.dir * 0.05).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0015, 0.0012, 0.0034], shade(face, 1.2), face);
            }
            // the short tail, held down (a young one's finer than the far view draws)
            if !young {
                b.taper(v(-0.0082, 0.0166, 0.0), v(-0.0096, 0.0134, 0.0), [0.0018, 0.002], [0.0017, 0.0017], shade(coat, 0.9));
            }
        }
        Form::BrownBear | Form::BlackBear => {
            let young = a.size < YOUNG;
            let brown = a.form == Form::BrownBear;
            // (built at about the sloth bear's frame, and drawn the larger)
            b.s *= if brown { BROWN_BEAR } else { BLACK_BEAR };
            // the brown bear brown, grizzled paler over its hump, its legs darker; the black bear
            // black, its muzzle tan
            let (coat, pale, dark) = if brown {
                (var(*f.brown_bear), *f.brown_bear_pale, *f.brown_bear_dark)
            } else {
                (var(*f.black_bear), *f.black_bear_muzzle, shade(*f.black_bear, 0.85))
            };
            b.legs([0.0036, -0.0042], 0.0024, 0.0088, -0.0012, 0.0028, 0.0022 * step, if brown { dark } else { shade(coat, 0.9) });
            // the heavy body: the brown bear's rump lower than its shoulders, the black bear's as
            // high or higher
            let (rump, withers) = if brown { (0.0104, 0.0108) } else { (0.011, 0.0104) };
            let trunk = Trunk { from: v(-0.0062, rump, 0.0), to: v(0.0046, withers, 0.0), a: [0.0068, 0.0066], b: [0.0072, 0.0074] };
            b.trunk(&trunk, coat);
            if brown && !young {
                // the hump of muscle over its shoulders, rising from its back, grizzled paler
                b.taper(v(-0.002, 0.0142, 0.0), v(0.0044, 0.0146, 0.0), [0.0056, 0.0014], [0.0068, 0.0042], mix(coat, pale, 0.25));
            }
            // the head on its short thick neck, up to look or down to forage: the brown bear's
            // broad, its brow high over its muzzle; the black bear's narrower, its face straight
            // and its muzzle longer and tan
            let head = Head::between([v(0.0076, 0.0122, 0.0), v(0.008, 0.006, 0.0)], [-0.3, -1.2], 0.0058, h);
            b.limb(v(0.005, 0.0114, 0.0), head.at(0.3, -0.0004, 0.0), 0.005, 0.0052, coat);
            let (skull, from) = if brown { ([0.0056, 0.0056], 0.45) } else { ([0.0048, 0.0046], 0.38) };
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.5, -0.0002, 0.0), skull, [skull[0] - 0.0008, skull[1] - 0.001], coat);
            b.taper(head.at(from, -0.0009, 0.0), head.at(0.84, -0.0011, 0.0), [0.003, 0.0028], [0.0024, 0.0021], if brown { shade(coat, 1.08) } else { pale });
            if !young {
                // its dark nose (a cub's finer than the far view draws)
                b.taper(head.at(0.78, -0.0011, 0.0), head.at(1.0, -0.0011, 0.0), [0.0022, 0.0019], [0.0019, 0.0016], dark);
            }
            // its ears, small and round, the black bear's larger and more upright
            let (ears, up, over) = if brown { ([0.0018, 0.0011, 0.0022], 0.6, 0.0026) } else { ([0.0021, 0.0012, 0.0028], 0.8, 0.0022) };
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, over, 0.0019 * side);
                let toward = (Vec3::Y * up + out * (1.2 - up) - head.dir * 0.15).normalize();
                b.ear(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, ears, shade(coat, 1.15), coat);
            }
        }
        Form::Puma => {
            let young = a.size < YOUNG;
            // (built at the lioness's frame, and drawn the smaller)
            b.s *= PUMA;
            let coat = var(*f.puma);
            let (pale, dark) = (*f.puma_pale, *f.puma_dark);
            b.legs([0.0074, -0.0086], 0.0024, 0.0102, -0.0012, 0.0024, 0.0032 * step, shade(coat, 0.95));
            // the long, slender body, its back rising to its rump, which stands higher than its
            // shoulders, and pale under its belly
            let trunk = Trunk { from: v(-0.011, 0.0138, 0.0), to: v(0.0088, 0.0124, 0.0), a: [0.0064, 0.0066], b: [0.0066, 0.0072] };
            b.trunk(&trunk, coat);
            b.lump(v(-0.0078, 0.0104, 0.0), v(0.0068, 0.0098, 0.0), 0.0052, 0.002, pale);
            if young {
                // a kitten's black spots in rows along its sides, as large as the far view draws
                for side in [1.0, -1.0] {
                    for (row, u) in [0.32, -0.36].into_iter().enumerate() {
                        for k in 0..3 {
                            let t = 0.15 + 0.7 * (k as f32 + 0.25 + 0.5 * row as f32) / 3.0;
                            b.mark(trunk.side(side, patch([t - 0.075, t + 0.075], [u - 0.32, u + 0.32])), dark);
                        }
                    }
                }
            }
            // the small round head, held up to watch or down to drink, its muzzle and its chin
            // white, its round ears black behind (the black at its muzzle's sides finer than the
            // far view draws)
            let head = Head::between([v(0.0116, 0.0182, 0.0), v(0.013, 0.0096, 0.0)], [-0.3, -1.2], 0.006, h);
            b.limb(v(0.0074, 0.0132, 0.0), head.at(0.25, -0.0006, 0.0), 0.0048, 0.0054, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.6, 0.0, 0.0), [0.0054, 0.0052], [0.0048, 0.0046], coat);
            b.taper(head.at(0.55, -0.0012, 0.0), head.at(1.0, -0.0015, 0.0), [0.0036, 0.003], [0.0028, 0.0022], pale);
            // (a kitten's ears the larger for its size)
            let ears = if young { [0.0025, 0.0015, 0.0025] } else { [0.002, 0.0012, 0.002] };
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.0022, 0.002 * side);
                let toward = (Vec3::Y * 0.7 + head.up * 0.2 + out * 0.45 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir * 0.8 + out * 0.4).normalize(), toward, ears, pale, dark);
            }
            // the long, thick tail, hanging from its rump and out behind it low over the ground,
            // turned up at its black tip (a kitten's finer than the far view draws)
            let (p0, c, p2) = (v(-0.0106, 0.0152, 0.0), v(-0.0126, 0.0062, 0.0), v(-0.0196, 0.004, 0.0));
            let curve = |t: f32| quad(p0, c, p2, t);
            for k in 0..4 {
                b.limb(curve(k as f32 / 4.0), curve((k + 1) as f32 / 4.0), 0.0021, 0.0021, coat);
            }
            if !young {
                let along = (p2 - curve(0.9)).normalize();
                b.taper(p2 - along * 0.0006, p2 + v(-0.0018, 0.0022, 0.0), [0.0021, 0.0021], [0.0016, 0.0016], dark);
            }
        }
        Form::Lemming | Form::NorwayLemming | Form::CollaredLemming => {
            // a small round vole, drawn as large as the far view's grain lets its legs be, the
            // ptarmigan's size (some 13 to 16 cm long, against its 35): its ears in its fur and
            // its stub of a tail finer than the far view draws. The brown lemming grey over its
            // head and shoulders and chestnut behind; the Norway lemming black over its head and
            // shoulders and down its back, yellow-brown on its sides and rump; the collared
            // lemming grey, a black stripe down its back and its collar rusty, and white all
            // over in winter
            let (coat, fore, stripe, collar) = match a.form {
                Form::Lemming => (var(*f.lemming), Some(*f.lemming_head), None, None),
                Form::NorwayLemming => {
                    let black = *f.norway_lemming_black;
                    (var(*f.norway_lemming), Some(black), Some(black), None)
                }
                _ => {
                    let white = *f.collared_lemming_winter;
                    let coat = var(mix(*f.collared_lemming, white, a.coat));
                    (coat, None, Some(mix(*f.collared_lemming_stripe, white, a.coat)), Some(mix(*f.collared_lemming_collar, white, a.coat)))
                }
            };
            // four short legs under it, the near fore and the far hind forward in a step
            b.legs([0.0008, -0.0009], 0.0006, 0.0016, -0.0004, 0.0011, 0.0008 * step, shade(coat, 0.8));
            // the round body, a little higher over its rump; the head's colour over the
            // shoulders, the stripe down the back from them, and the collar low on either side
            // ahead (each as fine as the far view draws: half the back across)
            let trunk = Trunk { from: v(-0.0017, 0.0016, 0.0), to: v(0.0009, 0.0015, 0.0), a: [0.0024, 0.0024], b: [0.0024, 0.0021] };
            b.trunk(&trunk, coat);
            if let Some(fore) = fore {
                b.mark(trunk.back(patch([0.5, 1.0], [-1.0, 1.0])), fore);
                for side in [1.0, -1.0] {
                    b.mark(trunk.side(side, patch([0.5, 1.0], [-1.0, 1.0])), fore);
                }
            }
            if let Some(stripe) = stripe {
                let along = if fore.is_some() { [0.0, 0.5] } else { [0.0, 1.0] };
                b.mark(trunk.back(patch(along, [-0.55, 0.55])), stripe);
            }
            if let Some(collar) = collar {
                for side in [1.0, -1.0] {
                    b.mark(trunk.side(side, patch([0.5, 1.0], [-1.0, 0.3])), collar);
                }
            }
            // the blunt round head, up to watch or down to the moss and the sedge
            let head = Head::between([v(0.0011, 0.0027, 0.0), v(0.0015, 0.0011, 0.0)], [-0.15, -1.1], 0.0017, h);
            b.taper(head.at(-0.3, 0.0, 0.0), head.at(1.0, -0.0001, 0.0), [0.0019, 0.0019], [0.0014, 0.0014], fore.unwrap_or(coat));
        }
        Form::Crane | Form::SandhillCrane | Form::Sarus | Form::DemoiselleCrane | Form::CrownedCrane | Form::RedCrownedCrane | Form::BlueCrane => {
            // the cranes: tall on their long legs, the neck long and the bill as long as the head
            // or longer, the tertials drooping over the tail in a bustle; each kind its size and
            // its colours: its body's, its primaries' under the bustle, the bustle's and its
            // tips', its neck's from its foot up (in thirds), its head's, its legs' and its bill's
            let (big, body, primaries, bustle, tips) = match a.form {
                Form::Crane => {
                    let grey = var(*f.crane);
                    (1.0, grey, *f.crane_black, grey, *f.crane_black)
                }
                Form::SandhillCrane => {
                    // stained rusty in summer, grey after the moult
                    let grey = var(mix(*f.sandhill_crane, *f.sandhill_crane_winter, a.coat));
                    (SANDHILL, grey, shade(grey, 0.72), grey, shade(grey, 0.82))
                }
                Form::Sarus => {
                    let grey = var(*f.sarus);
                    (SARUS, grey, shade(grey, 0.62), shade(grey, 1.08), shade(grey, 0.92))
                }
                Form::DemoiselleCrane => {
                    let grey = var(*f.demoiselle_crane);
                    (DEMOISELLE, grey, shade(grey, 0.62), grey, *f.demoiselle_crane_tips)
                }
                Form::RedCrownedCrane => {
                    // white, but the black of its tertials' bustle over its white tail
                    let white = var(*f.red_crowned_crane);
                    (RED_CROWNED, white, white, *f.crane_black, *f.crane_black)
                }
                Form::BlueCrane => {
                    let grey = var(*f.blue_crane);
                    (BLUE_CRANE, grey, shade(grey, 0.58), *f.blue_crane_tertials, shade(*f.blue_crane_tertials, 0.8))
                }
                _ => {
                    let slate = var(*f.crowned_crane);
                    (CROWNED, slate, *f.crane_black, *f.crowned_crane_tertials, shade(*f.crowned_crane_tertials, 0.82))
                }
            };
            let black = *f.crane_black;
            let (neck, head_col, legs, bill, bill_len) = match a.form {
                Form::Crane => ([body, black, black], black, black, *f.crane_bill, 1.0),
                Form::SandhillCrane => {
                    let grey = var(*f.sandhill_crane_winter);
                    ([grey; 3], grey, black, *f.crane_bill_dark, 1.0)
                }
                Form::Sarus => ([body, body, *f.sarus_red], *f.sarus_red, *f.sarus_legs, *f.crane_bill, 1.05),
                Form::DemoiselleCrane => ([black; 3], black, black, *f.crane_bill, 0.6),
                Form::RedCrownedCrane => ([black; 3], black, shade(black, 1.4), *f.red_crowned_crane_bill, 1.05),
                Form::BlueCrane => ([body; 3], body, black, *f.blue_crane_bill, 0.7),
                _ => {
                    let pale = *f.crowned_crane_neck;
                    ([pale; 3], black, black, *f.crane_bill_dark, 0.55)
                }
            };
            b.s *= big;
            // its finest parts as fine as the far view's grain lets them be at its size
            let thin = FINE / big.min(1.0);
            if a.flying {
                // in flight: the wing's coverts its body's colour (the crowned crane's white), the
                // flight feathers its primaries' (the red-crowned crane's secondaries black and
                // its primaries white), the bustle's tips its tail
                let (coverts, secondaries, hand) = match a.form {
                    Form::RedCrownedCrane => (body, black, body),
                    Form::CrownedCrane => (*f.crowned_crane_white, bustle, primaries),
                    _ => (body, primaries, primaries),
                };
                b.flight(&Wings { goose: false, body, tail: tips, coverts, secondaries, hand, neck: neck.to_vec(), head: head_col, bill, bill_len, head_len: 0.0034 * (0.55 + 0.45 * bill_len), legs: Some(legs), neck_len: 1.0, thin }, step);
                return;
            }
            // the long legs, black (the sarus's pink), the heel bent back and the toes forward
            b.bird_legs(v(-0.0002, 0.0088, 0.0), v(-0.0011, 0.0046, 0.0), v(0.0002, -0.0006, 0.0), 0.0012, 0.0028 * step, 0.0016, [0.0017, thin * 1.2], legs);
            // the body, deeper at the breast; the primaries' black low along its folded wing,
            // under the bustle; the crowned crane's white panel along its wing over them
            let trunk = Trunk { from: v(-0.0044, 0.01, 0.0), to: v(0.0032, 0.0104, 0.0), a: [0.0032, 0.003], b: [0.0034, 0.004] };
            b.trunk(&trunk, body);
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.0, 0.42], [-0.6, 0.3])), primaries);
                if a.form == Form::CrownedCrane {
                    b.mark(trunk.side(side, patch([0.36, 0.86], [-0.1, 0.9])), *f.crowned_crane_white);
                }
            }
            // the bustle, arching up off the rump and drooping over the tail, its tips the darker
            b.lump(v(-0.0014, 0.0121, 0.0), v(-0.0044, 0.0117, 0.0), 0.0034, 0.0022, bustle);
            b.taper(v(-0.0042, 0.0117, 0.0), v(-0.0066, 0.0089, 0.0), [0.0032, 0.0022], [0.0024, 0.0017], bustle);
            if a.form == Form::BlueCrane {
                // its long tertials trailing behind it near to the ground
                b.taper(v(-0.0062, 0.0093, 0.0), v(-0.0082, 0.0062, 0.0), [0.0023, 0.0017], [0.0016, 0.0012], bustle);
                b.taper(v(-0.008, 0.0065, 0.0), v(-0.0088, 0.0046, 0.0), [0.0016, 0.0012], [thin * 1.6, thin * 1.4], tips);
            } else {
                b.taper(v(-0.0062, 0.0093, 0.0), v(-0.0076, 0.0079, 0.0), [0.0023, 0.0017], [thin * 1.6, thin * 1.4], tips);
            }
            // the long neck, up and a little forward to watch or down to the ground to feed, in
            // its thirds' colours; the head and the bill on it
            let head = Head::between([v(0.0058, 0.0166, 0.0), v(0.009, 0.0026, 0.0)], [-0.12, -1.35], 0.0034 * (0.55 + 0.45 * bill_len), h);
            let foot = v(0.003, 0.0112, 0.0);
            let bend = v(0.0052, 0.013, 0.0).lerp(v(0.007, 0.0092, 0.0), h);
            let top = head.at(0.12, -0.0002, 0.0);
            b.neck(foot, bend, top, [0.0019, 0.0024], [0.0014, 0.0015], &neck);
            let skull = 0.0015 / head.len;
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(skull, -0.0001, 0.0), [0.0016, 0.0017], [thin * 1.4, thin * 1.4], head_col);
            b.spike(head.at(skull - 0.04, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [thin * 1.3, thin * 1.3], bill);
            match a.form {
                Form::Crane => {
                    // the red patch on its crown, and the white stripe from behind the eye down
                    // the side of the neck, to about its middle
                    b.lump(head.at(-0.1, 0.0006, 0.0), head.at(0.52, 0.0005, 0.0), thin * 1.4, thin * 1.4, *f.crane_red);
                    for side in [1.0, -1.0] {
                        let low = quad(foot, bend, top, 0.5) + Vec3::Z * (0.00095 * side);
                        b.limb(head.at(0.2, -0.0001, 0.00075 * side), low, thin * 1.05, thin * 1.4, *f.crane_white);
                    }
                }
                Form::SandhillCrane => {
                    // its bare red forehead and crown, over a pale cheek
                    b.lump(head.at(-0.1, 0.0006, 0.0), head.at(0.5, 0.0002, 0.0), 0.0017, thin * 1.35, *f.crane_red);
                    for side in [1.0, -1.0] {
                        b.lump(head.at(-0.1, -0.0003, 0.0006 * side), head.at(0.55, -0.0004, 0.0005 * side), thin * 1.4, thin * 1.4, *f.crane_white);
                    }
                }
                Form::Sarus => {
                    // its pale grey-green crown over the bare red of its head
                    b.lump(head.at(-0.04, 0.0006, 0.0), head.at(0.3, 0.0004, 0.0), 0.0014, thin * 1.4, *f.sarus_crown);
                }
                Form::RedCrownedCrane => {
                    // the red of its bare crown, and the broad white band from behind its eye down
                    // its nape to the foot of its neck
                    b.lump(head.at(-0.1, 0.0006, 0.0), head.at(0.45, 0.0006, 0.0), thin * 1.4, thin * 1.4, *f.crane_red);
                    let low = quad(foot, bend, top, 0.12) + v(-0.0008, 0.0003, 0.0);
                    b.limb(head.at(-0.15, 0.0002, 0.0), low, thin * 1.5, thin * 1.9, *f.red_crowned_crane);
                }
                Form::BlueCrane => {
                    // its large head, the pale crown swelling over its eyes and back over its nape
                    b.lump(head.at(-0.25, 0.0005, 0.0), head.at(0.4, 0.0006, 0.0), 0.0019, 0.0017, *f.blue_crane_crown);
                }
                Form::DemoiselleCrane => {
                    // the long black plumes hanging over its breast from the foot of its neck,
                    // the grey of its crown and the white tufts streaming back from its eyes
                    b.taper(v(0.0036, 0.012, 0.0), v(0.0052, 0.0084, 0.0), [0.0019, 0.0019], [0.0016, 0.0016], black);
                    b.lump(head.at(-0.15, 0.0006, 0.0), head.at(0.5, 0.0005, 0.0), thin * 1.4, thin * 1.4, *f.demoiselle_crane);
                    for side in [1.0, -1.0] {
                        b.spike(head.at(0.25, 0.0001, 0.00065 * side), head.at(-1.0, -0.0007, 0.0011 * side), [thin * 1.2, thin * 1.2], *f.crane_white);
                    }
                }
                _ => {
                    // its white cheek under a red patch, the red wattle at its throat, and the
                    // crown of golden bristles fanning up and back over its black forehead
                    let gold = *f.crowned_crane_gold;
                    for side in [1.0, -1.0] {
                        b.lump(head.at(-0.1, -0.0003, 0.00062 * side), head.at(0.55, -0.0004, 0.00055 * side), thin * 1.4, thin * 1.4, *f.crane_white);
                        b.lump(head.at(-0.05, 0.0005, 0.0006 * side), head.at(0.5, 0.0004, 0.00055 * side), thin * 1.4, thin * 1.4, *f.crane_red);
                    }
                    let throat = head.at(0.32, -0.0007, 0.0);
                    b.lump(throat, throat - head.up * 0.0014, thin * 1.4, thin * 1.4, *f.crane_red);
                    let crown = head.at(0.12, 0.0006, 0.0);
                    for (up, back, out) in [(0.0024, 0.0004, 0.0), (0.002, 0.0012, 0.0011), (0.002, 0.0012, -0.0011), (0.0016, 0.0019, 0.0016), (0.0016, 0.0019, -0.0016)] {
                        b.spike(crown, crown + head.up * up - head.dir * back + Vec3::Z * out, [thin * 1.15, thin * 1.15], gold);
                    }
                }
            }
        }
        Form::WhiteStork | Form::Marabou | Form::Jabiru => {
            // the storks: tall, a long and heavy bill, the wing tips over the short tail; the
            // white stork white, the back half of its wings black, its bill and legs red; the
            // marabou hunched, slate over white, its bare pink head and neck low over its pouch,
            // its bill huge and pale; the jabiru white, its bare neck black over a red band
            let big = match a.form {
                Form::WhiteStork => 1.0,
                Form::Marabou => MARABOU,
                _ => JABIRU,
            };
            b.s *= big;
            let white = var(*f.stork_white);
            let (legs, wings, bill) = match a.form {
                Form::WhiteStork => (*f.white_stork_red, *f.stork_black, *f.white_stork_red),
                Form::Marabou => (*f.marabou_legs, var(*f.marabou), *f.marabou_bill),
                _ => (*f.stork_black, white, *f.stork_black),
            };
            if a.flying {
                // in flight: the white stork's flight feathers black, the marabou's wings slate
                // all over, its neck drawn in and its pink head over its breast, the jabiru's
                // wings white all over and its black neck out before it
                let w = match a.form {
                    Form::WhiteStork => Wings { goose: false, body: white, tail: white, coverts: white, secondaries: wings, hand: wings, neck: vec![white, white], head: white, bill, bill_len: 1.1, head_len: 0.0048, legs: Some(legs), neck_len: 1.0, thin: FINE },
                    Form::Marabou => Wings { goose: false, body: wings, tail: wings, coverts: wings, secondaries: shade(wings, 0.85), hand: shade(wings, 0.8), neck: vec![*f.marabou_pink], head: *f.marabou_pink, bill, bill_len: 1.5, head_len: 0.0054, legs: Some(legs), neck_len: 0.35, thin: FINE },
                    _ => Wings { goose: false, body: white, tail: white, coverts: white, secondaries: white, hand: white, neck: vec![*f.jabiru_red, *f.stork_black, *f.stork_black], head: *f.stork_black, bill, bill_len: 1.4, head_len: 0.0054, legs: Some(legs), neck_len: 1.0, thin: FINE },
                };
                b.flight(&w, step);
                return;
            }
            b.bird_legs(v(0.0, 0.0082, 0.0), v(-0.0007, 0.0044, 0.0), v(0.0002, -0.0006, 0.0), 0.0013, 0.0028 * step, 0.0016, [0.0018, FINE * 1.3], legs);
            let trunk = Trunk { from: v(-0.0042, 0.0098, 0.0), to: v(0.0032, 0.0102, 0.0), a: [0.0032, 0.003], b: [0.0036, 0.004] };
            b.trunk(&trunk, white);
            // the folded wings: the white stork's flight feathers black along their back half
            // and low; the marabou's slate over its back and down its sides; the jabiru's white
            match a.form {
                Form::WhiteStork => {
                    for side in [1.0, -1.0] {
                        b.mark(trunk.side(side, patch([0.0, 0.56], [-0.4, 0.95])), wings);
                    }
                }
                Form::Marabou => {
                    b.mark(trunk.back(patch([0.0, 1.0], [-1.0, 1.0])), wings);
                    for side in [1.0, -1.0] {
                        b.mark(trunk.side(side, patch([0.0, 1.0], [-0.2, 1.0])), wings);
                    }
                }
                _ => {}
            }
            // the wing tips crossed over the tail, and the short white tail under them
            b.lump(v(-0.0044, 0.0094, 0.0), v(-0.0058, 0.0093, 0.0), 0.0024, 0.0016, white);
            b.taper(v(-0.0032, 0.0106, 0.0), v(-0.0062, 0.0096, 0.0), [0.0034, 0.0017], [0.0022, 0.0013], wings);
            // the neck and the head: the white stork's up from a shaggy foot; the marabou's
            // short, the head held low over the breast and the bill down; the jabiru's long
            let (head, neck, w) = match a.form {
                Form::WhiteStork => {
                    b.lump(v(0.0032, 0.0105, 0.0), v(0.0046, 0.0118, 0.0), 0.0025, 0.0025, shade(white, 0.97));
                    (Head::between([v(0.0054, 0.0158, 0.0), v(0.0094, 0.003, 0.0)], [-0.25, -1.3], 0.0048, h), vec![white, white], [0.0018, 0.0016])
                }
                Form::Marabou => {
                    let pink = *f.marabou_pink;
                    (Head::between([v(0.005, 0.0138, 0.0), v(0.0088, 0.0034, 0.0)], [-0.6, -1.25], 0.0054, h), vec![pink, pink], [0.0017, 0.0014])
                }
                _ => {
                    let black = *f.stork_black;
                    (Head::between([v(0.0058, 0.017, 0.0), v(0.0096, 0.003, 0.0)], [-0.15, -1.3], 0.0054, h), vec![*f.jabiru_red, black, black], [0.0019, 0.0015])
                }
            };
            let foot = v(0.003, 0.011, 0.0);
            let bend = v(0.0048, 0.0128, 0.0).lerp(v(0.0072, 0.0092, 0.0), h);
            let top = head.at(0.1, -0.0002, 0.0);
            b.neck(foot, bend, top, [w[0], w[0] + 0.0004], [w[1], w[1]], &neck);
            let head_col = if a.form == Form::WhiteStork { white } else { neck[neck.len() - 1] };
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.32, -0.0001, 0.0), [0.0015, 0.0016], [0.0013, 0.0013], head_col);
            match a.form {
                Form::WhiteStork => b.spike(head.at(0.28, -0.0001, 0.0), head.at(1.0, -0.0002, 0.0), [0.0013, 0.0014], bill),
                Form::Marabou => {
                    // the huge pale bill, deep at its foot; the white ruff at the foot of its neck
                    // and the pink pouch hanging from its throat
                    b.taper(head.at(0.24, -0.0001, 0.0), head.at(0.74, -0.0002, 0.0), [0.0017, 0.0024], [0.0013, 0.0015], bill);
                    b.spike(head.at(0.72, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [0.0013, 0.0015], bill);
                    b.lump(v(0.0026, 0.0111, 0.0), v(0.004, 0.0118, 0.0), 0.003, 0.0026, shade(white, 1.02));
                    let throat = quad(foot, bend, top, 0.55) + Vec3::X * 0.0008;
                    b.lump(throat, throat + v(0.0004, -0.0026, 0.0), 0.0016, 0.0016, *f.marabou_pouch);
                }
                _ => {
                    // the huge black bill, a little upturned
                    b.taper(head.at(0.26, -0.0001, 0.0), head.at(0.7, 0.0, 0.0), [0.0016, 0.0022], [0.0013, 0.0016], bill);
                    b.spike(head.at(0.68, 0.0, 0.0), head.at(1.0, 0.0003, 0.0), [0.0013, 0.0016], bill);
                }
            }
        }
        Form::GreatBustard | Form::KoriBustard => {
            // the bustards: heavy, upright on stout legs, the neck thick and the tail short; the
            // male far larger. The great bustard golden-brown barred black over a white belly,
            // white along its wing, its head and neck blue-grey, the male's breast chestnut and
            // in spring his white whiskers; the kori grey-brown, its neck grey, a black crest at
            // the back of its crown over a white brow and a black and white chequer at the bend
            // of its wing
            let great = a.form == Form::GreatBustard;
            let male = a.male && a.size >= YOUNG;
            let k = match (great, male) {
                (true, true) => BUSTARD * GREAT_BUSTARD_MALE,
                (false, true) => BUSTARD * KORI_MALE,
                _ => BUSTARD,
            };
            b.s *= k;
            // the females drawn smaller than the drawing, their finest parts kept as thick as the
            // far view's grain lets them be
            let g = 1.0 / k.min(1.0);
            let fine = FINE * g;
            let (back, neck_col, legs) = if great { (var(*f.great_bustard), *f.great_bustard_neck, *f.bustard_legs) } else { (var(*f.kori_bustard), *f.kori_bustard_neck, *f.kori_bustard_legs) };
            let white = *f.bustard_white;
            b.bird_legs(v(0.0, 0.0064, 0.0), v(-0.0007, 0.0034, 0.0), v(0.0002, -0.0006, 0.0), 0.0013, 0.0024 * step, 0.0014, [0.0019, fine * 1.45], legs);
            let trunk = Trunk { from: v(-0.0046, 0.008, 0.0), to: v(0.0034, 0.0084, 0.0), a: [0.0036, 0.0032], b: [0.004, 0.0044] };
            b.trunk(&trunk, back);
            b.lump(v(-0.003, 0.0066, 0.0), v(0.0026, 0.0068, 0.0), 0.0037, 0.0024, white);
            if great {
                // three broad black bars over its back, and the white of its coverts along its
                // folded wing
                for t in [0.14, 0.4, 0.66] {
                    b.mark(trunk.back(patch([t, t + 0.15], [-0.9, 0.9])), *f.bustard_black);
                }
                for side in [1.0, -1.0] {
                    b.mark(trunk.side(side, patch([0.22, 0.78], [-0.35, 0.3])), white);
                }
            } else {
                // the black and white chequer at the bend of its folded wing
                for side in [1.0, -1.0] {
                    for (t, u, col) in [(0.52, -0.4, *f.bustard_black), (0.76, -0.4, white), (0.52, 0.3, white), (0.76, 0.3, *f.bustard_black)] {
                        b.mark(trunk.side(side, patch([t, t + 0.24], [u, u + 0.7])), col);
                    }
                }
            }
            // the short tail, a little raised, rufous and barred black at its end (the kori's
            // grey-brown)
            let tail = if great { *f.great_bustard_tail } else { back };
            b.taper(v(-0.0042, 0.0088, 0.0), v(-0.0058, 0.0094, 0.0), [0.0026, 0.0013 * g], [0.0022, 0.0012 * g], tail);
            b.taper(v(-0.0056, 0.0094, 0.0), v(-0.0074, 0.01, 0.0), [0.0022, 0.0013 * g], [0.0018 * g, 0.0013 * g], *f.bustard_black);
            // the thick neck, upright to watch or down to the grass; the great bustard male's
            // chestnut at its foot and over his breast; the kori's longer
            let poll = if great { v(0.0052, 0.0136, 0.0) } else { v(0.0054, 0.0148, 0.0) };
            let head = Head::between([poll, v(0.0082, 0.0026, 0.0)], [-0.1, -1.2], 0.0026, h);
            let foot = v(0.003, 0.009, 0.0);
            let bend = v(0.0044, 0.0112, 0.0).lerp(v(0.0062, 0.0074, 0.0), h);
            let top = head.at(0.15, -0.0002, 0.0);
            let chestnut = *f.great_bustard_breast;
            let bands = if great && male { [chestnut, neck_col, neck_col] } else { [neck_col; 3] };
            b.neck(foot, bend, top, [0.0026, 0.003], [0.0018, 0.0019], &bands);
            if great && male {
                b.lump(v(0.003, 0.0088, 0.0), v(0.0042, 0.0099, 0.0), 0.0036, 0.003, chestnut);
            }
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.6, -0.0001, 0.0), [0.0019, 0.0019], [0.0014 * g, 0.0014 * g], neck_col);
            b.spike(head.at(0.55, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [fine * 1.35, fine * 1.25], *f.bustard_bill);
            if great && male && a.coat < 0.5 {
                // his whiskers, out and back from his chin, in the spring and summer
                for side in [1.0, -1.0] {
                    for (back, down, out) in [(0.0034, 0.0012, 0.0016), (0.0026, 0.002, 0.0012)] {
                        let chin = head.at(0.5, -0.0005, 0.0005 * side);
                        b.spike(chin, chin - head.dir * back - Vec3::Y * down + Vec3::Z * (out * side), [fine * 1.2, fine * 1.2], white);
                    }
                }
            }
            if !great {
                // the black crest at the back of its crown, over a white brow
                b.spike(head.at(0.12, 0.0006, 0.0), head.at(-0.55, 0.0003, 0.0), [fine * 1.4, fine * 1.3], *f.bustard_black);
                for side in [1.0, -1.0] {
                    b.lump(head.at(-0.15, 0.0004, 0.0006 * side), head.at(0.6, 0.0003, 0.00055 * side), fine * 1.4, fine * 1.4, white);
                }
            }
        }
        Form::Houbara => {
            // a small bustard, low and sandy, drawn smaller than its drawing and its finest parts
            // as thick as the far view's grain lets them be: sandy buff over a white belly, the
            // black and white ruff down the sides of its neck, and a small crest
            b.s *= HOUBARA;
            let g = 1.0 / HOUBARA;
            let fine = FINE * g;
            let (sand, white, black) = (var(*f.houbara), *f.bustard_white, *f.bustard_black);
            b.bird_legs(v(0.0, 0.0036, 0.0), v(-0.0004, 0.002, 0.0), v(0.0002, -0.0005, 0.0), 0.0009, 0.0016 * step, 0.0013, [0.0014 * g, fine * 1.1], *f.kori_bustard_legs);
            let trunk = Trunk { from: v(-0.0032, 0.0049, 0.0), to: v(0.0024, 0.0051, 0.0), a: [0.0027, 0.0025], b: [0.003, 0.0032] };
            b.trunk(&trunk, sand);
            b.lump(v(-0.002, 0.0039, 0.0), v(0.0018, 0.004, 0.0), 0.0028, 0.0018, white);
            b.taper(v(-0.003, 0.0054, 0.0), v(-0.0048, 0.0059, 0.0), [0.0021, 0.0013 * g], [0.0018, 0.0012 * g], shade(sand, 0.9));
            let head = Head::between([v(0.0038, 0.0084, 0.0), v(0.0056, 0.0016, 0.0)], [-0.1, -1.2], 0.0025, h);
            let foot = v(0.0021, 0.0055, 0.0);
            let bend = v(0.0032, 0.0071, 0.0).lerp(v(0.0042, 0.0042, 0.0), h);
            let top = head.at(0.15, -0.0002, 0.0);
            b.neck(foot, bend, top, [0.0019, 0.0022], [0.0015 * g, 0.0015 * g], &[sand, *f.houbara_neck]);
            // the ruff: a black stripe down each side of the neck, white below it
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let (upper, lower) = (quad(foot, bend, top, 0.75), quad(foot, bend, top, 0.12));
                b.limb(upper + out * 0.00085, lower + out * 0.00115 + Vec3::X * 0.0004, 0.0013 * g, 0.0015 * g, black);
                b.limb(quad(foot, bend, top, 0.5) + out * 0.0009 + Vec3::X * 0.0005, lower + out * 0.0012 + v(0.001, -0.0004, 0.0), 0.0013 * g, 0.0015 * g, white);
            }
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.6, -0.0001, 0.0), [0.0016 * g, 0.0017 * g], [0.0013 * g, 0.0013 * g], *f.houbara_neck);
            b.spike(head.at(0.55, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [fine * 1.2, fine * 1.15], *f.bustard_bill);
            b.spike(head.at(0.25, 0.0006, 0.0), head.at(-0.45, 0.0011, 0.0), [fine * 1.2, fine * 1.2], shade(white, 0.95));
        }
        Form::Rhea | Form::LesserRhea | Form::Emu => {
            // the ratites of the south: tall on long legs, flightless, the neck long and feathered
            // and the head small. The rhea grey-brown, its loose wing plumes a cloak over its body,
            // black at the foot of its neck; the lesser rhea smaller and brown, spotted white; the
            // emu tall, its rounded body shaggy with drooping dark feathers parted along its back,
            // its throat bare and blue-grey
            let (big, body) = match a.form {
                Form::Rhea => (RHEA, var(*f.rhea)),
                Form::LesserRhea => (RHEA * LESSER_RHEA, var(*f.lesser_rhea)),
                _ => (RHEA * EMU, var(*f.emu)),
            };
            b.s *= big;
            // drawn smaller than the drawing, their finest parts kept as thick as the far view's
            // grain lets them be
            let g = 1.0 / big.min(1.0);
            let fine = FINE * g;
            let emu = a.form == Form::Emu;
            let legs = if emu { *f.emu_legs } else { *f.rhea_legs };
            // the long legs, the heel back and three toes forward (drawn as one); the emu's
            // thick
            let thigh = if emu { 0.0026 } else { 0.0022 };
            b.bird_legs(v(0.0004, 0.0094, 0.0), v(-0.0012, 0.0048, 0.0), v(0.0004, -0.0008, 0.0), 0.0016, 0.0034 * step, 0.002, [thigh, fine * 1.4], legs);
            // the body, and over it the cloak: the rhea's wing plumes hanging down its sides, the
            // emu's shaggy skirt, lower behind
            let trunk = Trunk { from: v(-0.0058, 0.0118, 0.0), to: v(0.0046, 0.0126, 0.0), a: [0.0052, 0.0056], b: [0.0050, 0.0062] };
            b.trunk(&trunk, body);
            let cloak = shade(body, if emu { 0.9 } else { 1.06 });
            b.taper(v(-0.0062, 0.0112, 0.0), v(0.003, 0.0114, 0.0), [0.006, 0.0058], [0.0056, 0.0052], cloak);
            b.lump(v(-0.006, 0.0106, 0.0), v(-0.0076, 0.0097, 0.0), 0.0046, 0.0044, cloak);
            if emu {
                // the parting down its back, the feathers falling either way from it
                b.mark(trunk.back(patch([0.05, 0.95], [-0.22, 0.22])), shade(body, 0.72));
            }
            if a.form == Form::LesserRhea {
                // the white tips of its feathers, spotting its back and its cloak
                let spot = *f.lesser_rhea_spots;
                for side in [1.0, -1.0] {
                    for (t, u) in [(0.04, 0.15), (0.28, -0.6), (0.52, 0.1), (0.76, -0.5)] {
                        b.mark(trunk.side(side, patch([t, t + 0.22], [u, u + 0.8])), spot);
                    }
                }
                for (t, s) in [(0.16, -0.75), (0.45, -0.05), (0.74, -0.6)] {
                    b.mark(trunk.back(patch([t, t + 0.22], [s, s + 0.8])), spot);
                }
            }
            // the long neck, upright to watch or down to graze, and the small head
            let head = Head::between([v(0.0084, 0.0236, 0.0), v(0.0122, 0.003, 0.0)], [-0.1, -1.25], 0.0034, h);
            let foot = v(0.0044, 0.0138, 0.0);
            let bend = v(0.0068, 0.0178, 0.0).lerp(v(0.0098, 0.0112, 0.0), h);
            let top = head.at(0.15, -0.0002, 0.0);
            let (neck, head_col) = match a.form {
                Form::Rhea => ([*f.rhea_black, *f.rhea_neck, *f.rhea_neck], *f.rhea_neck),
                Form::LesserRhea => ([body, *f.lesser_rhea_neck, *f.lesser_rhea_neck], *f.lesser_rhea_neck),
                _ => ([shade(body, 0.85), *f.emu_neck, *f.emu_neck], *f.emu_neck),
            };
            b.neck(foot, bend, top, [0.0024, 0.0028], [0.0016 * g, 0.0017 * g], &neck);
            if emu {
                // the bare blue-grey skin of its throat, down the front of its upper neck
                let (hi, lo) = (quad(foot, bend, top, 0.92), quad(foot, bend, top, 0.5));
                let d = top - bend;
                let fore = Vec3::new(d.y, -d.x, 0.0).normalize_or_zero() * 0.0006;
                b.limb(hi + fore, lo + fore * 1.2, 0.0013, 0.0013, *f.emu_throat);
            }
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.55, -0.0001, 0.0), [0.0021, 0.0022], [0.0018 * g, 0.0017 * g], head_col);
            b.spike(head.at(0.5, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [0.0017 * g, fine * 1.4], shade(head_col, 0.8));
        }
        Form::Turkey => {
            // the wild turkey: the tom dark bronze, his wings barred white, his tail tipped
            // chestnut, a black beard on his breast and his bare head blue and red over a red
            // wattle; strutting, his tail spread in a fan and his head drawn back; the hen smaller,
            // brown, her head grey-blue
            let tom = a.male && a.size >= YOUNG;
            if tom {
                b.s *= TOM;
            }
            let body = var(if tom { *f.turkey } else { *f.turkey_hen });
            let tip = *f.turkey_tip;
            let strut = tom && step == 0.0 && h < 0.5;
            b.bird_legs(v(0.0, 0.0052, 0.0), v(-0.0004, 0.0028, 0.0), v(0.0002, -0.0006, 0.0), 0.0012, 0.0022 * step, 0.0015, [0.0018, FINE * 1.3], *f.turkey_legs);
            let trunk = Trunk { from: v(-0.0042, 0.0072, 0.0), to: v(0.0032, 0.0074, 0.0), a: [0.0040, 0.0036], b: [0.0042, 0.0044] };
            b.trunk(&trunk, body);
            // the bronze edges of its feathers in bands over its back, and its wings' primaries
            // barred white
            for t in [0.2, 0.5] {
                b.mark(trunk.back(patch([t, t + 0.16], [-0.85, 0.85])), shade(tip, 0.8));
            }
            for side in [1.0, -1.0] {
                b.mark(trunk.side(side, patch([0.04, 0.42], [-0.5, 0.25])), *f.turkey_wing);
                for t in [0.05, 0.27] {
                    b.mark(trunk.side(side, patch([t, t + 0.18], [-0.5, 0.3])), *f.turkey_bar);
                }
            }
            if strut {
                // the fan, upright behind him: a half wheel of tail feathers, dark and banded,
                // tipped chestnut
                let hub = v(-0.0044, 0.0086, 0.0);
                let (r1, r2) = (0.0042, 0.0054);
                let n = 7;
                for k in 0..n {
                    let ang = |k: f32| -1.45 + 2.9 * k / n as f32;
                    let ray = |a: f32, r: f32| hub + v(-0.0006 * r / r2, a.cos() * r, a.sin() * r);
                    let (a0, a1) = (ang(k as f32), ang(k as f32 + 1.0));
                    b.tri(hub, ray(a0, r1), ray(a1, r1), shade(body, 0.95));
                    b.tri(ray(a0, r1), ray(a0, r2), ray(a1, r2), tip);
                    b.tri(ray(a0, r1), ray(a1, r2), ray(a1, r1), tip);
                }
            } else {
                // the tail folded, low behind
                b.taper(v(-0.004, 0.0078, 0.0), v(-0.0066, 0.0066, 0.0), [0.003, 0.0014], [0.0026, 0.0012], body);
                b.taper(v(-0.0062, 0.0068, 0.0), v(-0.008, 0.0059, 0.0), [0.0026, 0.0013], [0.0024, 0.0013], tip);
            }
            // the neck and the bare head: drawn back over his breast as he struts, up to watch or
            // down to peck
            let poll = if strut { v(0.0034, 0.0108, 0.0) } else { v(0.005, 0.0122, 0.0) };
            let head = Head::between([poll, v(0.0068, 0.0018, 0.0)], [-0.25, -1.3], 0.0024, h);
            let foot = v(0.003, 0.008, 0.0);
            let bend = v(0.0044, 0.0098, 0.0).lerp(v(0.0058, 0.0066, 0.0), h);
            let top = head.at(0.1, -0.0002, 0.0);
            let skin = if tom { *f.turkey_head } else { *f.turkey_hen_head };
            b.neck(foot, bend, top, [0.0022, 0.0026], [0.0015, 0.0015], &[body, skin]);
            b.taper(head.at(-0.15, 0.0, 0.0), head.at(0.65, -0.0001, 0.0), [0.0016, 0.0017], [0.0013, 0.0013], skin);
            b.spike(head.at(0.6, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [FINE * 1.3, FINE * 1.2], *f.turkey_bill);
            if tom {
                // his red wattle at the throat, the snood hanging over his bill, and his black
                // beard out from his breast
                let red = *f.turkey_red;
                let throat = head.at(0.45, -0.0007, 0.0);
                b.lump(throat, throat + v(0.0003, -0.0018, 0.0), 0.0013, 0.0013, red);
                let brow = head.at(0.55, 0.0005, 0.0);
                b.spike(brow, brow + head.dir * 0.0006 - Vec3::Y * 0.0018, [FINE * 1.2, FINE * 1.2], red);
                b.spike(v(0.0046, 0.0082, 0.0), v(0.0058, 0.0058, 0.0), [FINE * 1.3, FINE * 1.3], *f.turkey_beard);
            }
        }
        Form::Pheasant | Form::Peafowl | Form::Junglefowl => {
            // the fowl: a plump body on short legs, a small head and a short neck, each with the
            // tail it is known by; their cocks drawn apart. The pheasant cock copper, his head
            // green over a white collar, a red face and ear tufts, his long tail barred; the
            // peacock blue at his neck and breast under a fan of a crest, his wings chestnut and
            // his long train trailing behind him, its eyes dark blue; the junglefowl cock's
            // hackles golden-orange, his back dark red, his breast black and his tail arching in
            // black-green sickles, his comb and wattles red. Their hens brown, their tails shorter
            let cock = a.male && a.size >= YOUNG;
            let form = a.form;
            let (body, breast, neck_col, head_col, legs) = match (form, cock) {
                (Form::Pheasant, true) => (var(*f.pheasant), *f.pheasant, *f.pheasant_green, *f.pheasant_green, *f.fowl_legs),
                (Form::Pheasant, false) => {
                    let hen = var(*f.pheasant_hen);
                    (hen, shade(hen, 1.08), hen, shade(hen, 1.05), *f.fowl_legs)
                }
                (Form::Peafowl, true) => (var(*f.peacock_back), *f.peacock_blue, *f.peacock_blue, *f.peacock_blue, *f.peafowl_legs),
                (Form::Peafowl, false) => {
                    let hen = var(*f.peahen);
                    (hen, *f.peahen_green, *f.peahen_green, hen, *f.peafowl_legs)
                }
                (_, true) => (var(*f.junglefowl), *f.junglefowl_black, *f.junglefowl_hackles, *f.junglefowl_hackles, *f.fowl_legs),
                (_, false) => {
                    let hen = var(*f.junglefowl_hen);
                    (hen, shade(hen, 1.06), *f.junglefowl_hen_neck, *f.junglefowl_hen_neck, *f.fowl_legs)
                }
            };
            let big = match (form, cock) {
                (Form::Peafowl, true) => PEACOCK,
                (_, true) => FOWL_COCK,
                _ => 1.0,
            };
            // each kind at its own size against the drawing, the pheasant and the junglefowl
            // smaller and the peafowl larger; drawn smaller, their finest parts kept as thick as
            // the far view's grain lets them be
            let k = match form {
                Form::Pheasant => PHEASANT,
                Form::Peafowl => PEAFOWL,
                _ => JUNGLEFOWL,
            };
            b.s *= big * k;
            let g = 1.0 / (big * k).min(1.0);
            let fine = FINE * g;
            let at = |x: f32, y: f32| v(x, y, 0.0);
            b.bird_legs(at(0.0, 0.0038), at(-0.0003, 0.002), at(0.0002, -0.0005), 0.001, 0.0016 * step, 0.0013, [0.0015 * g, fine * 1.15], legs);
            let trunk = Trunk { from: at(-0.0034, 0.0054), to: at(0.0024, 0.0058), a: [0.003, 0.0028], b: [0.0032, 0.0036] };
            b.trunk(&trunk, body);
            // the breast, under and ahead
            b.lump(at(0.0004, 0.0048), at(0.0026, 0.0054), 0.003, 0.0026, breast);
            match (form, cock) {
                (Form::Pheasant, true) => {
                    // his flanks golden and his rump grey-green
                    for side in [1.0, -1.0] {
                        b.mark(trunk.side(side, patch([0.3, 0.75], [-0.7, 0.2])), *f.pheasant_flank);
                    }
                    b.mark(trunk.back(patch([0.0, 0.3], [-0.9, 0.9])), *f.pheasant_rump);
                }
                (Form::Peafowl, true) => {
                    // his back barred buff and black, and his wings' chestnut primaries
                    for t in [0.45, 0.72] {
                        b.mark(trunk.back(patch([t, t + 0.16], [-0.9, 0.9])), *f.peacock_bar);
                    }
                    for side in [1.0, -1.0] {
                        b.mark(trunk.side(side, patch([0.0, 0.4], [-0.55, 0.3])), *f.peacock_chestnut);
                    }
                }
                (Form::Junglefowl, true) => {
                    // his dark red back and wing, and the orange of his saddle over his rump
                    for side in [1.0, -1.0] {
                        b.mark(trunk.side(side, patch([0.25, 0.8], [-0.3, 0.9])), *f.junglefowl_wing);
                    }
                    b.mark(trunk.back(patch([0.0, 0.42], [-0.9, 0.9])), *f.junglefowl_saddle);
                }
                _ => {
                    // the hens' darker mottling over the back
                    for t in [0.18, 0.52] {
                        b.mark(trunk.back(patch([t, t + 0.2 * g], [-0.7, 0.7])), shade(body, 0.78));
                    }
                }
            }
            // the tails
            match (form, cock) {
                (Form::Pheasant, true) => {
                    // long and pointed, out and a little up behind, barred
                    let tail = Trunk { from: at(-0.0032, 0.0062), to: at(-0.0118, 0.0074), a: [0.0024, 0.0014], b: [0.0014 * g, 0.0013 * g] };
                    b.trunk(&tail, *f.pheasant_tail);
                    for t in [0.12, 0.42, 0.72] {
                        b.mark(tail.back(patch([t, t + 0.13 * g], [-1.0, 1.0])), shade(*f.pheasant_tail, 0.55));
                    }
                }
                (Form::Peafowl, true) => {
                    // the train, long and trailing behind him to the ground, bronze-green, its
                    // eyes in rows toward its end
                    let train = Trunk { from: at(-0.0028, 0.0062), to: at(-0.0168, 0.0007), a: [0.0034, 0.0014], b: [0.0056, 0.0012] };
                    b.trunk(&train, *f.peacock_train);
                    for (t, s) in [(0.42, 0.0), (0.58, -0.45), (0.58, 0.45), (0.74, 0.0), (0.88, -0.5), (0.88, 0.5)] {
                        b.mark(train.back(patch([t, t + 0.09], [s - 0.22, s + 0.22])), *f.peacock_eye);
                    }
                }
                (Form::Junglefowl, true) => {
                    // his sickles: long, black-green, arching up off his rump and falling behind;
                    // and the shorter feathers under them
                    let green = *f.junglefowl_tail;
                    for (z, up, out) in [(0.0005, 0.0062, 0.0074), (-0.0005, 0.0054, 0.0064)] {
                        let (root, peak, end) = (v(-0.003, 0.0066, z), v(-0.0058, 0.0066 + up, z * 1.6), v(-0.0094, 0.0072 + up * 0.15 - out * 0.4, z * 2.0));
                        let n = 3;
                        for i in 0..n {
                            let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                            let (p0, p1) = (quad(root, peak, end, t0), quad(root, peak, end, t1));
                            b.limb(p0, p1 + (p1 - p0).normalize() * 0.0004, fine * 1.2, fine * 1.45, green);
                        }
                    }
                    b.taper(at(-0.003, 0.0062), at(-0.0062, 0.0074), [0.0024, 0.0014 * g], [0.0018 * g, 0.0012 * g], shade(green, 0.9));
                }
                _ => {
                    // a hen's shorter tail, a little raised
                    let len = if form == Form::Pheasant { 0.0062 } else { 0.0042 };
                    b.taper(at(-0.0032, 0.006), at(-0.0032 - len, 0.0068), [0.0022, 0.0013 * g], [0.0016 * g, 0.0012 * g], shade(body, 0.92));
                }
            }
            // the short neck, up to watch or down to peck; the head and the bill
            let head = Head::between([at(0.0036, 0.0088), at(0.0052, 0.0014)], [-0.2, -1.25], 0.0024, h);
            let foot = at(0.0022, 0.0062);
            let bend = at(0.0034, 0.0076).lerp(at(0.0044, 0.0044), h);
            let top = head.at(0.1, -0.0002, 0.0);
            b.neck(foot, bend, top, [0.0021, 0.0024], [0.0015 * g, 0.0015 * g], &[neck_col]);
            b.taper(head.at(-0.25, 0.0, 0.0), head.at(0.7, -0.0001, 0.0), [0.0016 * g, 0.0017 * g], [0.0013 * g, 0.0013 * g], head_col);
            b.spike(head.at(0.55, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [fine * 1.25, fine * 1.15], *f.fowl_bill);
            match (form, cock) {
                (Form::Pheasant, true) => {
                    // the white collar at the foot of his green neck, the red face either side
                    // and the ear tufts up behind
                    b.neck(quad(foot, bend, top, 0.18), quad(foot, bend, top, 0.28), quad(foot, bend, top, 0.38), [0.0024, 0.0026], [0.0023, 0.0025], &[*f.pheasant_collar]);
                    for side in [1.0, -1.0] {
                        b.lump(head.at(-0.1, 0.0, 0.00062 * side), head.at(0.55, -0.0001, 0.00055 * side), fine * 1.4, fine * 1.4, *f.fowl_red);
                        b.spike(head.at(0.0, 0.0005, 0.0005 * side), head.at(-0.55, 0.0012, 0.0008 * side), [fine * 1.15, fine * 1.15], *f.pheasant_green);
                    }
                }
                (Form::Peafowl, _) => {
                    // the crest, a fan of bare shafts tipped with feathers, his blue and her
                    // brown; his white face stripes
                    let tipc = if cock { *f.peacock_blue } else { shade(body, 0.9) };
                    let crown = head.at(0.15, 0.0006, 0.0);
                    for out in [-0.0009, 0.0, 0.0009] {
                        b.spike(crown, crown + head.up * 0.0022 - head.dir * 0.0005 + Vec3::Z * out, [fine * 1.15, fine * 1.15], tipc);
                    }
                    for side in [1.0, -1.0] {
                        b.lump(head.at(0.0, 0.0003, 0.0006 * side), head.at(0.6, 0.0002, 0.00055 * side), fine * 1.4, fine * 1.4, *f.fowl_white);
                    }
                }
                (Form::Junglefowl, true) => {
                    // his red comb, three points along his crown, his red wattles and his white
                    // ear
                    let red = *f.fowl_red;
                    for (along, tall) in [(0.05, 0.0014), (0.3, 0.0018), (0.55, 0.0013)] {
                        let at = head.at(along, 0.0006, 0.0);
                        b.spike(at - head.up * 0.0003, at + head.up * tall - head.dir * 0.0002, [fine * 1.3, fine * 1.15], red);
                    }
                    let chin = head.at(0.5, -0.0007, 0.0);
                    b.lump(chin, chin - Vec3::Y * 0.0014, fine * 1.4, fine * 1.4, red);
                    for side in [1.0, -1.0] {
                        b.lump(head.at(-0.2, -0.0002, 0.00062 * side), head.at(0.5, -0.0003, 0.00058 * side), fine * 1.4, fine * 1.4, *f.fowl_white);
                    }
                }
                (Form::Junglefowl, false) => {
                    // the hen's small comb
                    let at = head.at(0.3, 0.0006, 0.0);
                    b.spike(at - head.up * 0.0003, at + head.up * 0.0011, [fine * 1.3, fine * 1.15], *f.fowl_red);
                }
                _ => {}
            }
        }
        Form::Beaver => {
            let coat = var(*f.beaver);
            let dark = *f.beaver_dark;
            // on its short dark legs (its broad webbed hind feet finer than the far view draws
            // apart from them)
            b.legs([0.0029, -0.0031], 0.0017, 0.0034, -0.0009, 0.0017, 0.0013 * step, dark);
            // the stout body, hunched: low at the shoulders and highest over the hips, and rounded
            // down behind them to its tail
            b.taper(v(-0.0043, 0.0046, 0.0), v(0.0034, 0.0036, 0.0), [0.0058, 0.0053], [0.0046, 0.0038], coat);
            b.lump(v(-0.005, 0.0046, 0.0), v(-0.0014, 0.0053, 0.0), 0.0055, 0.005, coat);
            // the broad blunt head, low on its short thick neck, watching or down to the bank's
            // edge, its muzzle darker; and its small round ears
            let head = Head::between([v(0.0043, 0.0053, 0.0), v(0.0048, 0.0036, 0.0)], [-0.3, -1.0], 0.0041, h);
            b.limb(v(0.0024, 0.0038, 0.0), head.at(0.3, -0.0004, 0.0), 0.0034, 0.0034, coat);
            b.taper(head.at(-0.05, 0.0, 0.0), head.at(0.68, -0.0002, 0.0), [0.0036, 0.0034], [0.0031, 0.0026], coat);
            b.taper(head.at(0.64, -0.0002, 0.0), head.at(1.0, -0.0004, 0.0), [0.0031, 0.0026], [0.0024, 0.002], shade(coat, 0.75));
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.12, 0.0013, 0.0013 * side);
                let toward = (head.up * 0.7 + out * 0.5 - head.dir * 0.3).normalize();
                b.ear(root, (head.dir + out * 0.5).normalize(), toward, [0.0015, 0.0012, 0.0014], dark, shade(coat, 0.85));
            }
            // its tail: a short furred root out of the body, and the broad flat paddle, black and
            // scaly, lying out behind it along the ground, widest at its middle
            let tail = *f.beaver_tail;
            b.limb(v(-0.0058, 0.0034, 0.0), v(-0.0074, 0.0018, 0.0), 0.0022, 0.0017, coat);
            let (root, mid, end) = (v(-0.0072, 0.0014, 0.0), v(-0.0098, 0.0009, 0.0), v(-0.0125, 0.0006, 0.0));
            b.taper(root, mid, [0.0022, 0.0011], [0.0041, 0.0011], tail);
            b.taper(mid, end, [0.0041, 0.0011], [0.0026, 0.0011], tail);
        }
        Form::RingTailedLemur | Form::BrownLemur => {
            let ring = a.form == Form::RingTailedLemur;
            let (coat, pale, dark) = if ring {
                (var(*f.ring_tailed_lemur), *f.ring_tailed_lemur_white, *f.ring_tailed_lemur_black)
            } else {
                (var(*f.brown_lemur), *f.brown_lemur_cheeks, *f.brown_lemur_face)
            };
            // on all fours, its hind legs the longer, so that its rump stands higher than its
            // shoulders; slim, and paler beneath (the ring-tailed lemur white)
            b.legs([0.0024, -0.0026], 0.001, 0.0036, -0.001, 0.0011, 0.0013 * step, shade(coat, 0.9));
            b.taper(v(-0.0034, 0.0052, 0.0), v(0.0028, 0.0047, 0.0), [0.0029, 0.0031], [0.0027, 0.0029], coat);
            b.lump(v(-0.0024, 0.0042, 0.0), v(0.0022, 0.004, 0.0), 0.0024, 0.0013, if ring { pale } else { shade(coat, 1.22) });
            // the head on its short neck, watching or down to forage, and its pointed muzzle
            let head = Head::between([v(0.0034, 0.0066, 0.0), v(0.004, 0.0038, 0.0)], [-0.2, -1.05], 0.0036, h);
            b.limb(v(0.0022, 0.005, 0.0), head.at(0.3, -0.0002, 0.0), 0.002, 0.0022, coat);
            if ring {
                // its crown dark grey over its white face, black about its eyes, and its muzzle
                // black
                b.taper(head.at(-0.08, 0.0002, 0.0), head.at(0.42, 0.0001, 0.0), [0.003, 0.0028], [0.0028, 0.0026], *f.ring_tailed_lemur_crown);
                b.taper(head.at(0.18, -0.0001, 0.0), head.at(0.66, -0.0002, 0.0), [0.0031, 0.0026], [0.0026, 0.0021], pale);
                for side in [1.0, -1.0] {
                    b.lump(head.at(0.3, 0.0001, 0.00105 * side), head.at(0.66, -0.0001, 0.00085 * side), 0.0013, 0.0014, dark);
                }
                b.spike(head.at(0.58, -0.0003, 0.0), head.at(1.0, -0.0005, 0.0), [0.0018, 0.0016], dark);
            } else {
                // its crown brown, its face and its muzzle dark, and the pale ruff of its cheeks
                // either side
                b.taper(head.at(-0.08, 0.0002, 0.0), head.at(0.5, 0.0, 0.0), [0.003, 0.0028], [0.0028, 0.0025], shade(coat, 0.9));
                b.taper(head.at(0.3, -0.0002, 0.0), head.at(0.62, -0.0002, 0.0), [0.0027, 0.0024], [0.0023, 0.002], dark);
                b.spike(head.at(0.55, -0.0003, 0.0), head.at(1.0, -0.0005, 0.0), [0.0019, 0.0017], dark);
                for side in [1.0, -1.0] {
                    b.lump(head.at(0.05, -0.0006, 0.0013 * side), head.at(0.45, -0.0008, 0.0013 * side), 0.0013, 0.0018, pale);
                }
            }
            // its ears: the ring-tailed lemur's pointed and pale, the brown lemur's small and round
            // in its fur
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0012, 0.0011 * side);
                let toward = (Vec3::Y * 0.6 + head.up * 0.2 + out * 0.6 - head.dir * 0.25).normalize();
                let facing = (head.dir * 0.8 + out * 0.5).normalize();
                if ring {
                    b.ear(root, facing, toward, [0.0014, 0.0011, 0.0018], pale, shade(pale, 0.9));
                } else {
                    b.ear(root, facing, toward, [0.0014, 0.0011, 0.0013], shade(coat, 0.8), shade(coat, 0.9));
                }
            }
            if ring {
                // the long tail, up from its rump and on up, its end bending back, ringed black and
                // white (as many as the far view draws: three of each) to its black tip
                let (p0, c, p2) = (v(-0.0034, 0.0056, 0.0), v(-0.006, 0.013, 0.0), v(-0.0082, 0.0142, 0.0));
                b.neck(p0, c, p2, [0.0017, 0.0017], [0.0016, 0.0016], &[coat, pale, dark, pale, dark, pale]);
                let along = (p2 - quad(p0, c, p2, 0.9)).normalize();
                b.taper(p2 - along * 0.0005, p2 + along * 0.0014, [0.0016, 0.0016], [0.0013, 0.0013], dark);
            } else {
                // the long bushy tail, out behind and hanging low, its end turned up a little,
                // darker to its end
                let (p0, c, p2) = (v(-0.0034, 0.0054, 0.0), v(-0.0076, 0.0026, 0.0), v(-0.0102, 0.0024, 0.0));
                b.neck(p0, c, p2, [0.0018, 0.0018], [0.0021, 0.0021], &[coat, coat, shade(coat, 0.85), shade(coat, 0.72)]);
                let along = (p2 - quad(p0, c, p2, 0.9)).normalize();
                b.taper(p2 - along * 0.0005, p2 + v(-0.0011, 0.0005, 0.0), [0.0021, 0.0021], [0.0015, 0.0015], shade(coat, 0.66));
            }
        }
        Form::Huemul => {
            let young = a.size < YOUNG;
            let coat = var(mix(*f.huemul, *f.huemul_winter, a.coat));
            let (dark, white) = (*f.huemul_mark, *f.huemul_white);
            // stocky, its body deep on legs shorter for its size than the other deer's
            b.legs([0.0062, -0.0064], 0.0023, 0.0097, -0.0012, 0.002, 0.0025 * step, shade(coat, 0.8));
            b.taper(v(-0.0086, 0.0117, 0.0), v(0.0072, 0.0121, 0.0), [0.0062, 0.0066], [0.0064, 0.0072], coat);
            // its short tail, dark above and white beneath
            b.lump(v(-0.0098, 0.0117, 0.0), v(-0.0078, 0.0121, 0.0), 0.003, 0.0024, white);
            b.taper(v(-0.0088, 0.0137, 0.0), v(-0.0104, 0.0119, 0.0), [0.0024, 0.0018], [0.0022, 0.0018], shade(coat, 0.75));
            // the head on its thick neck, up to watch or down to browse, its muzzle black and the
            // white of its throat under it
            let head = Head::between([v(0.0106, 0.0198, 0.0), v(0.0122, 0.0068, 0.0)], [-0.6, -1.4], 0.006, h);
            b.limb(v(0.0058, 0.0131, 0.0), head.at(0.4, 0.0, 0.0), 0.0032, 0.0038, coat);
            b.taper(head.at(-0.1, 0.0, 0.0), head.at(1.0, -0.0004, 0.0), [0.0035, 0.004], [0.0025, 0.0026], shade(coat, 1.04));
            b.taper(head.at(0.7, -0.0003, 0.0), head.at(1.0, -0.0004, 0.0), [0.0028, 0.003], [0.0026, 0.0027], dark);
            b.lump(head.at(0.04, -0.0018, 0.0), head.at(0.4, -0.0019, 0.0), 0.0026, 0.0022, white);
            if !young {
                // the black of its muzzle running up its face to between its eyes, and forking out
                // over them in a Y (a fawn's finer than the far view draws at its size)
                b.lump(head.at(0.38, 0.0016, 0.0), head.at(0.78, 0.0012, 0.0), 0.0014, 0.0012, dark);
                for side in [1.0, -1.0] {
                    b.spike(head.at(0.42, 0.0017, 0.0), head.at(0.22, 0.0019, 0.0014 * side), [0.0012, 0.0011], dark);
                }
            }
            // its large ears, out to the sides and up, pale inside
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.08, 0.0008, 0.0012 * side);
                let toward = (Vec3::Y * 0.55 + head.up * 0.25 + out * 0.75 - head.dir * 0.15).normalize();
                b.ear(root, (head.dir + out * 0.4).normalize(), toward, [0.0026, 0.0015, 0.0044], white, shade(coat, 0.9));
            }
            if a.male {
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    // each a short beam up, a little back and out from the top of the head,
                    // forking once: a tine forward, and the beam on, up and back
                    let out = Vec3::Z * side;
                    let root = head.at(0.2, 0.001, 0.0008 * side);
                    let fork = root + head.up * 0.0026 + out * 0.0011 - head.dir * 0.0008;
                    b.limb(root - head.up * 0.0006, fork, 0.0012, 0.0012, horn);
                    b.spike(fork, fork + head.up * 0.002 + head.dir * 0.0018 + out * 0.0003, [0.0011, 0.0011], horn);
                    b.spike(fork, fork + head.up * 0.0028 - head.dir * 0.0012 + out * 0.0007, [0.0011, 0.0011], horn);
                }
            }
        }
        Form::Pudu => {
            let young = a.size < YOUNG;
            let coat = var(*f.pudu);
            // small and round on its short legs, its back arched over its rump
            b.legs([0.0031, -0.0033], 0.0013, 0.0052, -0.001, 0.0013, 0.0015 * step, shade(coat, 0.75));
            b.taper(v(-0.0044, 0.0064, 0.0), v(0.0034, 0.006, 0.0), [0.0036, 0.0038], [0.0033, 0.0036], coat);
            b.lump(v(-0.0046, 0.0066, 0.0), v(-0.0018, 0.007, 0.0), 0.0036, 0.0038, coat);
            // the small head on its short neck, watching or down to browse, its muzzle darker (a
            // fawn's face plain, its muzzle too short for the far view to draw at its size), and
            // its small round ears
            let head = Head::between([v(0.0046, 0.0088, 0.0), v(0.0054, 0.0038, 0.0)], [-0.45, -1.3], 0.0032, h);
            b.limb(v(0.0026, 0.0064, 0.0), head.at(0.35, -0.0002, 0.0), 0.0019, 0.0023, coat);
            if young {
                b.taper(head.at(-0.08, 0.0, 0.0), head.at(1.0, -0.0003, 0.0), [0.0023, 0.0025], [0.0019, 0.002], shade(coat, 1.04));
            } else {
                b.taper(head.at(-0.08, 0.0, 0.0), head.at(0.56, -0.0002, 0.0), [0.0023, 0.0025], [0.0019, 0.002], shade(coat, 1.04));
                b.taper(head.at(0.52, -0.0002, 0.0), head.at(1.0, -0.0003, 0.0), [0.0019, 0.002], [0.0016, 0.0017], shade(coat, 0.7));
            }
            for side in [1.0, -1.0] {
                let out = Vec3::Z * side;
                let root = head.at(0.1, 0.0009, 0.0009 * side);
                let toward = (Vec3::Y * 0.55 + head.up * 0.2 + out * 0.65 - head.dir * 0.2).normalize();
                b.ear(root, (head.dir + out * 0.5).normalize(), toward, [0.0016, 0.0013, 0.0016], shade(coat, 1.15), shade(coat, 0.85));
            }
            if a.male {
                // the buck's short spikes, back over his head from between his ears
                let horn = *f.antler;
                for side in [1.0, -1.0] {
                    let root = head.at(0.22, 0.0009, 0.00045 * side);
                    b.spike(root, root + head.up * 0.0016 - head.dir * 0.0013 + Vec3::Z * (0.0002 * side), [0.0011, 0.0011], horn);
                }
            }
        }
    }
}

/// A bird in flight's proportions and colours (`Body::flight`): a goose's or a crane's and a
/// stork's; its body's, its tail's, its wing's coverts', its secondaries' and its hand's colours;
/// its neck's bands from its foot, its head's and its bill's colours, its bill's length against
/// a crane's and its head's length; its legs' colour where they trail behind it (none for a
/// goose's, drawn up); how far its neck is held out against a crane's (the marabou's drawn in);
/// and its finest parts.
struct Wings {
    goose: bool,
    body: Rgba,
    tail: Rgba,
    coverts: Rgba,
    secondaries: Rgba,
    hand: Rgba,
    neck: Vec<Rgba>,
    head: Rgba,
    bill: Rgba,
    bill_len: f32,
    head_len: f32,
    legs: Option<Rgba>,
    neck_len: f32,
    thin: f32,
}

/// The finest part of a bird drawn at its own size: as fine as the far view's grain lets it be at
/// the showcase's smallest grown size (scale.rs), with a little to spare. A bird drawn smaller
/// than its kind's drawing draws its finest parts the thicker for it.
const FINE: f32 = 0.00095;

/// How large the greylag goose is drawn against the barnacle goose: some 75 to 90 cm long against
/// its 58 to 70.
const GREYLAG: f32 = 1.2;

/// How large the Canada goose is drawn against the barnacle goose: some 90 to 110 cm long, the
/// large birds of the lakes and the parks of the north-east, the plains and Britain.
const CANADA_GOOSE: f32 = 1.42;

/// How large the swan goose is drawn against the barnacle goose: some 80 to 95 cm long, much of
/// it its neck, its body no larger than the greylag's.
const SWAN_GOOSE: f32 = 1.18;

/// How large the sandhill crane is drawn against the common crane: some 0.8 to 1.2 m tall against
/// its 1.0 to 1.3.
const SANDHILL: f32 = 0.9;

/// How large the sarus crane is drawn against the common crane: some 1.5 to 1.8 m tall, the
/// tallest bird that flies.
const SARUS: f32 = 1.3;

/// How large the demoiselle crane is drawn against the common crane: some 0.85 to 1.0 m tall, the
/// smallest crane.
const DEMOISELLE: f32 = 0.82;

/// How large the grey crowned crane is drawn against the common crane: some 1.0 m tall, its crown
/// over it.
const CROWNED: f32 = 0.92;

/// How large the red-crowned crane is drawn against the common crane: some 1.5 m tall, the
/// largest of the cranes but the sarus.
const RED_CROWNED: f32 = 1.18;

/// How large the blue crane is drawn against the common crane: some 1.0 to 1.2 m tall, its long
/// tertials trailing behind.
const BLUE_CRANE: f32 = 0.95;

/// How large the wild asses are drawn against the takhi (some 1.3 m at the shoulder): the khulan
/// some 1.25 m, the kiang some 1.4 m, the largest of them.
const KHULAN: f32 = 0.95;
const KIANG: f32 = 1.06;

/// How large the grouse are drawn against the Svalbard ptarmigan (some 35 cm long), each cock's
/// where they are drawn apart: the capercaillie's some 85 cm, the black grouse's 55, the hazel
/// grouse 36, the ruffed grouse 45 and the spruce grouse 40.
const CAPERCAILLIE: f32 = 2.4;
const BLACK_GROUSE: f32 = 1.55;
const HAZEL_GROUSE: f32 = 1.05;
const RUFFED_GROUSE: f32 = 1.28;
const SPRUCE_GROUSE: f32 = 1.13;

/// How large the grouse's hens are drawn against their cocks: the capercaillie's some 60 cm
/// against his 85, the black grouse's 42 against his 55, the spruce grouse's a little smaller.
const CAPERCAILLIE_HEN: f32 = 0.72;
const BLACK_GROUSE_HEN: f32 = 0.78;
const SPRUCE_GROUSE_HEN: f32 = 0.95;

/// How large the marabou is drawn against the white stork: some 1.2 to 1.5 m tall, hunched, against
/// its 1.0 to 1.15.
const MARABOU: f32 = 1.28;

/// How large the jabiru is drawn against the white stork: some 1.2 to 1.4 m tall.
const JABIRU: f32 = 1.15;

/// How large the bustards' females are drawn against their drawing: the great bustard's some 0.75
/// to 0.85 m long, the kori's about as long and taller on its longer legs and neck.
const BUSTARD: f32 = 0.87;

/// How much larger the great bustard's male is drawn than its female: some 0.9 to 1.05 m long
/// against her 0.75 to 0.85, and three or four times her weight.
const GREAT_BUSTARD_MALE: f32 = 1.3;

/// How much larger the kori bustard's male is drawn than its female: some 1.2 m long against her
/// 0.95, and twice her weight or more.
const KORI_MALE: f32 = 1.25;

/// How large the houbara is drawn against its drawing: some 0.55 to 0.65 m long, a small bustard.
const HOUBARA: f32 = 0.8;

/// How large the greater rhea is drawn against its drawing: some 1.3 to 1.5 m tall, about three
/// fifths of the ostrich.
const RHEA: f32 = 0.84;

/// How large the lesser rhea is drawn against the greater: some 0.9 to 1.0 m tall against its 1.3
/// to 1.5.
const LESSER_RHEA: f32 = 0.75;

/// How large the emu is drawn against the greater rhea: some 1.5 to 1.9 m tall.
const EMU: f32 = 1.12;

/// How much larger the turkey's tom is drawn than its hen: some 1.0 to 1.2 m long against her 0.75
/// to 0.95.
const TOM: f32 = 1.25;

/// How much larger the pheasant's and the junglefowl's cocks are drawn than their hens.
const FOWL_COCK: f32 = 1.1;

/// How large the pheasant is drawn against the fowl's drawing: the cock some 0.6 to 0.9 m long with
/// his tail, the hen some 0.5 to 0.6.
const PHEASANT: f32 = 0.72;

/// How large the red junglefowl is drawn against the fowl's drawing: the cock some 0.65 to 0.75 m
/// long with his sickles, the hen some 0.4 to 0.45.
const JUNGLEFOWL: f32 = 0.66;

/// How large the peafowl is drawn against the fowl's drawing: the peacock some 1.0 to 1.2 m long
/// without his train and some 2 m with it, the peahen some 0.9.
const PEAFOWL: f32 = 1.1;

/// How much larger the peacock is drawn than the peahen.
const PEACOCK: f32 = 1.1;

/// How much larger the mountain hare is drawn than the Cape hare: some 50 to 65 cm long and 2 to
/// 5 kg, against its 40 to 55 cm and 1.5 to 3.5 kg.
const MOUNTAIN_HARE: f32 = 1.11;

/// How large the snowshoe hare is drawn against the Cape hare: some 40 to 50 cm long and 1 to 2
/// kg, a little the smaller, drawn as near its size as the far view's grain lets the Cape hare's
/// finest part be.
const SNOWSHOE_HARE: f32 = 0.98;

/// How much longer the snowshoe hare's hind feet are drawn than the Cape hare's, heel to toe:
/// some 12 to 15 cm against its 10 to 12, on a smaller hare.
const SNOWSHOE_FEET: f32 = 1.3;

/// How much larger the grey wolf is drawn than the golden wolf: some 0.65 to 0.85 m at the
/// shoulder against its 0.4 to 0.5, the smaller drawn the nearer their size, as all are.
const WOLF: f32 = 1.3;

/// How much larger the brown bear is drawn than its frame, the sloth bear's size: some 0.9 to
/// 1.5 m at the shoulder on all fours, against the sloth bear's 0.6 to 0.9.
const BROWN_BEAR: f32 = 1.3;

/// How much larger the American black bear is drawn than its frame: some 0.7 to 1 m at the
/// shoulder.
const BLACK_BEAR: f32 = 1.06;

/// How large the puma is drawn against its frame, the lioness's: some 0.6 to 0.9 m at the
/// shoulder against her 1 to 1.1, the smaller drawn the nearer her size, and taller than the
/// lynx.
const PUMA: f32 = 0.84;

/// How much larger a red deer's stag is drawn than a hind.
const RED_STAG: f32 = 1.08;

/// How much larger the maral is drawn than the Iberian red deer.
const MARAL: f32 = 1.22;

/// How much larger a gaur's bull is drawn than a cow.
const GAUR_BULL: f32 = 1.12;

/// How much larger a bison's or a wisent's bull is drawn than a cow.
const BISON_BULL: f32 = 1.15;

/// How much larger a musk ox's bull is drawn than a cow.
const MUSK_OX_BULL: f32 = 1.1;

/// How much smaller the vicuña is drawn than the guanaco.
const VICUNA: f32 = 0.84;

/// How much larger the sambar is drawn than the Iberian red deer: as the maral, a hind standing
/// some 1.1 to 1.2 m at the shoulder.
const SAMBAR: f32 = MARAL;

/// The point a share `t` of the way along a curve from `p0` to `p2` that bends toward `c` (a
/// quadratic Bézier's): a tail's, an antler's or a horn's line.
fn quad(p0: Vec3, c: Vec3, p2: Vec3, t: f32) -> Vec3 {
    p0 * (1.0 - t) * (1.0 - t) + c * (2.0 * t * (1.0 - t)) + p2 * (t * t)
}

/// How far a mark stands out from the side it is on (`Trunk::side`): enough that the two are never
/// drawn as one.
const LIFT: f32 = 0.00008;

/// A body's trunk, a closed block that narrows or widens from one end to the other (`Body::taper`),
/// kept so that marks can be put on its sides and its back (`Body::mark`): the chital's spots, the
/// tiger's stripes, a piglet's.
#[derive(Clone, Copy)]
struct Trunk {
    from: Vec3,
    to: Vec3,
    /// `[across, deep]` at `from` and at `to`
    a: [f32; 2],
    b: [f32; 2],
}

impl Trunk {
    /// Its middle `t` along it (0 its `from` end, 1 its `to`), and its `[across, deep]` there.
    fn at(&self, t: f32) -> (Vec3, [f32; 2]) {
        (self.from.lerp(self.to, t), [0, 1].map(|i| self.a[i] + (self.b[i] - self.a[i]) * t))
    }

    /// A patch on its side `side` (1 or -1, across), its corners each `(t, u)`: `t` along it and
    /// `u` up its side (-1 its lower edge, 1 its upper); a hair out from it, and the way it faces.
    fn side(&self, side: f32, corners: [(f32, f32); 4]) -> ([Vec3; 4], Vec3) {
        let (across, up) = frame(self.to - self.from);
        let out = across * side;
        (
            corners.map(|(t, u)| {
                let (c, [w, h]) = self.at(t);
                c + out * (w * 0.5 + LIFT) + up * (u * h * 0.5)
            }),
            out,
        )
    }

    /// A patch on its back, its corners each `(t, s)`: `t` along it and `s` across it (-1 to 1);
    /// a hair over it, and the way it faces.
    fn back(&self, corners: [(f32, f32); 4]) -> ([Vec3; 4], Vec3) {
        let (across, up) = frame(self.to - self.from);
        (
            corners.map(|(t, s)| {
                let (c, [w, h]) = self.at(t);
                c + across * (s * w * 0.5) + up * (h * 0.5 + LIFT)
            }),
            up,
        )
    }
}

/// The corners of a patch from `t[0]` to `t[1]` along a trunk and `u[0]` to `u[1]` over it
/// (`Trunk::side`, `Trunk::back`).
fn patch([t0, t1]: [f32; 2], [u0, u1]: [f32; 2]) -> [(f32, f32); 4] {
    [(t0, u0), (t1, u0), (t1, u1), (t0, u1)]
}

/// An animal's head: where it joins the neck at the top (the poll), the way its muzzle points
/// and the way the top of its head faces, both upright across the animal, and how long it is.
struct Head {
    poll: Vec3,
    dir: Vec3,
    up: Vec3,
    len: f32,
}

impl Head {
    /// The head held between its watching pose and its grazing one (`h` 0 to 1): each a poll and
    /// the angle its muzzle points below the level (radians, down negative).
    fn between(poll: [Vec3; 2], angle: [f32; 2], len: f32, h: f32) -> Head {
        let a = angle[0] + (angle[1] - angle[0]) * h;
        Head { poll: poll[0].lerp(poll[1], h), dir: Vec3::new(a.cos(), a.sin(), 0.0), up: Vec3::new(-a.sin(), a.cos(), 0.0), len }
    }

    /// A point of the head: `along` its length (0 the poll, 1 the muzzle's tip), `up` above its
    /// line and `across` to the side.
    fn at(&self, along: f32, up: f32, across: f32) -> Vec3 {
        self.poll + self.dir * (along * self.len) + self.up * up + Vec3::Z * across
    }
}

/// A kangaroo's or a wallaby's pose, in its own frame at the grey doe's size (the wallaby's drawn
/// smaller): its hips, its shoulders, its head's poll and the angle its muzzle points below the
/// level, its fore paws, its hind legs' knees, heels and toes (the near side's; the far side's
/// beside them), and its tail's root, middle and tip.
struct Roo {
    hip: Vec3,
    shoulder: Vec3,
    poll: Vec3,
    angle: f32,
    paw: Vec3,
    knee: Vec3,
    heel: Vec3,
    toe: Vec3,
    tail: [Vec3; 3],
}

/// Sitting up on its haunches and its long hind feet to watch (`h` 0), its tail along the ground
/// behind; bent forward onto its arms to graze (`h` 1), its hips high; or, `step` not 0, in a hop
/// (`Animal::stride`): its body leaning forward, its tail straight out behind as a balance, its
/// arms held in, the whole of it in the air at ±0.55; a wallaby hops lower, its head down.
fn roo(h: f32, step: f32, low: bool) -> Roo {
    let v = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    if step != 0.0 {
        let t = (step + 1.0) * 0.5;
        let up = Vec3::Y * if step.abs() < 0.9 { 0.0016 } else { 0.0 };
        let legs = |a: Vec3, b: Vec3| a.lerp(b, t) + up;
        let (poll, angle) = if low { (v(0.0044, 0.0106), -0.5) } else { (v(0.004, 0.0118), -0.2) };
        return Roo {
            hip: v(-0.0016, 0.0064) + up,
            shoulder: v(0.0032, 0.0102) + up,
            poll: poll + up,
            angle,
            paw: v(0.0054, 0.0074) + up,
            knee: legs(v(-0.0002, 0.004), v(0.0024, 0.0048)),
            heel: legs(v(-0.004, 0.0022), v(-0.0004, 0.0012)),
            toe: legs(v(-0.0072, 0.0002), v(0.0036, 0.0002)),
            tail: [v(-0.0026, 0.006) + up, v(-0.0078, 0.005) + up, v(-0.0134, 0.0034) + up],
        };
    }
    let mix = |a: Vec3, b: Vec3| a.lerp(b, h);
    Roo {
        hip: mix(v(-0.0012, 0.0052), v(-0.0014, 0.0062)),
        shoulder: mix(v(0.0008, 0.0112), v(0.0046, 0.005)),
        poll: mix(v(0.0014, 0.0128), v(0.0062, 0.004)),
        angle: -0.2 - 1.05 * h,
        paw: mix(v(0.0026, 0.0072), v(0.0058, 0.0)),
        knee: v(0.0018, 0.0038),
        heel: v(-0.0022, 0.0007),
        toe: v(0.002, 0.0002),
        tail: [v(-0.0028, 0.0046), v(-0.0076, 0.0012), v(-0.013, 0.0004)],
    }
}

/// An animal's body, built in its own frame (+x ahead, +y up) and set on its site.
struct Body<'a> {
    m: &'a mut MeshBuf,
    at: Vec3,
    q: Quat,
    s: f32,
}

impl Body<'_> {
    fn put(&self, p: Vec3) -> Vec3 {
        self.at + self.q * (p * self.s)
    }

    /// The four legs, from inside the body (`top`) to a little under the ground (`foot`), fore and
    /// hind at `x`, `track` out to each side; the near fore and the far hind `swing` forward at the
    /// foot, the others as far back.
    #[allow(clippy::too_many_arguments)]
    fn legs(&mut self, x: [f32; 2], track: f32, top: f32, foot: f32, w: f32, swing: f32, col: Rgba) {
        for (lx, z, sign) in [(x[0], track, 1.0), (x[0], -track, -1.0), (x[1], track, -1.0), (x[1], -track, 1.0)] {
            self.limb(Vec3::new(lx, top, z), Vec3::new(lx + swing * sign, foot, z), w, w, col);
        }
    }

    /// The four legs as `legs` draws them, each in bands of one length from its top to its foot,
    /// coloured in turn: a zebra's, striped to the hooves; a giraffe's, patched above its knees
    /// and pale below.
    #[allow(clippy::too_many_arguments)]
    fn legs_banded(&mut self, x: [f32; 2], track: f32, top: f32, foot: f32, w: f32, swing: f32, bands: &[Rgba]) {
        let n = bands.len() as f32;
        for (lx, z, sign) in [(x[0], track, 1.0), (x[0], -track, -1.0), (x[1], track, -1.0), (x[1], -track, 1.0)] {
            let (from, to) = (Vec3::new(lx, top, z), Vec3::new(lx + swing * sign, foot, z));
            for (k, &col) in bands.iter().enumerate() {
                self.limb(from.lerp(to, k as f32 / n), from.lerp(to, (k + 1) as f32 / n), w, w, col);
            }
        }
    }

    /// A bird's two legs, the near one forward in a step (`swing`): each from its hip in the body
    /// down to its heel, which bends back as a bird's does, and on to its foot a little under the
    /// ground, `apart` out to each side, `[thigh, shank]` across; and its toes forward along the
    /// ground from the foot, `toe` long (drawn as one, the three of them finer than the far view
    /// draws apart).
    #[allow(clippy::too_many_arguments)]
    fn bird_legs(&mut self, hip: Vec3, heel: Vec3, foot: Vec3, apart: f32, swing: f32, toe: f32, [thigh, shank]: [f32; 2], col: Rgba) {
        for (z, sign) in [(apart, 1.0), (-apart, -1.0)] {
            let s = swing * sign;
            let out = Vec3::Z * z;
            let (hip, heel, foot) = (hip + out, heel + out * 1.1 + Vec3::X * (s * 0.5), foot + out * 1.15 + Vec3::X * s);
            self.block(hip, heel, [thigh, thigh], [shank * 1.3, shank * 1.3], col, false);
            self.limb(heel + (hip - heel).normalize_or_zero() * shank * 0.5, foot, shank, shank, shade(col, 0.92));
            let ground = Vec3::new(foot.x, 0.0004, foot.z);
            self.spike(ground - Vec3::X * (toe * 0.3), ground + Vec3::X * toe, [shank * 1.3, shank], shade(col, 0.88));
        }
    }

    /// A goose's body, the barnacle goose's and, at their own sizes (`s`), the greylag's, the
    /// Canada goose's and the swan goose's: its two legs, the near one forward in a step; the body
    /// level, its back's colour, with its folded wing darker along its side where it is drawn
    /// (`wing`); pale beneath, white under the tail, and the short tail (none on a gosling's).
    fn goose_body(&mut self, step: f32, young: bool, [legs, back, beneath, white, tail]: [Rgba; 5], wing: Option<Rgba>) {
        let v = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        for (z, sign) in [(0.0007, 1.0), (-0.0007, -1.0)] {
            self.limb(v(0.0, 0.0026, z), v(0.0002 + 0.001 * step * sign, -0.0006, z * 1.2), 0.0013, 0.0013, legs);
        }
        let trunk = Trunk { from: v(-0.0031, 0.0033, 0.0), to: v(0.002, 0.0032, 0.0), a: [0.0022, 0.0018], b: [0.0023, 0.0023] };
        self.trunk(&trunk, back);
        if let Some(wing) = wing {
            for side in [1.0, -1.0] {
                self.mark(trunk.side(side, patch([0.06, 0.7], [-0.2, 0.85])), wing);
            }
        }
        self.lump(v(-0.0024, 0.0023, 0.0), v(0.0012, 0.0023, 0.0), 0.0021, 0.0014, beneath);
        self.lump(v(-0.004, 0.003, 0.0), v(-0.0025, 0.0029, 0.0), 0.0017, 0.0017, white);
        if !young {
            self.taper(v(-0.003, 0.0038, 0.0), v(-0.0047, 0.004, 0.0), [0.0016, 0.0013], [0.0014, 0.0013], tail);
        }
    }

    /// A bird in flight (`Animal::flying`), its wings `beat` of the way through their beat (-1 at
    /// the bottom of the downstroke, 0 level, 1 raised): its body level at its height standing,
    /// its tail behind; its neck held straight out before it in its bands of colour, the head and
    /// the bill at its end; its legs trailing behind its tail, where they are drawn (the cranes'
    /// and the storks'); and its wings spread out to each side, broad, each in three parts, the
    /// inner wing's coverts along its leading edge and its secondaries along its trailing edge,
    /// and the hand, the primaries, swept back a little to its tip, raised or lowered with the
    /// beat, the hand the more. A goose's the same at a goose's size and height, its wings
    /// narrower and longer for its size, as a crane's against its own.
    fn flight(&mut self, w: &Wings, beat: f32) {
        let k = if w.goose { 0.64 } else { 1.0 };
        let y0 = if w.goose { 0.0034 } else { 0.0102 };
        let v = |x: f32, y: f32, z: f32| Vec3::new(x * k, y0 + y * k, z * k);
        // (a goose's wings and tail the thicker for its size, as fine as the far view's grain lets
        // them be on the barnacle goose, the smallest)
        let thick = w.thin * if w.goose { 1.45 } else { 1.3 };
        // the body and the tail
        let trunk = Trunk { from: v(-0.0044, 0.0, 0.0), to: v(0.0034, 0.0002, 0.0), a: [0.003 * k, 0.0028 * k], b: [0.0032 * k, 0.0034 * k] };
        self.trunk(&trunk, w.body);
        self.taper(v(-0.0042, 0.0001, 0.0), v(-0.0066, -0.0001, 0.0), [0.0028 * k, (0.0014 * k).max(thick * 1.1)], [0.0022 * k, thick * 1.1], w.tail);
        // the neck straight out, a little down, and the head and the bill on it
        let reach = 0.0084 * w.neck_len;
        let (foot, top) = (v(0.0028, 0.0004, 0.0), v(0.0028 + reach, 0.0001, 0.0));
        self.neck(foot, foot.lerp(top, 0.5) + Vec3::Y * 0.0002 * k, top, [0.0019 * k, 0.0022 * k], [(0.0014 * k).max(thick), (0.0015 * k).max(thick)], &w.neck);
        let a = -0.08f32;
        let head = Head { poll: top, dir: Vec3::new(a.cos(), a.sin(), 0.0), up: Vec3::new(-a.sin(), a.cos(), 0.0), len: w.head_len };
        let skull = (0.0015 / head.len).min(0.6);
        self.taper(head.at(-0.15, 0.0, 0.0), head.at(skull, -0.0001, 0.0), [0.0016, 0.0017], [thick * 1.1, thick * 1.1], w.head);
        self.spike(head.at(skull - 0.04, -0.0002, 0.0), head.at(skull + (1.0 - skull) * w.bill_len.min(1.6), -0.0003, 0.0), [thick, thick], w.bill);
        // the legs trailing behind the tail
        if let Some(legs) = w.legs {
            for side in [1.0, -1.0] {
                self.limb(v(-0.0034, -0.0008, 0.0005 * side), v(-0.0118, -0.0011, 0.0004 * side), thick, thick, legs);
            }
        }
        // the wings: the inner wing from the shoulder to the wrist, its coverts before and its
        // secondaries behind, and the hand from the wrist to the tip, swept back
        let (rise, flex) = (0.42 * beat.clamp(-1.0, 1.0), 0.28 * beat.clamp(-1.0, 1.0));
        let (wrist, tip) = if w.goose { (0.0075, 0.0158) } else { (0.0078, 0.0165) };
        let (inner, outer) = if w.goose { ([0.0048, 0.0044], [0.0044, 0.0022]) } else { ([0.0056, 0.005], [0.005, 0.0021]) };
        for side in [1.0, -1.0] {
            let out = |d: f32, angle: f32| Vec3::new(0.0, d * angle.sin(), side * d * angle.cos());
            let shoulder = v(0.0008, 0.0009, 0.0015 * side);
            let elbow = shoulder + out(wrist - 0.0015, rise) * k;
            let hand_tip = elbow + (out(tip - wrist, rise + flex) - Vec3::X * 0.0014) * k;
            let lead = 0.0022 * k;
            let front = |c: f32| Vec3::X * (lead - 0.275 * c * k);
            let back = |c: f32| Vec3::X * (lead - 0.775 * c * k);
            self.taper(shoulder + front(inner[0]), elbow + front(inner[1]), [0.55 * inner[0] * k, thick], [0.55 * inner[1] * k, thick], w.coverts);
            self.taper(shoulder + back(inner[0]), elbow + back(inner[1]), [0.45 * inner[0] * k, thick], [0.45 * inner[1] * k, thick], w.secondaries);
            let mid = Vec3::X * (lead - 0.5 * outer[0] * k);
            self.taper(elbow + mid, hand_tip + Vec3::X * (lead - 0.5 * outer[1] * k), [outer[0] * k, thick], [outer[1] * k, thick], w.hand);
        }
    }

    /// A long neck curving from `foot` in the body to `top` in the head, bending toward `bend`, in
    /// bands of colour from its foot to its top, one block to a band, `[across, deep]` at its foot
    /// and at its top; each block running on a little into the next, so that no gap shows at the
    /// bends.
    fn neck(&mut self, foot: Vec3, bend: Vec3, top: Vec3, a: [f32; 2], b: [f32; 2], bands: &[Rgba]) {
        let n = bands.len();
        let wide = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        for (i, &col) in bands.iter().enumerate() {
            let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (p0, p1) = (quad(foot, bend, top, t0), quad(foot, bend, top, t1));
            let along = (p1 - p0).normalize_or_zero();
            let (w0, w1) = (wide(t0), wide(t1));
            self.block(p0 - along * (w0[0] * 0.3), p1 + along * (w1[0] * 0.3), w0, w1, col, false);
        }
    }

    /// A closed block from `from` to `to`, `w` across and `h` deep, its sides upright as far as
    /// its line lets them be.
    fn lump(&mut self, from: Vec3, to: Vec3, w: f32, h: f32, col: Rgba) {
        self.block(from, to, [w, h], [w, h], col, true);
    }

    /// A closed block that narrows or widens from one end to the other: `[across, deep]` at each.
    fn taper(&mut self, from: Vec3, to: Vec3, a: [f32; 2], b: [f32; 2], col: Rgba) {
        self.block(from, to, a, b, col, true);
    }

    /// A trunk (`Trunk`), as `taper` builds it.
    fn trunk(&mut self, t: &Trunk, col: Rgba) {
        self.block(t.from, t.to, t.a, t.b, col, true);
    }

    /// A flat mark on a trunk's side or its back (`Trunk::side`, `Trunk::back`), lit as the side
    /// it is on: a spot, a stripe.
    fn mark(&mut self, (p, toward): ([Vec3; 4], Vec3), col: Rgba) {
        let c = shade(col, 0.84 + 0.16 * (toward.normalize_or_zero().y * 0.5 + 0.5));
        let (at, q, s) = (self.at, self.q, self.s);
        self.m.quad_toward(p.map(|v| at + q * (v * s)), [c; 4], q * toward);
    }

    /// A block open at its ends, which are in the body or in the ground (a leg, a neck): thin
    /// ends would be finer than the scale's grain, and nothing would see them.
    fn limb(&mut self, from: Vec3, to: Vec3, w: f32, h: f32, col: Rgba) {
        self.block(from, to, [w, h], [w, h], col, false);
    }

    fn block(&mut self, from: Vec3, to: Vec3, a: [f32; 2], b: [f32; 2], col: Rgba, ends: bool) {
        let (across, up) = frame(to - from);
        let ring = |c: Vec3, [w, h]: [f32; 2]| {
            let (x, u) = (across * (w * 0.5), up * (h * 0.5));
            [c + x + u, c - x + u, c - x - u, c + x - u]
        };
        let (r0, r1) = (ring(from, a), ring(to, b));
        let mid = (from + to) * 0.5;
        let (at, q, s) = (self.at, self.q, self.s);
        let mut face = |p: [Vec3; 4], toward: Vec3, k: f32| {
            let c = shade(col, k);
            self.m.quad_toward(p.map(|v| at + q * (v * s)), [c; 4], q * toward);
        };
        for i in 0..4 {
            let j = (i + 1) % 4;
            let side = [r0[i], r0[j], r1[j], r1[i]];
            let toward = (side[0] + side[1] + side[2] + side[3]) * 0.25 - mid;
            // lighter on top, darker underneath
            face(side, toward, 0.84 + 0.16 * (toward.normalize_or_zero().y * 0.5 + 0.5));
        }
        if ends {
            face(r0, from - to, 0.9);
            face(r1, to - from, 0.95);
        }
    }

    /// A point on a foot of `[across, deep]` (in the body or the head, unseen) at `from`, to `to`:
    /// an antler's tine, a fox's muzzle.
    fn spike(&mut self, from: Vec3, to: Vec3, [w, h]: [f32; 2], col: Rgba) {
        let (across, up) = frame(to - from);
        let (x, u) = (across * (w * 0.5), up * (h * 0.5));
        let ring = [from + x + u, from - x + u, from - x - u, from + x - u];
        let inside = (from * 3.0 + to) * 0.25;
        for i in 0..4 {
            let p = [ring[i], ring[(i + 1) % 4], to];
            let toward = (p[0] + p[1] + p[2]) / 3.0 - inside;
            let k = 0.86 + 0.14 * (toward.normalize_or_zero().y * 0.5 + 0.5);
            self.tri_toward(p, toward, shade(col, k));
        }
    }

    /// An ear: a three-sided point standing out of the head from `root`, `[wide, deep, long]`: its
    /// foot `wide` across and `deep` front to back, reaching `long` along `toward`. Its front, the
    /// inside of the ear (`inner`), faces `facing`; its back (`back`) is two faces meeting in a
    /// ridge. Its foot is in the head.
    /// A gazelle's ears, up and out from the top of its head (Thomson's, the Mongolian's and the
    /// goitered gazelle's, each its own size).
    fn gazelle_ears(&mut self, head: &Head, dims: [f32; 3], inner: Rgba, back: Rgba) {
        for side in [1.0, -1.0] {
            let out = Vec3::Z * side;
            let root = head.at(0.08, 0.0007, 0.0009 * side);
            let toward = (Vec3::Y * 0.6 + head.up * 0.25 + out * 0.6 - head.dir * 0.15).normalize();
            self.ear(root, (head.dir + out * 0.4).normalize(), toward, dims, inner, back);
        }
    }

    /// A gazelle buck's horns from the brow, `apart` out either side of the middle: each up to a
    /// bend `mid` up, back and out from its root, and on from there to its tip `tip` up, forward
    /// and out (back, in or down where under nought), `thick` across but at the root.
    fn gazelle_horns(&mut self, head: &Head, apart: f32, mid: [f32; 3], tip: [f32; 3], thick: f32, horn: Rgba) {
        for side in [1.0, -1.0] {
            let out = Vec3::Z * side;
            let root = head.at(0.2, 0.0009, apart * side);
            let bend = root + head.up * mid[0] - head.dir * mid[1] + out * mid[2];
            let end = bend + head.up * tip[0] + head.dir * tip[1] + out * tip[2];
            self.taper(root - head.up * 0.0006, bend, [0.0014, 0.0014], [thick, thick], horn);
            self.spike(bend, end, [thick, thick], horn);
        }
    }

    fn ear(&mut self, root: Vec3, facing: Vec3, toward: Vec3, dims: [f32; 3], inner: Rgba, back: Rgba) {
        self.ear_with(root, facing, toward, dims, inner, back, None);
    }

    /// An ear (`ear`) that shades from its foot to another colour at its point: a hare's, black
    /// at the tip.
    #[allow(clippy::too_many_arguments)]
    fn ear_tipped(&mut self, root: Vec3, facing: Vec3, toward: Vec3, dims: [f32; 3], inner: Rgba, back: Rgba, tip: Rgba) {
        self.ear_with(root, facing, toward, dims, inner, back, Some(tip));
    }

    #[allow(clippy::too_many_arguments)]
    fn ear_with(&mut self, root: Vec3, facing: Vec3, toward: Vec3, [wide, deep, long]: [f32; 3], inner: Rgba, back: Rgba, tip_col: Option<Rgba>) {
        let across = toward.cross(facing).normalize_or_zero();
        let (l, r) = (root + across * (wide * 0.5), root - across * (wide * 0.5));
        let behind = root - facing * deep;
        let tip = root + toward * long;
        let inside = (l + r + behind + tip) * 0.25;
        for (p, col) in [([l, r, tip], inner), ([r, behind, tip], back), ([behind, l, tip], shade(back, 0.92))] {
            let toward = (p[0] + p[1] + p[2]) / 3.0 - inside;
            // (the point is each face's third corner)
            let p = p.map(|v| self.put(v));
            self.m.tri_toward(p, [col, col, tip_col.unwrap_or(col)], self.q * toward);
        }
    }

    fn tri_toward(&mut self, p: [Vec3; 3], toward: Vec3, col: Rgba) {
        let p = p.map(|v| self.put(v));
        self.m.tri_toward(p, [col; 3], self.q * toward);
    }

    /// A flat triangle seen from both sides.
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Rgba) {
        let (a, b, c) = (self.put(a), self.put(b), self.put(c));
        self.m.tri(a, b, c, col);
        self.m.tri(a, c, b, shade(col, 0.85));
    }
}

/// Two ways square to a line: across it, level where the line lets it be, and up from it.
fn frame(line: Vec3) -> (Vec3, Vec3) {
    let dir = line.normalize_or_zero();
    let across = if dir.cross(Vec3::Y).length() < 1e-3 { Vec3::Z } else { Vec3::Y.cross(dir).normalize() };
    (across, dir.cross(across).normalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn built(a: Animal) -> MeshBuf {
        let mut m = MeshBuf::default();
        animal(&mut m, &Site::level(Vec3::ZERO, 0.0), &a, &Palette::standard());
        m
    }

    fn span(m: &MeshBuf, axis: usize) -> (f32, f32) {
        (m.pos.iter().map(|p| p[axis]).fold(f32::MAX, f32::min), m.pos.iter().map(|p| p[axis]).fold(f32::MIN, f32::max))
    }

    #[test]
    fn each_animal_stands_on_its_feet_at_its_size_and_turns() {
        for form in Form::ALL {
            assert_eq!(Form::named(form.name()), Some(form));
            let at = |turn: f32, size: f32| built(Animal { size, turn, male: true, ..Animal::standing(form) });
            let m = at(0.0, 1.0);
            assert!(!m.is_empty());
            let (lo, hi) = span(&m, 1);
            let (back, front) = span(&m, 0);
            let long = front - back;
            // the feet a little under the ground (a monkey's tail hangs further below the fork it
            // sits in), and each its own height and length
            let under = if matches!(form, Form::Tamarin | Form::Howler | Form::SquirrelMonkey) { -0.016 } else { -0.004 };
            assert!(lo < 0.0 && lo > under, "{form:?}: {lo}");
            let (tall, length) = match form {
                Form::Moose => (0.04..0.06, 0.055..0.07),
                Form::RoeDeer => (0.02..0.033, 0.025..0.038),
                Form::Fox => (0.009..0.017, 0.028..0.038),
                Form::Otter => (0.009..0.014, 0.026..0.034),
                Form::Capybara => (0.016..0.022, 0.028..0.037),
                Form::WhiteTailedDeer => (0.036..0.048, 0.038..0.05),
                Form::Raccoon => (0.009..0.015, 0.02..0.028),
                Form::Chital => (0.036..0.052, 0.033..0.043),
                Form::WildBoar => (0.02..0.03, 0.028..0.04),
                Form::Macaque => (0.01..0.016, 0.016..0.024),
                Form::Tiger => (0.026..0.036, 0.05..0.062),
                Form::FishingCat => (0.012..0.018, 0.024..0.032),
                Form::WaterMonitor => (0.008..0.013, 0.04..0.052),
                // a big male, sitting up
                Form::Kangaroo => (0.026..0.034, 0.032..0.042),
                Form::SwampWallaby => (0.014..0.02, 0.018..0.025),
                // sitting in its fork, its feet gripping the stem a little under it
                Form::Koala => (0.011..0.016, 0.006..0.009),
                Form::Wombat => (0.008..0.012, 0.018..0.024),
                Form::Echidna => (0.0035..0.0055, 0.0075..0.0105),
                Form::Rabbit => (0.0055..0.0085, 0.008..0.011),
                Form::GoldenWolf => (0.017..0.025, 0.033..0.042),
                Form::Mongoose => (0.008..0.012, 0.026..0.034),
                Form::CapeHare => (0.0075..0.011, 0.0095..0.0135),
                // Manaus's: the monkeys and the sloth sitting in their forks, their tails hanging
                // below them
                Form::Tamarin => (0.0062..0.009, 0.0042..0.0062),
                Form::Howler => (0.011..0.0145, 0.0075..0.01),
                Form::SquirrelMonkey => (0.0072..0.0095, 0.005..0.007),
                Form::Sloth => (0.0095..0.0125, 0.0082..0.011),
                Form::Agouti => (0.0085..0.0115, 0.0135..0.0175),
                Form::Peccary => (0.012..0.016, 0.0195..0.025),
                Form::Caiman => (0.0075..0.0105, 0.039..0.049),
                // the Serengeti's, their males where they are drawn apart: the gazelle's buck and
                // the impala's ram by their horns, the buffalo's bull, the elephant's bull and the
                // lion
                Form::Wildebeest => (0.031..0.042, 0.043..0.055),
                Form::Zebra => (0.038..0.05, 0.047..0.059),
                Form::ThomsonsGazelle => (0.027..0.037, 0.026..0.034),
                Form::Impala => (0.04..0.052, 0.036..0.047),
                Form::Buffalo => (0.03..0.04, 0.054..0.068),
                Form::Giraffe => (0.064..0.08, 0.047..0.06),
                Form::Elephant => (0.051..0.065, 0.073..0.09),
                Form::Warthog => (0.019..0.026, 0.032..0.042),
                Form::Hippo => (0.029..0.038, 0.061..0.077),
                Form::Lion => (0.035..0.046, 0.056..0.071),
                Form::Hyena => (0.026..0.034, 0.035..0.045),
                Form::Ostrich => (0.04..0.052, 0.027..0.036),
                // Doñana's: the red deer's stag and the fallow deer's buck with their antlers
                Form::RedDeer => (0.058..0.075, 0.046..0.06),
                Form::FallowDeer => (0.042..0.054, 0.034..0.044),
                Form::Lynx => (0.022..0.03, 0.025..0.033),
                Form::Badger => (0.0085..0.012, 0.019..0.026),
                // Hustai's: the maral's stag with his antlers, the gazelle's buck with his horns
                Form::Takhi => (0.034..0.046, 0.044..0.056),
                Form::Maral => (0.07..0.1, 0.056..0.075),
                Form::Marmot => (0.006..0.0095, 0.012..0.0175),
                Form::MongolianGazelle => (0.027..0.037, 0.027..0.035),
                Form::Corsac => (0.009..0.0165, 0.024..0.032),
                // the Tarim's: the Yarkand deer's stag with his antlers, the gazelle's buck with
                // his horns
                Form::YarkandDeer => (0.058..0.075, 0.046..0.06),
                Form::GoiteredGazelle => (0.029..0.04, 0.026..0.034),
                // Svalbard's: the reindeer's bull with his antlers
                Form::Reindeer => (0.04..0.054, 0.037..0.05),
                Form::ArcticFox => (0.011..0.0155, 0.024..0.032),
                Form::Ptarmigan => (0.0048..0.0068, 0.0072..0.0098),
                Form::BarnacleGoose => (0.0115..0.0155, 0.013..0.018),
                // Tadoba's: the sambar's stag with his antlers, the gaur's bull with his horns
                Form::Sambar => (0.07..0.095, 0.056..0.075),
                Form::Gaur => (0.042..0.054, 0.06..0.076),
                Form::SlothBear => (0.02..0.026, 0.025..0.033),
                Form::Langur => (0.02..0.027, 0.021..0.029),
                // the missing biota's grazers of the cold and the dry: the camels with their heads
                // up, the bison's, the wisent's and the musk ox's bulls, the guanaco's and the
                // vicuña's necks up
                Form::BactrianCamel => (0.048..0.06, 0.062..0.077),
                Form::Dromedary => (0.048..0.06, 0.062..0.077),
                Form::Bison => (0.039..0.049, 0.05..0.062),
                Form::Wisent => (0.04..0.05, 0.052..0.065),
                Form::MuskOx => (0.029..0.037, 0.037..0.047),
                Form::Guanaco => (0.04..0.05, 0.035..0.045),
                Form::Vicuna => (0.033..0.042, 0.029..0.038),
                // the big hunters of the north: the brown bear by its hump
                Form::Wolf => (0.021..0.03, 0.041..0.054),
                Form::BrownBear => (0.027..0.037, 0.033..0.043),
                Form::BlackBear => (0.022..0.03, 0.027..0.035),
                Form::Puma => (0.023..0.032, 0.043..0.056),
                // the hares of the north, their ears up, and the lemmings, their heads up
                Form::MountainHare => (0.0085..0.011, 0.012..0.0155),
                Form::SnowshoeHare => (0.007..0.0095, 0.0105..0.0135),
                Form::Lemming | Form::NorwayLemming | Form::CollaredLemming => (0.0045..0.0065, 0.006..0.008),
                // the birds, their heads up: the cranes, the crowned crane by its crown; the
                // storks, the marabou hunched; the bustards' males; the ratites; the turkey's tom
                // strutting, his fan spread; and the fowl's cocks, the peacock with his train
                Form::Crane => (0.023..0.03, 0.022..0.029),
                Form::SandhillCrane => (0.021..0.027, 0.02..0.026),
                Form::Sarus => (0.031..0.039, 0.03..0.038),
                Form::DemoiselleCrane => (0.019..0.025, 0.018..0.023),
                Form::CrownedCrane => (0.024..0.03, 0.02..0.026),
                Form::WhiteStork => (0.022..0.028, 0.021..0.028),
                Form::Marabou => (0.025..0.032, 0.026..0.034),
                Form::Jabiru => (0.027..0.035, 0.027..0.034),
                Form::GreatBustard => (0.021..0.028, 0.022..0.028),
                Form::KoriBustard => (0.023..0.029, 0.021..0.028),
                Form::Houbara => (0.0095..0.013, 0.011..0.015),
                Form::Rhea => (0.027..0.035, 0.022..0.029),
                Form::LesserRhea => (0.02..0.027, 0.0165..0.022),
                Form::Emu => (0.031..0.039, 0.025..0.032),
                Form::Turkey => (0.022..0.03, 0.017..0.024),
                Form::Pheasant => (0.0105..0.014, 0.018..0.024),
                Form::Peafowl => (0.018..0.024, 0.035..0.046),
                Form::Junglefowl => (0.0105..0.014, 0.015..0.02),
                // (the beaver as long as the roe with its tail, and low; the ring-tailed lemur
                // the taller of the two lemurs by its tail held up; the huemul between the roe and
                // the white-tailed deer, and the pudú half the roe's height)
                Form::Beaver => (0.0095..0.014, 0.027..0.036),
                Form::RingTailedLemur => (0.019..0.027, 0.021..0.029),
                Form::BrownLemur => (0.011..0.016, 0.024..0.032),
                Form::Huemul => (0.033..0.044, 0.035..0.046),
                Form::Pudu => (0.014..0.02, 0.016..0.022),
                // the geese of the lakes and the fields, their necks up: the Canada goose the largest
                Form::Greylag => (0.0145..0.0195, 0.018..0.024),
                Form::CanadaGoose => (0.019..0.024, 0.022..0.028),
                Form::SwanGoose => (0.017..0.022, 0.019..0.025),
                // the grouse of the northern woods, their cocks: the capercaillie's with his tail
                // fanned as tall as he is long, the black grouse's with his lyre, the hazel
                // grouse the ptarmigan's size; and two more cranes, the red-crowned between the
                // common crane and the sarus, the blue crane a little under the common crane
                Form::Capercaillie => (0.017..0.024, 0.017..0.024),
                Form::BlackGrouse => (0.009..0.0125, 0.014..0.019),
                Form::HazelGrouse => (0.0057..0.008, 0.0082..0.0115),
                Form::RuffedGrouse => (0.007..0.0097, 0.011..0.0155),
                Form::SpruceGrouse => (0.0065..0.009, 0.0088..0.0123),
                Form::RedCrownedCrane => (0.028..0.035, 0.027..0.034),
                Form::BlueCrane => (0.022..0.029, 0.022..0.029),
                Form::Khulan => (0.037..0.048, 0.041..0.054),
                Form::Kiang => (0.041..0.054, 0.046..0.06),
                // the farm's: a ewe a little over half as long as a cow, and half as tall
                Form::Sheep => (0.015..0.02, 0.02..0.027),
                Form::Cattle => (0.025..0.032, 0.036..0.045),
            };
            assert!(tall.contains(&hi), "{form:?} stands {hi} high");
            assert!(length.contains(&long), "{form:?} is {long} long");
            assert!((form.length() / long - 1.0).abs() < 0.25, "{form:?}: {} said, {long} drawn", form.length());
            // the larger the taller, and turned a quarter it lies along z
            let hi_big = span(&at(0.0, 1.3), 1).1;
            assert!((hi_big / hi - 1.3).abs() < 0.01);
            let (z0, z1) = span(&at(std::f32::consts::FRAC_PI_2, 1.0), 2);
            assert!((z1 - z0 - long).abs() < 1e-4, "{form:?}: {} against {long}", z1 - z0);
        }
        // the moose is the tallest by far (twice the roe deer at the shoulder, if not at the tips
        // of their ears), then the deer, then the capybara and the fox (the capybara the higher at
        // the back, the fox by its ears), and lowest of all the otter, its head up
        let height = |form| span(&built(Animal::standing(form)), 1).1;
        let male_height = |form| span(&built(Animal { male: true, ..Animal::standing(form) }), 1).1;
        assert!(height(Form::Moose) > 1.4 * height(Form::RoeDeer) && height(Form::RoeDeer) > 1.5 * height(Form::Fox));
        assert!(height(Form::RoeDeer) > 1.5 * height(Form::Capybara) && height(Form::Capybara) > height(Form::Fox));
        assert!(height(Form::Fox) > 1.3 * height(Form::Otter));
        // the white-tailed deer a good deal taller than the roe and lower than the moose; the
        // raccoon, hunched, lower than the fox
        assert!(height(Form::WhiteTailedDeer) > 1.2 * height(Form::RoeDeer) && height(Form::Moose) > 1.1 * height(Form::WhiteTailedDeer));
        assert!(height(Form::Fox) > 1.2 * height(Form::Raccoon));
        // the Sundarbans' four: the chital, its ears up, about as tall as the white-tailed deer and
        // taller than the tiger; the tiger far taller than the boar, and far the longest after the
        // moose; the macaque lower than the fox
        assert!(height(Form::Chital) > 0.85 * height(Form::WhiteTailedDeer) && height(Form::Chital) > 1.1 * height(Form::Tiger));
        assert!(height(Form::Tiger) > 1.15 * height(Form::WildBoar) && height(Form::WildBoar) > 1.5 * height(Form::Macaque));
        assert!(height(Form::Fox) > 1.1 * height(Form::Macaque));
        // the fishing cat as tall as a fox at the shoulder; the water monitor, its head up, lower
        // than all but Ballarat's three low ones and Cairo's mongoose and hare (and the others
        // listed, the pheasant's and the junglefowl's hens, and the grouse's, last), and longer
        // than the fox and the fishing cat by half
        let low = |f: Form| matches!(f, Form::Wombat | Form::Echidna | Form::Rabbit | Form::Mongoose | Form::CapeHare | Form::Tamarin | Form::SquirrelMonkey | Form::Agouti | Form::Caiman | Form::Badger | Form::Marmot | Form::Ptarmigan | Form::MountainHare | Form::SnowshoeHare | Form::Lemming | Form::NorwayLemming | Form::CollaredLemming | Form::Pheasant | Form::Junglefowl | Form::Capercaillie | Form::BlackGrouse | Form::HazelGrouse | Form::RuffedGrouse | Form::SpruceGrouse);
        assert!(height(Form::FishingCat) > 1.3 * height(Form::WaterMonitor) && Form::ALL.into_iter().all(|f| f == Form::WaterMonitor || low(f) || height(f) > height(Form::WaterMonitor)));
        // Ballarat's: the grey kangaroo's doe sitting up a good deal taller than the fox, and her
        // buck a third as large again; the swamp wallaby lower than her by a fifth; the wombat
        // lower than the fox, the rabbit lower than the wombat, and the echidna the lowest of all
        // but Svalbard's ptarmigan, a little taller than it, and the lemmings, their heads up a
        // little taller still
        let buck = male_height(Form::Kangaroo);
        assert!(height(Form::Kangaroo) > 1.3 * height(Form::Fox) && buck > 1.25 * height(Form::Kangaroo));
        assert!(height(Form::SwampWallaby) < 0.8 * height(Form::Kangaroo) && height(Form::SwampWallaby) > height(Form::Fox) * 0.9);
        assert!(height(Form::Wombat) < 0.7 * height(Form::Fox) && height(Form::Rabbit) < 0.8 * height(Form::Wombat));
        let lemming = |f: Form| matches!(f, Form::Lemming | Form::NorwayLemming | Form::CollaredLemming);
        assert!(Form::ALL.into_iter().all(|f| f == Form::Echidna || f == Form::Ptarmigan || lemming(f) || height(f) > 1.4 * height(Form::Echidna)));
        assert!(Form::ALL.into_iter().filter(|&f| lemming(f)).all(|f| height(f) > 1.1 * height(Form::Echidna)));
        assert!(height(Form::Ptarmigan) > 1.1 * height(Form::Echidna));
        let length = |form| {
            let (back, front) = span(&built(Animal::standing(form)), 0);
            front - back
        };
        // (the tiger far the longest after the moose of those before the Serengeti's, whose big ones
        // are longer, and Doñana's red deer, nearly as long, Hustai's takhi and maral, the
        // Tarim's Yarkand deer, Tadoba's sambar and gaur, the camels and the bison, the grey
        // wolf and the puma, their tails long, and the wild asses)
        let serengeti = [Form::Wildebeest, Form::Zebra, Form::ThomsonsGazelle, Form::Impala, Form::Buffalo, Form::Giraffe, Form::Elephant, Form::Warthog, Form::Hippo, Form::Lion, Form::Hyena, Form::Ostrich];
        let big = [Form::Moose, Form::Tiger, Form::Cattle, Form::RedDeer, Form::Takhi, Form::Maral, Form::YarkandDeer, Form::Sambar, Form::Gaur, Form::BactrianCamel, Form::Dromedary, Form::Bison, Form::Wisent, Form::Wolf, Form::Puma, Form::Khulan, Form::Kiang];
        assert!(Form::ALL.into_iter().filter(|&f| !big.contains(&f) && !serengeti.contains(&f)).all(|f| length(Form::Tiger) > 1.2 * length(f)));
        assert!(length(Form::Tiger) > 1.1 * length(Form::RedDeer));
        assert!(length(Form::WaterMonitor) > 1.3 * length(Form::Fox) && length(Form::WaterMonitor) > 1.5 * length(Form::FishingCat));
        // Cairo's: the golden wolf taller than the fox by a good deal, and longer; the mongoose as
        // long as the otter and lower than the fox by a third; the hare, its ears up, taller than
        // the rabbit by a third, and longer
        assert!(height(Form::GoldenWolf) > 1.2 * height(Form::Fox) && length(Form::GoldenWolf) > 1.05 * length(Form::Fox));
        assert!(height(Form::Mongoose) < 0.7 * height(Form::Fox) && (length(Form::Mongoose) / length(Form::Otter) - 1.0).abs() < 0.15);
        assert!(height(Form::CapeHare) > 1.3 * height(Form::Rabbit) && length(Form::CapeHare) > 1.1 * length(Form::Rabbit));
        // Manaus's: the howler the largest of its monkeys, sitting taller than the squirrel monkey
        // by a third, and the squirrel monkey than the tamarin; the sloth, curled, smaller than the
        // howler; the agouti lower than the fox and the peccary than the wild boar by a good deal;
        // the caiman longer than the fox by a fifth, and lower than the water monitor
        assert!(height(Form::Howler) > 1.3 * height(Form::SquirrelMonkey) && height(Form::SquirrelMonkey) > 1.05 * height(Form::Tamarin));
        assert!(height(Form::Howler) > height(Form::Sloth) && height(Form::Sloth) > height(Form::SquirrelMonkey));
        assert!(height(Form::Fox) > 1.4 * height(Form::Agouti) && height(Form::WildBoar) > 1.5 * height(Form::Peccary));
        assert!(length(Form::Caiman) > 1.2 * length(Form::Fox) && height(Form::WaterMonitor) > 1.1 * height(Form::Caiman));
        // the Serengeti's: the giraffe taller than any other by a third; the elephant's cow the
        // tallest of the rest, her bull a fifth again as large; the ostrich, its head up, taller
        // than the zebra, the zebra taller by its ears than the wildebeest and about as long; the
        // buffalo longer than the wildebeest by a fifth, and lower than the zebra; the hippo longer
        // than the buffalo by a tenth
        let elephant = |male| span(&built(Animal { male, ..Animal::standing(Form::Elephant) }), 1).1;
        assert!(Form::ALL.into_iter().all(|f| f == Form::Giraffe || height(Form::Giraffe) > 1.3 * height(f)));
        assert!(serengeti.iter().all(|&f| f == Form::Giraffe || f == Form::Elephant || height(Form::Elephant) > height(f)));
        assert!((elephant(true) / elephant(false) - 1.2).abs() < 0.01);
        assert!(height(Form::Ostrich) > height(Form::Zebra) && height(Form::Zebra) > 1.1 * height(Form::Wildebeest));
        assert!((length(Form::Zebra) / length(Form::Wildebeest) - 1.0).abs() < 0.12);
        assert!(length(Form::Buffalo) > 1.2 * length(Form::Wildebeest) && height(Form::Buffalo) < height(Form::Zebra));
        assert!(length(Form::Hippo) > 1.1 * length(Form::Buffalo));
        // Thomson's gazelle the smallest of the antelopes, lower than the impala by a fifth and
        // shorter; the impala's ram taller by his horns; a lion an eighth again as long as a
        // lioness; the hyena lower and shorter than the lioness, and the warthog the lowest of
        // the twelve, lower than the hyena by a fifth
        assert!(height(Form::ThomsonsGazelle) < 0.8 * height(Form::Impala) && length(Form::ThomsonsGazelle) < 0.8 * length(Form::Impala));
        assert!(male_height(Form::Impala) > 1.15 * height(Form::Impala));
        let lion = |male| {
            let (back, front) = span(&built(Animal { male, ..Animal::standing(Form::Lion) }), 0);
            front - back
        };
        assert!((lion(true) / lion(false) - 1.12).abs() < 0.01);
        assert!(height(Form::Hyena) < height(Form::Lion) && length(Form::Hyena) < 0.8 * length(Form::Lion));
        assert!(serengeti.iter().all(|&f| f == Form::Warthog || height(f) > height(Form::Warthog)) && height(Form::Warthog) < 0.8 * height(Form::Hyena));
        // Doñana's: the red deer's hind taller and longer than the fallow doe by a fifth, and the
        // stag a third again as tall with his antlers; the lynx taller than the fox by a third, on
        // its long legs, and shorter; the badger lower than the fox by a third
        let stag = male_height(Form::RedDeer);
        assert!(height(Form::RedDeer) > 1.2 * height(Form::FallowDeer) && length(Form::RedDeer) > 1.2 * length(Form::FallowDeer));
        assert!(stag > 1.3 * height(Form::RedDeer));
        assert!(height(Form::Lynx) > 1.3 * height(Form::Fox) && length(Form::Lynx) < length(Form::Fox));
        assert!(height(Form::Badger) < 0.7 * height(Form::Fox));
        // Hustai's: the takhi lower and shorter than the zebra; the maral's hind taller and longer
        // than the Iberian red deer's by a sixth or more, and her stag taller than the red deer's
        // with his longer antlers; the Mongolian gazelle about as tall as Thomson's and longer;
        // the corsac lower and shorter than the red fox; the marmot lower than the fox by half,
        // and longer than the rabbit
        assert!(height(Form::Takhi) < height(Form::Zebra) && length(Form::Takhi) < length(Form::Zebra));
        // the wild asses: the khulan shorter than the takhi, though as tall to its ears' tips, and
        // the kiang, the largest, longer than both and taller than the khulan by a tenth
        assert!(length(Form::Khulan) < 0.95 * length(Form::Takhi) && length(Form::Kiang) > length(Form::Takhi));
        assert!(height(Form::Kiang) > 1.1 * height(Form::Khulan) && length(Form::Kiang) > 1.1 * length(Form::Khulan));
        assert!(height(Form::Maral) > 1.15 * height(Form::RedDeer) && length(Form::Maral) > 1.15 * length(Form::RedDeer));
        assert!(male_height(Form::Maral) > 1.2 * stag);
        assert!((height(Form::MongolianGazelle) / height(Form::ThomsonsGazelle) - 1.0).abs() < 0.15 && length(Form::MongolianGazelle) > length(Form::ThomsonsGazelle));
        assert!(height(Form::Corsac) < height(Form::Fox) && length(Form::Corsac) < 0.95 * length(Form::Fox));
        assert!(height(Form::Marmot) < 0.6 * height(Form::Fox) && length(Form::Marmot) > length(Form::Rabbit));
        // the Tarim's: the Yarkand deer's hind as tall and as long as the Iberian red deer's, her
        // stag lower than the maral's; the goitered gazelle taller than Thomson's on its longer
        // legs, and about as long
        assert!((height(Form::YarkandDeer) / height(Form::RedDeer) - 1.0).abs() < 0.03 && (length(Form::YarkandDeer) / length(Form::RedDeer) - 1.0).abs() < 0.03);
        assert!(male_height(Form::YarkandDeer) < male_height(Form::Maral) && male_height(Form::YarkandDeer) > 1.25 * height(Form::YarkandDeer));
        assert!(height(Form::GoiteredGazelle) > 1.05 * height(Form::ThomsonsGazelle) && (length(Form::GoiteredGazelle) / length(Form::ThomsonsGazelle) - 1.0).abs() < 0.1);
        // Svalbard's: the reindeer's cow, on her short legs, lower than the Iberian red deer's hind
        // even with her antlers, and shorter by a sixth; her bull taller by a fifth with his; the
        // arctic fox lower than the red fox by a sixth, and shorter; the barnacle goose, its neck
        // up, as tall as the arctic fox and half as long; the ptarmigan lower than the rabbit
        assert!(height(Form::Reindeer) < height(Form::RedDeer) && length(Form::Reindeer) < 0.85 * length(Form::RedDeer));
        assert!(male_height(Form::Reindeer) > 1.2 * height(Form::Reindeer));
        assert!(height(Form::ArcticFox) < 0.85 * height(Form::Fox) && length(Form::ArcticFox) < 0.9 * length(Form::Fox));
        assert!((height(Form::BarnacleGoose) / height(Form::ArcticFox) - 1.0).abs() < 0.1 && length(Form::BarnacleGoose) < 0.6 * length(Form::ArcticFox));
        assert!(height(Form::Ptarmigan) < height(Form::Rabbit));
        // the geese of the lakes and the fields: the greylag taller than the barnacle goose by a
        // sixth and longer by a fifth, the Canada goose taller than the greylag by a fifth, and the
        // swan goose, its neck long, taller than the greylag and about as long
        assert!(height(Form::Greylag) > 1.15 * height(Form::BarnacleGoose) && length(Form::Greylag) > 1.2 * length(Form::BarnacleGoose));
        assert!(height(Form::CanadaGoose) > 1.2 * height(Form::Greylag) && length(Form::CanadaGoose) > 1.15 * length(Form::Greylag));
        assert!(height(Form::SwanGoose) > 1.1 * height(Form::Greylag) && (length(Form::SwanGoose) / length(Form::Greylag) - 1.0).abs() < 0.1);
        // Tadoba's: the sambar's hind as tall and as long as the maral's, her stag lower with his
        // shorter antlers; the gaur's cow taller than the buffalo by a fifth and about as long, her
        // bull an eighth again as large; the sloth bear about as tall as the wild boar and lower
        // than the tiger by a quarter; the grey langur longer than the macaque by a sixth, and
        // taller by half with its tail up over its back
        assert!((height(Form::Sambar) / height(Form::Maral) - 1.0).abs() < 0.03 && (length(Form::Sambar) / length(Form::Maral) - 1.0).abs() < 0.03);
        assert!(male_height(Form::Sambar) < male_height(Form::Maral) && male_height(Form::Sambar) > 1.3 * height(Form::Sambar));
        assert!(height(Form::Gaur) > 1.2 * height(Form::Buffalo) && (length(Form::Gaur) / length(Form::Buffalo) - 1.0).abs() < 0.05);
        assert!((male_height(Form::Gaur) / height(Form::Gaur) - 1.12).abs() < 0.01);
        assert!((height(Form::SlothBear) / height(Form::WildBoar) - 1.0).abs() < 0.12 && height(Form::SlothBear) < 0.75 * height(Form::Tiger));
        assert!(length(Form::Langur) > 1.15 * length(Form::Macaque) && height(Form::Langur) > 1.5 * height(Form::Macaque));
        // the missing biota's grazers of the cold and the dry: the camels, their heads up, taller
        // than the gaur's cow by a fifth (and lower than the giraffe by a third, above) and longer
        // than the buffalo by a tenth, the dromedary a little the higher on its longer legs; the
        // bison's cow lower than the gaur's and shorter than the buffalo by a sixth, her bull a
        // seventh again as large; the wisent taller than the bison on its longer legs, and about
        // as long; the musk ox lower and shorter than the bison by a fifth, its bull a tenth again
        // as large; the guanaco, its neck up, taller than the takhi and shorter; and the vicuña a
        // sixth smaller than the guanaco
        for camel in [Form::BactrianCamel, Form::Dromedary] {
            assert!(height(camel) > 1.2 * height(Form::Gaur) && length(camel) > 1.1 * length(Form::Buffalo), "{camel:?}");
        }
        assert!(height(Form::Dromedary) > height(Form::BactrianCamel));
        assert!(height(Form::Bison) < height(Form::Gaur) && length(Form::Bison) < 0.84 * length(Form::Buffalo));
        assert!((male_height(Form::Bison) / height(Form::Bison) - BISON_BULL).abs() < 0.01);
        assert!(height(Form::Wisent) > height(Form::Bison) && (length(Form::Wisent) / length(Form::Bison) - 1.0).abs() < 0.05);
        assert!(height(Form::MuskOx) < 0.8 * height(Form::Bison) && length(Form::MuskOx) < 0.8 * length(Form::Bison));
        assert!((male_height(Form::MuskOx) / height(Form::MuskOx) - MUSK_OX_BULL).abs() < 0.01);
        assert!(height(Form::Guanaco) > height(Form::Takhi) && length(Form::Guanaco) < length(Form::Takhi));
        assert!((height(Form::Vicuna) / height(Form::Guanaco) - VICUNA).abs() < 0.01 && (length(Form::Vicuna) / length(Form::Guanaco) - VICUNA).abs() < 0.01);
        // the big hunters of the north: the grey wolf the golden wolf's shape a third again as
        // long, and taller by a sixth (its ears the shorter for its size), and shorter than the
        // tiger by a sixth; the brown bear, its hump up, taller than the black bear by a sixth and
        // longer, and the black bear larger than the sloth bear; the puma taller than the lynx,
        // longer by half with its long tail, and lower than the tiger and shorter
        assert!((length(Form::Wolf) / length(Form::GoldenWolf) - WOLF).abs() < 0.01 && height(Form::Wolf) > 1.15 * height(Form::GoldenWolf));
        assert!(length(Form::Tiger) > 1.15 * length(Form::Wolf));
        assert!(height(Form::BrownBear) > 1.15 * height(Form::BlackBear) && length(Form::BrownBear) > 1.15 * length(Form::BlackBear));
        assert!(height(Form::BlackBear) > 1.05 * height(Form::SlothBear) && length(Form::BlackBear) > length(Form::SlothBear));
        assert!(height(Form::Puma) > 1.04 * height(Form::Lynx) && length(Form::Puma) > 1.4 * length(Form::Lynx));
        assert!(height(Form::Tiger) > 1.05 * height(Form::Puma) && length(Form::Tiger) > 1.1 * length(Form::Puma));
        // the hares and lemmings of the north: the mountain hare longer than the Cape hare by a
        // tenth and the snowshoe hare a little shorter, both lower with their shorter ears; the lemmings
        // shorter than the rabbit by a third and lower than the ptarmigan, the three of a size
        assert!(length(Form::MountainHare) > 1.08 * length(Form::CapeHare) && length(Form::SnowshoeHare) < length(Form::CapeHare));
        assert!(height(Form::MountainHare) < height(Form::CapeHare) && height(Form::SnowshoeHare) < height(Form::MountainHare));
        assert!(length(Form::Lemming) < 0.72 * length(Form::Rabbit) && height(Form::Lemming) < 0.9 * height(Form::Ptarmigan));
        assert!([Form::NorwayLemming, Form::CollaredLemming].into_iter().all(|f| height(f) == height(Form::Lemming) && length(f) == length(Form::Lemming)));
        // the birds: the sarus the tallest of the cranes by a fifth and the demoiselle the
        // smallest; the jabiru the tallest of the storks and the white stork the lowest; the emu
        // the tallest of the ratites after the ostrich and the lesser rhea the smallest; the
        // bustards' males, the turkey's tom and the fowl's cocks larger than their females; and
        // the peacock's train and the pheasant cock's tail drawing them out behind, the peacock the
        // longest of the birds
        let male_length = |form| {
            let (back, front) = span(&built(Animal { male: true, ..Animal::standing(form) }), 0);
            front - back
        };
        let cranes = [Form::Crane, Form::SandhillCrane, Form::Sarus, Form::DemoiselleCrane, Form::CrownedCrane];
        assert!(cranes.into_iter().all(|f| f == Form::Sarus || height(Form::Sarus) > 1.2 * height(f)));
        assert!(cranes.into_iter().all(|f| f == Form::DemoiselleCrane || height(f) > 1.05 * height(Form::DemoiselleCrane)));
        assert!(height(Form::Jabiru) > height(Form::Marabou) && height(Form::Marabou) > height(Form::WhiteStork));
        assert!(height(Form::Ostrich) > 1.1 * height(Form::Emu) && height(Form::Emu) > 1.05 * height(Form::Rhea) && height(Form::Rhea) > 1.2 * height(Form::LesserRhea));
        for form in [Form::GreatBustard, Form::KoriBustard, Form::Turkey, Form::Pheasant, Form::Peafowl, Form::Junglefowl, Form::Capercaillie, Form::BlackGrouse] {
            assert!(male_height(form) > 1.08 * height(form), "{form:?}");
        }
        // the red-crowned crane under the sarus and over the common crane, the blue crane
        // between the common crane and the demoiselle
        assert!(height(Form::Sarus) > 1.05 * height(Form::RedCrownedCrane) && height(Form::RedCrownedCrane) > 1.1 * height(Form::Crane));
        assert!(height(Form::Crane) > height(Form::BlueCrane) && height(Form::BlueCrane) > 1.1 * height(Form::DemoiselleCrane));
        // the grouse: the capercaillie's cock far the largest, his tail fanned over twice the
        // ptarmigan's height, and his hen a good deal smaller but still over the black grouse's
        // cock; then the ruffed grouse, the spruce grouse and the hazel grouse, the last the
        // ptarmigan's size; the spruce grouse's hen a little smaller than her cock
        assert!(male_height(Form::Capercaillie) > 2.5 * height(Form::Ptarmigan) && male_length(Form::Capercaillie) > 1.05 * length(Form::Capercaillie));
        assert!(length(Form::Capercaillie) > 1.05 * male_length(Form::BlackGrouse) && male_length(Form::BlackGrouse) > 1.15 * length(Form::BlackGrouse));
        assert!(length(Form::RuffedGrouse) > 1.15 * length(Form::SpruceGrouse) && length(Form::SpruceGrouse) > length(Form::HazelGrouse));
        assert!((height(Form::HazelGrouse) / height(Form::Ptarmigan) - 1.0).abs() < 0.15);
        assert!(male_height(Form::SpruceGrouse) > 1.04 * height(Form::SpruceGrouse));
        // Patagonia's deer: the huemul shorter than the white-tailed deer and taller than the
        // roe, the pudú not much over half the roe's height; and the ring-tailed lemur, its tail
        // held up, far over the brown lemur, whose tail hangs
        assert!(height(Form::WhiteTailedDeer) > height(Form::Huemul) && height(Form::Huemul) > 1.1 * height(Form::RoeDeer));
        assert!(height(Form::RoeDeer) > 1.6 * height(Form::Pudu));
        assert!(height(Form::RingTailedLemur) > 1.5 * height(Form::BrownLemur));
        let birds = &Form::ALL[Form::ALL.iter().position(|&f| f == Form::Crane).unwrap()..=Form::ALL.iter().position(|&f| f == Form::Junglefowl).unwrap()];
        assert!(male_length(Form::Peafowl) > 1.8 * length(Form::Peafowl) && birds.iter().all(|&f| f == Form::Peafowl || male_length(Form::Peafowl) > male_length(f)));
        assert!(male_length(Form::Pheasant) > 1.2 * length(Form::Pheasant));
        // only the deer carry antlers, the reindeer's cows as well as its bulls; the wild boar's boars are drawn apart by their tusks, the
        // grey kangaroo's bucks by their size; in the Serengeti the gazelle's bucks and the
        // impala's rams by their horns, the buffalo's bulls by the boss of theirs, the elephant's
        // by their size and their tusks, the lions by their manes and the ostrich's cocks by
        // their black and white; at Tadoba the gaur's bulls by their black and their size; the
        // bison's, the wisent's and the musk ox's bulls by their size and their horns; and the
        // bustards' males by their size, the turkey's toms by theirs, their beards and their
        // wattles, and the fowl's cocks by their colours and their tails
        assert_eq!(Form::ALL.into_iter().filter(|f| f.antlered()).collect::<Vec<_>>(), [Form::Moose, Form::RoeDeer, Form::WhiteTailedDeer, Form::Chital, Form::RedDeer, Form::FallowDeer, Form::Maral, Form::YarkandDeer, Form::Reindeer, Form::Sambar, Form::Huemul, Form::Pudu]);
        assert_eq!(
            Form::ALL.into_iter().filter(|f| f.males_apart() && !f.antlered()).collect::<Vec<_>>(),
            [Form::WildBoar, Form::Kangaroo, Form::ThomsonsGazelle, Form::Impala, Form::Buffalo, Form::Elephant, Form::Lion, Form::Ostrich, Form::MongolianGazelle, Form::GoiteredGazelle, Form::Gaur, Form::Bison, Form::Wisent, Form::MuskOx, Form::GreatBustard, Form::KoriBustard, Form::Turkey, Form::Pheasant, Form::Peafowl, Form::Junglefowl, Form::Capercaillie, Form::BlackGrouse, Form::SpruceGrouse]
        );
        // the macropods, the rabbit and the hare hop; the koala, the Amazon's monkeys and its sloth
        // sit in the trees
        assert_eq!(Form::ALL.into_iter().filter(|f| f.hops()).collect::<Vec<_>>(), [Form::Kangaroo, Form::SwampWallaby, Form::Rabbit, Form::CapeHare, Form::MountainHare, Form::SnowshoeHare]);
        assert_eq!(Form::ALL.into_iter().filter(|f| f.perches()).collect::<Vec<_>>(), [Form::Koala, Form::Tamarin, Form::Howler, Form::SquirrelMonkey, Form::Sloth]);
        let boar = |male| built(Animal { male, ..Animal::standing(Form::WildBoar) }).pos.len();
        assert!(boar(true) > boar(false));
        // the horned males have more to them than the females; the buffalo's bull and the musk
        // ox's their bosses
        for form in [Form::ThomsonsGazelle, Form::Impala, Form::Buffalo, Form::Lion, Form::MongolianGazelle, Form::GoiteredGazelle, Form::MuskOx] {
            let faces = |male| built(Animal { male, ..Animal::standing(form) }).pos.len();
            assert!(faces(true) > faces(false), "{form:?}");
        }
    }

    #[test]
    fn the_piglets_and_the_spotted_and_striped_coats_are_marked() {
        // a piglet has its stripes and no crest, a grown boar his crest and no stripes; the marks
        // lie flat on the body, a hair out from it
        let pal = Palette::standard();
        // the corners of a colour, as shaded by the way it faces, between two points along the
        // animal
        let colour = |m: &MeshBuf, c: Rgba, x: [f32; 2]| {
            let like = |k: &Rgba| k[..3].iter().zip(&c[..3]).all(|(a, b)| (a / b - 1.0).abs() < 0.2 || (a - b).abs() < 0.01);
            m.col.iter().zip(&m.pos).filter(|(k, p)| like(k) && p[0] > x[0] * LARGER && p[0] < x[1] * LARGER).count()
        };
        let all = [-1.0, 1.0];
        let piglet = built(Animal { size: 0.55, ..Animal::standing(Form::WildBoar) });
        let grown = built(Animal::standing(Form::WildBoar));
        assert_eq!(colour(&piglet, *pal.fauna.boar_stripes, all), 5 * 4);
        assert_eq!(colour(&grown, *pal.fauna.boar_stripes, all), 0);
        assert!(grown.pos.len() > piglet.pos.len() - 5 * 4);
        // the chital's spots, twelve to a side, and the white of its belly, throat, tail and ears
        let chital = colour(&built(Animal::standing(Form::Chital)), *pal.fauna.chital_white, all);
        assert!(chital >= 24 * 4 && chital < 24 * 4 + 90, "{chital}");
        // the tiger's stripes, six over its back and down either side, between its tail and its
        // chest
        assert_eq!(colour(&built(Animal::standing(Form::Tiger)), *pal.fauna.tiger_stripes, [-0.0108, 0.0072]), 18 * 4);
        // the Serengeti's coats: a zebra's foal striped as its mother, all but the black switch at
        // the end of her tail (a point of four faces), its 28 stripes over its body and neck and
        // the bands down its legs; a giraffe's calf patched as its mother, 48 patches over its
        // body and neck; and the hyena's spots, five in each of two rows down either side
        let zebra = |size| colour(&built(Animal { size, ..Animal::standing(Form::Zebra) }), *pal.fauna.zebra_stripes, all);
        assert_eq!(zebra(1.0) - zebra(0.6), 4 * 3);
        assert!(zebra(0.6) > 28 * 4 + 4 * 3 * 16, "{}", zebra(0.6));
        let giraffe = |size| colour(&built(Animal { size, ..Animal::standing(Form::Giraffe) }), *pal.fauna.giraffe_patch, all);
        assert_eq!((giraffe(0.55), giraffe(1.0)), (48 * 4, 48 * 4));
        assert_eq!(colour(&built(Animal::standing(Form::Hyena)), *pal.fauna.hyena_spots, all), 20 * 4);
        // Doñana's: the fallow deer's white spots, eight to a side, and the white line low on each
        // flank, in its summer coat and none in its winter one; the lynx's black spots, twelve to
        // a side and six over its back, the year round
        let fallow = |coat| colour(&built(Animal { coat, ..Animal::standing(Form::FallowDeer) }), *pal.fauna.fallow_white, [-0.0068, 0.0064]);
        assert_eq!((fallow(0.0), fallow(1.0)), (18 * 4, 0));
        assert_eq!(colour(&built(Animal::standing(Form::Lynx)), *pal.fauna.lynx_spots, [-0.0058, 0.0042]), 30 * 4);
        // the puma's kitten spotted black, three in each of two rows down either side, and none on
        // its mother's flanks
        let puma = |size| colour(&built(Animal { size, ..Animal::standing(Form::Puma) }), *pal.fauna.puma_dark, [-0.005, 0.0045]);
        assert_eq!((puma(0.6), puma(1.0)), (12 * 4, 0));
        // the collared lemming's black stripe down its back and its rusty collar on either side in
        // summer, and neither in winter, when it is white all over
        let collared = |coat| built(Animal { coat, ..Animal::standing(Form::CollaredLemming) });
        let (stripe, collar) = (*pal.fauna.collared_lemming_stripe, *pal.fauna.collared_lemming_collar);
        assert_eq!((colour(&collared(0.0), stripe, all), colour(&collared(0.0), collar, all)), (4, 2 * 4));
        assert_eq!((colour(&collared(1.0), stripe, all), colour(&collared(1.0), collar, all)), (0, 0));
        // the birds' marks: the lesser rhea's white spots, four to a side and three over its back;
        // the six eyes of the peacock's train, and none on his hen; the great bustard male's
        // white whiskers, two either side of his chin in spring and summer and none in winter
        assert_eq!(colour(&built(Animal::standing(Form::LesserRhea)), *pal.fauna.lesser_rhea_spots, all), 11 * 4);
        let peafowl = |male| colour(&built(Animal { male, ..Animal::standing(Form::Peafowl) }), *pal.fauna.peacock_eye, [-0.04, 0.0]);
        assert_eq!((peafowl(true), peafowl(false)), (6 * 4, 0));
        let bustard = |coat| built(Animal { coat, male: true, ..Animal::standing(Form::GreatBustard) }).pos.len();
        assert_eq!(bustard(0.0) - bustard(1.0), 4 * 4 * 3);
        // the turkey's tom spreads his fan when he stands with his head up, as wide as half his
        // length and more, and folds it to walk or to feed
        let tom = |stride, head| {
            let m = built(Animal { stride, head, male: true, ..Animal::standing(Form::Turkey) });
            let ((z0, z1), (x0, x1)) = (span(&m, 2), span(&m, 0));
            (z1 - z0) / (x1 - x0)
        };
        assert!(tom(0.0, 0.0) > 0.8 && tom(1.0, 0.0) < 0.4 && tom(0.0, 1.0) < 0.4, "{} {} {}", tom(0.0, 0.0), tom(1.0, 0.0), tom(0.0, 1.0));
        // and each mark a hair out from the side it is on
        assert!(LIFT > 0.0 && LIFT < 0.0002);
    }

    /// An animal of the trees sits in each of the forks of the trees it lives in (flora.rs
    /// `Form::perch`) as the showcase sets it there: the koala in the eucalypts', the Amazon's
    /// monkeys and its sloth in the matamatá's and the arapari's; out from the stem's middle by the
    /// stem and its own seat, facing out of the fork. Its back is against the stem, and nothing of
    /// the tree is in it (its limbs, the crown over it, the manna gum's ribbons of bark), at the
    /// sizes the catalogue grows the tree and the showcase draws the animal, however the tree is
    /// turned, watching or drowsing. A monkey's tail, hanging below the fork, is a box of its own,
    /// clear of the stem as it widens below.
    #[test]
    fn an_animal_of_the_trees_sits_in_a_fork_clear_of_its_limbs() {
        use crate::flora::{plant, Form as Tree, Plant};
        let pal = Palette::standard();
        let gums = vec![(Tree::SmoothGum, [0.9, 1.15]), (Tree::Stringybark, [0.9, 1.15]), (Tree::Peppermint, [0.85, 1.1]), (Tree::SwampGum, [0.8, 1.05])];
        let amazon = vec![(Tree::Matamata, [0.85, 1.1]), (Tree::Arapari, [0.8, 1.05])];
        let trees_of = |form: Form| if form == Form::Koala { gums.clone() } else { amazon.clone() };
        let mut all: Vec<Tree> = gums.iter().chain(&amazon).map(|g| g.0).collect();
        all.dedup();
        assert_eq!(all, Tree::ALL.into_iter().filter(|f| f.perch().is_some()).collect::<Vec<_>>());
        // (below this, in its own frame at size 1, a monkey's tail alone)
        const TAIL: f32 = -0.004;
        let mut tried = 0;
        for form in Form::ALL.into_iter().filter(|f| f.perches()) {
            let beast = |size: f32, head: f32| built(Animal { size, head, ..Animal::standing(form) });
            // its seat is its back, behind its feet
            assert!((span(&beast(1.0, 0.0), 0).0 + form.seat()).abs() < 2e-5, "{form:?}: its back at {}", span(&beast(1.0, 0.0), 0).0);
            for (tree, [small, large]) in trees_of(form) {
                let perch = tree.perch().unwrap();
                for (k, (s, size)) in [(small, 0.9), (small, 1.1), (large, 0.9), (large, 1.1), (0.5 * (small + large), 1.0)].into_iter().enumerate() {
                    for ((turn, head), &gap) in [(0.3 + k as f32 * 1.3, 0.0), (2.0 + k as f32 * 0.7, 1.0)].into_iter().flat_map(|th| perch.gaps.iter().map(move |g| (th, g))) {
                        let mut g = crate::trees::Greenery::default();
                        plant(&mut g, &Site::level(Vec3::ZERO, 0.0), &Plant { form: tree, size: s, tint: 0.4, turn }, &pal);
                        let heading = turn + gap;
                        let out = perch.stem * s + form.seat() * size;
                        let at = Vec3::new(heading.cos() * out, perch.high * s, heading.sin() * out);
                        // a point of the tree in the animal's own frame: x ahead of it, y up from
                        // its feet's origin, z across
                        let own = |p: Vec3| {
                            let d = p - at;
                            Vec3::new(d.x * heading.cos() + d.z * heading.sin(), d.y, d.z * heading.cos() - d.x * heading.sin())
                        };
                        let me = beast(size, head);
                        let split = TAIL * size;
                        let boxed = |low: bool| {
                            let pts: Vec<Vec3> = me.pos.iter().map(|p| Vec3::from_array(*p)).filter(|p| (p.y < split) == low).collect();
                            (!pts.is_empty()).then(|| (pts.iter().fold(Vec3::MAX, |a, &p| a.min(p)), pts.iter().fold(Vec3::MIN, |a, &p| a.max(p))))
                        };
                        let (body, tail) = (boxed(false).unwrap(), boxed(true));
                        let (lo, hi) = body;
                        // (the stem's corners may press a little into its back)
                        let in_box = |q: Vec3, (lo, hi): (Vec3, Vec3)| q.x > lo.x + 0.0007 && q.x < hi.x && q.y > lo.y && q.y < hi.y && q.z > lo.z && q.z < hi.z;
                        let inside = |q: Vec3| in_box(q, body) || tail.is_some_and(|t| in_box(q, t));
                        // the tree's corners, and its faces' middles and edges' middles
                        let mut hit = Vec::new();
                        for b in g.parts() {
                            let p = |i: u32| Vec3::from_array(b.pos[i as usize]);
                            for t in b.idx.chunks(3) {
                                let [a, c, d] = [p(t[0]), p(t[1]), p(t[2])];
                                for q in [a, c, d, (a + c + d) / 3.0, (a + c) * 0.5, (c + d) * 0.5, (d + a) * 0.5] {
                                    if inside(own(q)) {
                                        hit.push(own(q));
                                    }
                                }
                            }
                        }
                        assert!(hit.is_empty(), "{tree:?} at {s}, turned {turn}, a {form:?} of {size} (head {head}) in its fork: {} of its points in its boxes {body:?} {tail:?}, as {:?}", hit.len(), &hit[..hit.len().min(3)]);
                        // and its back against the stem: some of the stem a hair behind it
                        let near = g.evergreen.pos.iter().map(|p| own(Vec3::from_array(*p))).any(|q| q.x < lo.x + 0.0007 && q.x > lo.x - 0.0035 && q.y > lo.y - 0.012 && q.y < hi.y && q.z.abs() < 0.004);
                        assert!(near, "{tree:?}: the {form:?}'s back is not against the stem");
                        tried += 1;
                    }
                }
            }
        }
        // the koala in each of four gums, the Amazon's four in each gap of each of its two trees'
        // forks, at five sizes and two turns
        assert_eq!(tried, (4 + 4 * 2 * 3) * 10);
    }

    /// The cranes, the storks and the geese fly (Next 2 of Lexi's lists of 17 December 2026), and
    /// nothing else: each in flight is sound, its wings spread a fifth wider than it is long as it
    /// stands, a goose's two-fifths (its neck and its legs the shorter), and its wing tips raised
    /// with the beat and lowered with the downstroke; its legs trailing behind it make a crane or
    /// a stork in flight longer than it stands.
    #[test]
    fn the_cranes_the_storks_and_the_geese_fly_with_their_wings_spread() {
        let fliers: Vec<Form> = Form::ALL.into_iter().filter(|f| f.flies()).collect();
        assert_eq!(fliers, [Form::BarnacleGoose, Form::Crane, Form::SandhillCrane, Form::Sarus, Form::DemoiselleCrane, Form::CrownedCrane, Form::WhiteStork, Form::Marabou, Form::Jabiru, Form::Greylag, Form::CanadaGoose, Form::SwanGoose, Form::RedCrownedCrane, Form::BlueCrane]);
        for form in fliers {
            let flying = |beat: f32| built(Animal { flying: true, stride: beat, ..Animal::standing(form) });
            let standing = built(Animal::standing(form));
            let (back, front) = span(&standing, 0);
            let long = front - back;
            for beat in [-1.0, 0.0, 1.0] {
                let m = flying(beat);
                assert!(m.is_sound(), "{form:?} at {beat}");
            }
            let level = flying(0.0);
            let (z0, z1) = span(&level, 2);
            let goose = matches!(form, Form::BarnacleGoose | Form::Greylag | Form::CanadaGoose | Form::SwanGoose);
            assert!(z1 - z0 > if goose { 1.4 } else { 1.2 } * long, "{form:?}: wings {} against {long}", z1 - z0);
            // the wing tips: highest raised, lowest at the bottom of the downstroke
            let tips = |m: &MeshBuf| m.pos.iter().filter(|p| p[2].abs() > 0.8 * (z1 - z0) / 2.0).map(|p| p[1]).sum::<f32>();
            assert!(tips(&flying(1.0)) > tips(&level) && tips(&level) > tips(&flying(-1.0)), "{form:?}");
            let (x0, x1) = span(&level, 0);
            if !goose {
                assert!(x1 - x0 > long, "{form:?} in flight {} long against {long}", x1 - x0);
            }
        }
    }

    #[test]
    fn grazing_brings_the_head_and_its_ears_down_and_a_step_moves_the_feet() {
        // (the echidna's snout into the ground, a koala's head bowed as it drowses; a hop is in
        // the air and on the ground by turns)
        for form in Form::ALL {
            // as many faces either way: the ears and the antlers go down with the head (the
            // turkey's tom and the capercaillie's cock fold their fans to lower theirs, so it is
            // their hens' that are counted)
            let male = !matches!(form, Form::Turkey | Form::Capercaillie);
            let up = built(Animal { male, ..Animal::standing(form) });
            let down = built(Animal { head: 1.0, male, ..Animal::standing(form) });
            assert_eq!(up.pos.len(), down.pos.len(), "{form:?}");
            if form == Form::Echidna {
                // its head is lower than its back: the tip of its snout goes from over the ground
                // down into it
                let tip = |m: &MeshBuf| m.pos.iter().copied().max_by(|p, q| p[0].total_cmp(&q[0])).unwrap()[1];
                assert!(tip(&up) > 0.0 && tip(&down) < 0.0, "{form:?}: its snout at {} and {}", tip(&up), tip(&down));
            } else if matches!(form, Form::Wildebeest | Form::Buffalo | Form::Elephant | Form::Hippo | Form::Gaur | Form::SlothBear | Form::Bison | Form::Wisent | Form::MuskOx | Form::BrownBear | Form::BlackBear | Form::Sheep | Form::Cattle) {
                // one that carries its head no higher than its back (the wildebeest's shoulders,
                // the buffalo's hump, the elephant's and the hippo's backs, the gaur's ridge, the
                // sloth bear's mane, the bison's, the wisent's and the musk ox's humps, the brown
                // bear's hump, the black bear's back, the sheep's fleece and the cow's level back):
                // the lowest of it ahead
                // of the shoulders comes down to the grass, the elephant's trunk to the ground
                let low = |m: &MeshBuf| m.pos.iter().filter(|p| p[0] > 0.55 * span(m, 0).1).map(|p| p[1]).fold(f32::MAX, f32::min);
                assert!(low(&down) < 0.004 && low(&down) < 0.4 * low(&up), "{form:?}: {} grazing, {} watching", low(&down), low(&up));
            } else {
                // the highest point ahead of the shoulders comes down
                let top = |m: &MeshBuf| m.pos.iter().filter(|p| p[0] > 0.4 * span(m, 0).1).map(|p| p[1]).fold(f32::MIN, f32::max);
                assert!(top(&down) < 0.75 * top(&up), "{form:?}: {} grazing, {} watching", top(&down), top(&up));
            }
            let at = |stride: f32| built(Animal { stride, male, ..Animal::standing(form) });
            let feet = |m: &MeshBuf| m.pos.iter().filter(|p| p[1] < 0.0).map(|p| p[0]).collect::<Vec<f32>>();
            if form.perches() {
                // one that sits in the trees never walks, and is drawn the same at any step
                assert_eq!(at(1.0).pos, up.pos, "{form:?}");
            } else if form.hops() {
                // in the air between pushing off and landing, on the ground at either; pushing off,
                // what is on the ground is behind where it lands
                assert!(span(&at(-0.55), 1).0 > 0.0 && span(&at(0.55), 1).0 > 0.0, "{form:?} never leaves the ground");
                assert!(span(&at(-1.0), 1).0 < 0.0 && span(&at(1.0), 1).0 < 0.0, "{form:?} never lands");
                let mean = |v: Vec<f32>| v.iter().sum::<f32>() / v.len() as f32;
                assert!(mean(feet(&at(-1.0))) < mean(feet(&at(1.0))) - 0.004, "{form:?}");
            } else {
                // a step reaches further fore and aft at the feet, and changes nothing above the legs
                let reach = |v: Vec<f32>| v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min);
                let stepping = at(1.0);
                assert!(reach(feet(&stepping)) > reach(feet(&up)) + 0.002, "{form:?}");
                assert_eq!(span(&stepping, 1).1, span(&up, 1).1, "{form:?}");
            }
        }
    }
}

