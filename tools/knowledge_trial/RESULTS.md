# When news travels faster · findings

**Build the shared delivery system. Keep separate rules for acting on a report.** The most interesting result is that speeding up a single kind of news can work differently from speeding up everything. A brewer may learn a recipe sooner, while the same improvement in communication changes the market for beer.

These are thirty-year histories from the actual game on five settled Matter islands, seeds 7, 5, 11, 17 and 39. All start with the game's own warm-up. Every service below uses the same survey rule. [How to rerun and interpret the measures](README.md).

## One change to every route

| Service | Shipment value with no margin | Recipe years | Town and method pairs ever producing | Successful surveys | Mineral finds subsequently mined |
|---|---:|---:|---:|---:|---:|
| Quarterly carriers | 17.21% | 616 | 69 | 415 / 13,209 | 73 |
| Monthly post | 9.35% | 652 | 61 | 410 / 13,198 | 60 |
| Instant news | 0% | 671 | 66 | 405 / 13,088 | 60 |
| Carriers until 1760, then instant | 3.49% | 805 | 74 | 465 / 13,358 | 76 |

A recipe year counts a year in which a town outside the place of invention knows enough to consider starting a works with the new method. A successful survey can reveal two minerals. Each mineral on a square counts separately in the last column. A site must yield new output after being found.

**What happens when the service changes during play?** The ten years before the switch matched the carrier histories across all recorded annual measures. In 1760 the share of shipment value going to destinations that no longer covered cost was 14.67% under carriers and zero under instant news. By the end of 1769, 21 town and method pairs had produced with a new method after the upgrade, against 13 under carriers. The surveyors had found 331 promising squares against 332. The three responses run on very different clocks.

## What moved each result

**Trade.** Monthly post cut the share with no margin on every island. With instant quotes alone the share fell to zero by construction. The surprising part was volume. With all news instant, the value shipped fell from 181.3 to 110.5 million across the five islands and fell on every island. Stale prices can send carts after yesterday's opportunity. This measure checks the margin implied by prices at dispatch. The game does not follow each parcel through resale.

**Production.** On seed 7, Mallowthorpe discovered steam brewing in 1766 under all four services below. Garthorpe then followed four different paths.

| What reached Garthorpe immediately | Eligible | First output |
|---|---:|---:|
| Nothing beyond local news | 1770 | 1771 |
| Technical reports only | 1767 | 1768 |
| Price quotes only | 1771 | 1772 |
| All three | 1768 | 1769 |

In the instant and carrier histories, 39 cases matched on seed, method, invention year, origin and receiving town and produced in both histories. With instant news, 32 started sooner, three tied and four were later. With immediate technical reports alone, 52 of 68 matched pairs started sooner, 14 tied and two were later. The median gain was two years in each comparison. This comparison selects methods that survived to production in both histories. The full totals above show why earlier adoption need not mean more adopters by 1779.

**What counts as teaching?** Instant technical reports alone yielded 765 recipe years. Letting towns keep studying old reports between carrier visits yielded 731. Ordinary carrier teaching yielded 616. Much of the apparent benefit depends on the assumption that a fresh delivery creates an opportunity to learn. A copyable recipe and a skill that requires a visiting craftsperson deserve separate treatment.

**Prospecting.** Carriers changed 10,472 of 13,209 site choices relative to the same prospectors using only their own field notes that day. On 349 occasions the chosen site hit when the alternative was dry. On eight the reverse happened. An unchosen square can come up again, and the surveyor's own notes were accumulated while following outside advice. Subtracting these figures would badly overstate the lasting benefit.

The separate histories that used local surveys throughout found 87 promising squares in the first five years, against 103 with carriers. By year thirty the totals were 401 and 415, with 71 and 73 productive mineral finds respectively. Speeding up survey reports alone gave 413 hits and 74 productive mineral finds, close to the carriers' 73. Speeding up quotes alone gave 58 productive finds. The number of finds that pay for mining depends on the wider economy. In particular, the drop to 60 with instant news cannot be explained simply by prospectors receiving worse advice.

## Where the evidence stops

* The real income measure rose 1.33% on average with instant news and fell on two of five islands. Instant quotes alone reduced average income by 0.81%. In the five ordinary settled checks, instant news reduced average income by 1.47%. These are small, path-dependent samples. There is no reliable welfare prediction here.
* Timing of adoption also changed on the two Matter landfall starts. Recipe years went from 72 with carriers to 103 with instant news. The ordinary settled checks went from 603 to 1,044. These worlds are separate sensitivity checks.
* The stock CLI, instrumented control and instant mirror on seed 7 produced identical monthly CSV files. The different-order replays agreed. No money drift was detected. Negative merchant purses and occasional coal-book discrepancies occurred in the original game and in experimental histories. They remain unresolved.
* An audit found disused pre-1750 workings with past output. The corrected observer compares output against the cumulative amount at the moment of discovery. The full rerun left economic histories and adoption dates unchanged. The model still allows rediscovery of abandoned workings.
* The system only changes domestic information. Foreign contact retains its original rules. There is no capital cost of communication and no labour cost for surveys. The agents have no private information within a market. The game does not yet invent the faster service.

## Next change worth testing

Let a printing press or post office in one town increase publication frequency on its outgoing links. Keep freight unchanged. Give a receiving town permanent access to printed instructions, then let its own workshops learn by doing. Retain the date on quotes and the source of every geological observation. Test whether a connected town sees benefits before its equally distant neighbour with no service. This would give the player a reason to care about where a communication technology appears.
