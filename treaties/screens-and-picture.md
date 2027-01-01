# Treaties: Screens and picture

For whoever works on `screens`, `scene`, `draw`, `drawn`, `record`, `ui` or `views`: what is shown, where it stands, what it is called, and figures that are only for the eye.

## Pages, cards and names

| Matter | Settled |
|---|---|
| **Two parts with a card for one thing** (16) | `world` joins their blocks, the owner of the thing first |
| **How wide a flow or a disc is** (27) | Written in `KeyCard::sizes`, not in `KeyCard::unit` |
| **What the land is called** (76) | `Land::names` gives every river, lake, bay, headland, island, summit and country of a region its name, and the region its own. It is worked out from what never changes about a land, when the land is cut or fetched, and is never kept. `towns` names places after rivers and puts these names into the reasons of towns; `scene` writes them on the map; `screens` puts them on cards, in the box that finds and at the head of the paper |
| **How large a piece of news is** (134) | `record/scale.rs` alone says it, in one measure for all: the people a thing touches beside all people of the country, or its coin beside all coin. So whoever tells something says how many (`Arg::Number` with `Unit::Count`, the people first) or how much (`Arg::Coin`, what is lost behind what was owed), and a new kind that can be counted has a line there. `Happening::weight` says how large a thing is beside others of its kind, for the stories of towns and works, and puts nothing in the paper. When a month is over the record adds up its small sales of land, small failures and dealers who come and go by town (`record/heaps.rs`), so nobody may look for one of them in it later |
| **Names that the player gives** (135) | Towns, villages, works and firms carry theirs on the board, and their parts change them. For everything else `EditWhat::Rename` changes nothing in the world, which only says that it was done; the screens read the name from the list of edits (`screens/src/given.rs`) |
| **What a good usually costs** (287) | `Record::steady_prices`: the price in the middle of all years of a good in the whole region, with the rise of all prices (`price_level`) taken out of each; with fewer than three years the last months count as well. Goods are ranked and drawn by it times how much there is, so that one mad price moves nothing. It is for the screens: nothing in the economy goes by it |
| **What demand is** (288) | What was used here, and what those asked for in vain who would have used it here (`WareLine::users_lack`: at what it went for, or for what has a price of the day before that climbed). Not what merchants would carry off, whose customers are counted in their own town, and not what is only to fill a store. What is gone as it is sold (a play, a haircut, electricity) counts as used where it is sold and not sent on, in `used` as in `demand`; the board itself (`WareLine::used`) does not know it, and whoever reads the board for a page or a graph asks `Sight::used`. Supply, demand and `balance` are of twelve months: a month times twelve makes every harvest a glut and every other month a dearth |

## The picture

| Matter | Settled |
|---|---|
| **Rain and snow in the picture** (25) | `screens` puts the month's rain and snowfall into `Sun::rain` and `Sun::snow` (`pages::sky`): the mean of the land round the place looked at, as far as one sees, or the light of the whole picture leaped at every boundary of a tract |
| **Sharp letters** (26) | `Painter::dots` says how many dots a point has; `screens` hands it to `Ui::dots` before each picture |
| **Who is at work on the land** (102) | `fields` writes every night, for the picture alone, what was done on each crop of each tract today, by how many people and teams (`Board::afield`; a tract on which nobody sows or reaps once a week, for there one day is like the next), and what the farms of a town have in their yards and with what they work (`Board::yards`). The hours are those by which the crop was sown and reaped, and of what is meant for a crop only the part on which it stands is drawn as sown (`Standing::stands`). `scene` says on which field: the fields of a tract have an order for good, each part of the ploughland its place in it (`Standing::part`), and the work goes from one to the next. One drawn figure is one of those people and one drawn team one of those teams, up to a budget for each field; a sprayer and a threshing set, which are through in a day, are drawn three and four times as often as they are there. Nobody who decides anything reads these pages, and what they do not say is not drawn: there is no week of shearing, because the wool comes in all the year |
| **Which patch is seen where, and how high the eye stands** (218) | `scene` says which patch is to be seen in which square of the ground (`Stage::parts`): no two of these squares lie over one another, and one is never smaller than an eighth of the side of its patch. Of a spot out of view it may say nothing; for an eye that turns there before anything is ready it names the largest patches (`Stage::under`), and `draw` shows their ground wherever nothing else lies, so that nobody looks into a hole. How they change places is the business of `draw` alone, and it takes a quarter of a second; a picture by command shows none half there. The screens say before each picture where the eye is going (`Stage::heads_for`). Whoever reckons where something is on the window (names, clicks, sounds, the drawing) takes the height the eye stands on from `Stage::stands_on` (`Stage::stands_at` for the eye of the last look), for it follows the ground softly, beyond the edge of the region stays as high as the rim, and is lifted over a hill through which the eye would go on its way. Whoever moves an eye or sets one lets it look down at least as steeply as `Stage::least_tip` says where it comes to rest, or it stands within a hill. Whoever cuts the land open tells the stage (`Stage::cut_open`), for what lies before the cut has no names and stands in nobody's way |
| **How a road comes over a motorway** (239) | The ways know a node and a line, and nothing of slip roads. What a junction looks like is worked out by `scene` alone from the lines (`things::junctions`), and `things::course` gives every road the height that it needs there, for whoever draws it, drives on it or stands beside it. Nobody moves a line for it |

## Binding here, and written elsewhere

* *A post* (47), `towns-and-houses.md`: whoever lists towns asks `TownLine::is_town`.
* *A save of another form* (77), `general.md`: what is said of a save that cannot be read.
* *Ways the player draws* (84), `ways-and-water.md`: what is shown of a way that the player draws is what is laid.
* *Of which day a figure is* (133), `general.md`: of which day a figure on a page is.
* *Half-built rows* (140), `towns-and-houses.md`: half-built rows are drawn as far as they had come.
* *Where a number comes from* (164), `general.md`: where a number in the facts comes from.
* *Gaps in prices* (175), `trade-and-carriers.md`: the page of a good says why nobody brings it.
* *A house on the land* (176), `towns-and-houses.md`: one drawn farmhouse for each that stands.
* *How a works came about* (217), `works-and-founders.md`: the lines on a works' card.
* *Coin that lies still* (285), `money-and-banks.md`: coin that lies still.
