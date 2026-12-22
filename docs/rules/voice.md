# Laws by voice

How a law left to Automatic comes when there is no book to say when: those with a voice weigh last year's books, and a change that keeps its support for some years is made. Pieces 5 and 6 of [designs/politics.md](../designs/politics.md), a first cut. Code: `voice.rs` (crates/isostate-core/src/voice.rs), called from `purse::close_year`; the sheets it weighs are the Laws tab's, `laws::sheet_for` ([laws.md](laws.md)).

## The setting

`state.voice`, on the Laws tab as **Laws come: By the book / By voice**. By the book is the game as it was: the book of acts meets the schools and the pension on its conditions from 1900, the university follows history's share, and the rent dividend, the tax base and poor relief stay at none, pay and none ([state.md](state.md)). Nothing of this page runs, and the golden games are unmoved. By voice, every law left to Automatic is weighed as each year closes, and the book of acts is not read. A law the player has set by an edit is the player's, and is not weighed. While an edit holds it, the voice holds the edit's answer, so a law given back to Automatic goes on from the answer in force and not from the one the voice held before the edit (`weigh`; `a_law_given_back_to_automatic_goes_on_from_the_answer_in_force`; mended 21 December in laws-truth).

So that the three laws that had no book (the rent dividend, the tax base, poor relief) can be left to the voice, each has an Automatic answer now, and it is where a game begins. Under the book it is what they were: none, pay, none. A game saved before reads them as Automatic and plays the same.

## The vote

`state.vote`, on the Laws tab as **The vote**: who has a voice. Four answers, each a voice between nothing and one for each of the game's two groups ([laws.md](laws.md): the workers, the owners):

| Answer | Owners | Workers | England |
|---|---|---|---|
| Owners | 1 | 0 | after 1832, one grown man in seven, all of property (see below) |
| Town householders | 1 | 2/7 × the workers' share in towns | after 1867, two men in seven in England and Wales |
| Householders | 1 | 2/3 | after 1884, two men in three in England and Wales |
| Everybody | 1 | 1 | all men from 1918, all women from 1928 |

Sources: "Reform Act 1867", Wikipedia, read 21 December 2026: before the act one million of the seven million grown men in England and Wales could vote, and the act doubled the number. "Representation of the People Act 1884", Wikipedia, read the same day: two grown men in three in England and Wales had the vote after it. "Representation of the People Act 1918", Wikipedia: all men over 21. "Reform Act 1832", Wikipedia, gives the vote after it as about 7% of all people; the one man in seven is the 1867 page's count before that act.

The game has no middle class. The one man in seven of 1832 were men of property, the £10 householders among them, and in the game property is the owners'. So the owners' answer gives the workers no voice, and the counts of 1867 and 1884 are laid on the workers alone. Under the town householders, the voice of 1867 is given to the workers in towns (`State::urban_pop`), the national share laid on them all: in 1867 the new voters were the boroughs' householders, and what share of a borough's men that was is a number not opened here.

Left to Automatic, the vote starts at the owners and is weighed as below.

## The weighing

As each year closes (`purse::close_year`, once the year is put away and before next year's laws are read):

1. **The steps.** For each law left to Automatic, the answers one step from the one the voice holds, in the order of the chips (a school of six years steps to none or to nine).
2. **Each step's sheet.** Last year's books read as if the step had been in force: piece 2's sheet, the same the Laws tab shows in the step's tooltip. Each group's net, a head, over its income a head is the share of its income the step would have given (above nothing) or cost (below). A group a farthing a head leaves neither for nor against counts nothing. The workers' income is their pay, dividends, the fund's dividend, new money, pensions and relief; the owners' is what the books paid them (`IslandYear::to_households` and `to_landlords`).
3. **Support.** Over the two groups, voice × people × that share. It is the count of voters, each weighted by how much of their income the step moves.
4. **The span.** A step whose support is above nothing has held one year more; one at or below nothing goes back to none. A step that has held `SPAN` years running is made: the voice's answer moves to it, and both steps of that law start again from none. Where both of a law's steps reach the span at once, the one with more support is made. A law moves one step in a year at most.
5. **In force.** The answer is read as the year closes and takes force on 1 January, as the state's laws do. The rent dividend's part, which the month reads from the parameters (`Params::rent_part`), is set into `Params::rent_voice` by `voice::mirror` (`sim::end_year`, after the purse).
6. **The news.** In January: the law and its answer, "carried by vote" or "cut back by vote", who outvoted whom, and what last year's books said each group would gain or lose. The law's row says the year and By voice.

The first schools act by voice is entered among the book's acts too (`purse::Act`), so that the university is founded after it as under the book.

## The vote, weighed

Left to Automatic, those with a voice weigh widening it by one step (design, section 3; Acemoglu and Robinson 2000, from memory: the vote was widened when giving way was cheaper than holding out):

- **What holding the voiceless down cost them last year**: the people who sailed (`State::pp_emigrants` over the year) and who died of a dearth (`AgesYear::dearth_k`), each taking a worker's share of the owners' income with them (the owners' income over the workers). A worker gone is a tenant and a hand gone, rent and profit lost.
- **What giving way would cost them**: the first step the wider vote would carry and the present one does not (of the steps weighed this year, the one with the most support under the wider voices), and what its sheet would have cost those with a voice now, each group's loss times its voice. Nothing, if the wider vote would carry nothing.
- **The widening.** Where the first was more than the second, the widening has held one year more; else it goes back to none. At `SPAN` years it is made, and the News says how many sailed or starved and what each side cost.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `SPAN` | 4 years | how long a step's support must hold | the mean of three of Britain's spans from first bill to act, rounded: the first reform, March 1831 to June 1832 (1 year); ten hours, Ashley's amendment of 1844 to the act of 1847 (3); the pension, the bills from 1900 to the act of 1908 (8). Wikipedia's "Reform Act 1832", "Factories Act 1847" and "Old-Age Pensions Act 1908", read 21 December 2026. Which year counts as the first bill is a choice, and the span with it |
| `TOWN_HOUSEHOLDERS` | 2/7 | the town workers' voice under the town householders | England and Wales after 1867 (above) |
| `HOUSEHOLDERS` | 2/3 | the workers' voice under every householder | England and Wales after 1884 (above) |
| the farthing | 1/960 £ a head | less moves nobody | the Laws tab's, picked by hand ([laws.md](laws.md)) |

## What it leaves out

- **Strikes and riots.** The voiceless weigh only by leaving and by dying. A strike or a riot costs those with a voice through the works and the month's market, which is another builder's.
- **Hunger's closed works.** A works that shuts because its town went hungry is not counted against holding down: the books do not say why a works closed.
- **A middle class.** Two groups, so the vote of 1832 is the owners'. The clerks, shopkeepers and masters the reform acts first reached are not in the game.
- **Persuasion, parties and the bill.** Support is each group's own gain, read off last year; nobody argues, bargains or trades a vote. That is the design's small view.
- **What a voter weighs against tomorrow.** A step is judged by one year's books. A school costs the workers their children's wages now; what the schooled earn later is in no sheet.

## What must stay true

- By the book, nothing moves: the golden games (`tests/golden_game.rs`), and the voice is empty (`tests/voice.rs`).
- A step is made only after its support has held `SPAN` years, and a law's steps come a span apart (`a_step_is_made_only_after_its_support_has_held_for_the_span`).
- A law the player has set is never weighed, and a vote the player holds is never widened.
- Under the owners alone, nothing that costs the owners is carried.
- A game saved by voice opens and plays on the same: the setting and the vote in the parameters, the answers, the years held and the acts in `State::voice` (layout 28).
