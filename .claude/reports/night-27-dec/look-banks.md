# look: banks

## The story

In 1750 two towns had a bank with 10,000 pounds of its own; the law that capped interest at 5 in 100 held until Stella lifted it on day 481 (27 April 1751), so every later rate rests on that edit. The secured loan rate then went from 6.5 in 100 (1751) to 16 (1759) and 19 (1777), because bankers add the inflation people expect, which stood near 8 in 100. From 1756 to 1800 nearly all new silver went to the banks and lay there: 40 to 57 million pounds were told as deposits, only 0.3 to 2.6 million were lent, and savers got 0.1 to 0.6 in 100. The country banks kept their balance with one great house, whose doors shut twice for a trifle: on 19 March 1769 with 26.2 million owed and 1,130 pounds lacking (it reopened after 23 days), and on 22 September 1792 with 19.7 million owed and 31,665 lacking. From 1792 the state borrowed, some 21 million by the 1830s, almost all of it from two banks in its own town, Windheath (banks 41 and 94). Those two paid savers 5 to 11 in 100 out of the state's interest, and that spread down to every country bank. From 1810 on 11 to 17 in 100 of the banks shut their doors in a usual year, nearly always for want of coin and not for losses, and most reopened after about nine months. In the same decades bank 41 put 1.68 million into small banks that kept losing it and still counted all of it as its own, so by December 1843 it was really some 487,000 pounds short while it told of 909,000 of its own. On 13 October 1851 a small bank at East Teakclearing shut for want of coin. Its part owner, bank 95 at Edraspring, lost 50,600 pounds that month, savers ran, and it shut on 28 December. Bank 41 then wrote off what it had put into bank 95 (467,000 pounds lost in that month) and shut on 31 December with 18.2 million owed. It took its 5.3 million out of bank 94 mostly in bank 94's own notes and shared those out, so 94 (sound, but with 5,266 pounds of coin) shut on 16 March 1852 and some twenty country banks shut in the same fortnight. On 29 January 1853 bank 75 at Hollowferry shut over 4,451 pounds of claims; bank 41 lost about 1.26 million by it, every bank that waited for 41 lost a ninth of its claim, and the second wave came from March to June 1853. By June 1854 71 of 79 banks had their doors shut, 8.9 million of other people's savings lay behind them, 6 of 76 towns had an open bank, prices had fallen by 24 in 100 since late 1851, and hands in works were as many as before.

## stakes-at-face-value: A bank that puts money into another bank counts it at full value for ever, however much of it is lost, and writes all of it off on the day the other one shuts, even if that one is sound; this set off both waves of the crash.
(fault, severity 4, cause proven; known: new; the comment at till.rs:129 states it as intended)

**Evidence.** State of 31 December 1843 (banks_20.py, banks_27.py): bank 41 of Windheath had 1,679,744 pounds in 11 other banks, 961,025 of it in bank 75 in 21 payments, while bank 75 owned 80,454. By what those banks really owned the stakes were worth 283,676. So bank 41 told of 909,308 of its own and really lacked about 487,000, ten years before it fell. All banks together told of 3.02 million and had 0.23 million. Dominoes (banks_11.py, 17, 21, 22, 35): bank 105 shut on 13 October 1851 with 23,800 of its own; its part owner 95 lost 50,600 that month, while borrowers who failed cost it under 3,000. Bank 95 shut on 28 December 1851 with 186,000 of its own, and bank 41 was 291,756 short three days later after losing 466,851 in the month. Bank 75 shut on 29 January 1853 with 34,800 of its own, over claims of 4,451, and bank 41 fell from 382,000 to minus 880,000 by the end of February. Seen live: 1843.world lived to 24 January 1844 (other/banks_stake116.txt): when bank 116 shut on 15 January with 42,728 of its own, bank 95 fell from 128,000 to 81,708 at its next count (it had 34,985 in 116). On the last day bank 41 counts no stakes at all, though it still holds 95 in 100 of bank 73, 86 of bank 86 and 84 of bank 75.

**Cause.** banks/src/till.rs:129-134 adds what was once paid in to what the bank owns as long as the shares exist. banks/src/fail.rs:95 (stakes_lost), called from lib.rs:237 on every BankStopped, takes all of it off at once, whatever that bank still owns, and does not put it back when it reopens. Balances at shut banks are valued by what the house could pay (would_pay, till.rs:621); stakes are not.

**In main.** Yes. The crates banks, books and cost are the same line for line in main (0.17.1) and in piece/as-many-as-eat (diff gives 0 lines).

**Next.** Value a stake every week at its share of what the other bank owns by its own count, open or shut, and let it recover when that bank does. Then losses arrive month by month and the parent's lending slows long before it is hollow.

## parent-pours-without-asking: A bank that has lost its capital asks for new money every month, and the richest bank it knows pays each time without asking what became of the last payment.
(fault, severity 4, cause read_in_code; known: new)

**Evidence.** Bank 41 paid 21 times into bank 75 by 1843, 961,025 pounds into a house that wants to own 85,255; 9 times into bank 69 (307,079) and 4 times into bank 95 (192,581). In 1851 bank 95's own capital was refilled from 28,000 to 176,000 (January to February) and from 21,000 to 186,000 (October to December), and the savers took it out at the counter in the same weeks. Bank 75 had learnt by 1843 to lose 26 in 100 a year on safe loans, and its yearly losses add up to 1.4 million by then. So the state's interest went through bank 41 to the borrowers of bank 75 who did not pay, mostly the farms of Hollowferry, who failed 45 times. (banks_20.py, 22, 32)

**Cause.** banks/src/found.rs:216-262: when a bank owns less than half of what was put in, put_in is set down to what is left (line 223), so it lacks capital again and asks again. with_coin_to_spare (line 267) picks whoever can give most, a quarter of what it has free or owns (line 273). What the bank earns or has lost is shown to families in the Call::Stake and is not looked at by a bank that pays.

**In main.** Yes, the code is the same in main and in the branch.

**Next.** Let a bank that is asked judge the stake like any other buyer of a share: by what the owners of that house got (owners_got) and by what it has itself lost there. A house that nobody will refill should be wound up.

## rates-are-a-ceiling: The steady loan rate is not a price that lenders and borrowers meet at: it is the most that a banker lets himself ask, which is what partners would ask plus expected inflation.
(fault, severity 4, cause proven; known: In part: OPEN.md near line 1002 leaves open whether bankers with idle coin should ask less. That the rate is the ceiling nearly everywhere is new.)

**Evidence.** In December 1843, 36 of the 50 banks that asked anything lent less on each thing than usual, which happens only when the ceiling binds, and half of all asks lay between 1.1 points under and 0.2 points over (what partners ask in that town + expected inflation) (banks_24.py, 25, 37). Take expected inflation off and the secured rate is flat at 12 to 13 in 100 from 1776 to 1852; its fall from 19 (1777) to 10.5 (1843) is all expected inflation going from plus 7 to minus 1.5 (banks_23.py). Trial: with the clerk's cost of a loan cut to a tenth on 1843.world, bank 9 of Eelwaters still asked 10.13 in 100, to the last digit. With 27 million idle in 1760 the great bank of Windheath did not ask less.

**Cause.** banks/src/lend.rs:297 most_asked = the legal limit or cost::partners_ask + dearer (cost/src/lib.rs:214), whichever is less. partners_ask is the patience of families, given as 10 in 100 (cost/src/given.rs:18, chosen on 19 December), plus what they have learnt to lose. The ask itself is a sum of costs (lend.rs:201-240); a full till takes nothing off it, and no banker asks less to get custom. Learnt losses are so high (8 in 100 for the middle bank) that the sum passes the ceiling nearly everywhere.

**In main.** Yes, the same code.

**Next.** Coin that lies idle earns nothing and a banker knows it: let him go down towards at_least as long as his till is full and nobody comes, as any seller with full shelves does. Then the ceiling matters only after a crash. And find why safe loans lose so much, since that is what lifts the sum to the ceiling.

## state-is-the-borrower: The banks lived on one borrower: in 1843 three quarters of all bank loans were owed by the state, to two banks in the town where it sits, and no limit held for it.
(fault, severity 4, cause read_in_code; known: new as a whole; keeps_with is discussed in OPEN.md line 299)

**Evidence.** State of 1843 (banks_07.py, 27): banks were owed 20.4 million, 15.6 of it by the state on 1,956 loans at 13 in 100 in the mean, never a payment missed. Its lenders are banks 41 and 94, and those two held 77 to 79 in 100 of all that banks had lent in 1830 and 1840. Bank 94 owned 0.94 million and had lent 8.06, nearly all to the state, out of 7.14 million that bank 41 kept with it; bank 41 in turn held 20.1 million of other banks' balances. Bank 94 paid 8.9 in 100, bank 41 5.4, country banks 3 to 5. The state had 2.05 million on deposit, 1.96 of it at bank 41, while it paid 12 to 13 in 100 on its debt.

**Cause.** Loans against taxes are free of the limit of a quarter of own capital to one name: rooms is empty at lend.rs:157 and papers.rs:142 skips the limit. The state bids only at the loan market of its own town (state/src/treasury.rs, borrow), so only the houses there can lend to it, and the country's idle coin reaches it through keeps_with (till.rs:458), which puts all of a bank's balance with the single largest house it knows. It pays the same ceiling as everybody.

**In main.** Yes. The crate state is the same in main; the branch differs in 23 lines of state, which I did not judge.

**Next.** Government stock that anybody in any town may buy and sell, families, merchants and country banks alike. That spreads the debt, lets the state borrow at what its record deserves (England paid 3 to 5 in 100, from memory), and gives banks something they can sell in a run.

## no-market-for-loans: Sound banks shut all the time because nothing they own can be turned into coin; no bank can sell or pledge a loan or a state debt.
(missing, severity 4, cause read_in_code; known: new; the design has no word on it that I found)

**Evidence.** Of 699 times that doors shut, 633 were for want of coin with nothing lost to savers (banks_30.py). It hit 11 to 17 in 100 of all banks in a usual year from 1810 to 1849. The 592 that reopened had been shut for 288 days in the mean; bank 103 shut 29 times. Bank 94 had 638,000 pounds of its own at the end of March 1852 and 5.5 million of loans, mostly to a state that always paid, and shut on 16 March because it had 5,266 pounds of coin when it was first asked in vain in January. In England about one country bank in ten failed in the crisis of 1825 and far fewer in usual years (from memory).

**Cause.** A bank in need can only send for its balances at other houses (till.rs:471 fetch) or wait; after 60 days of claims in vain it shuts (fail.rs:108 WAITED, 453). Loans pass from bank to bank only when a house is wound up or merged. There is no lending between banks against a pledge and nobody who lends in a run.

**In main.** Yes, the same code.

**Next.** Let a bank sell or pledge good loans and state debt to a house or a family with idle coin, at a discount that rises with the haste. A lender of last resort could later be an idea or a law that somebody has to found.

## paid-in-the-other-banks-notes: A shut bank fetched 5.3 million from the next great bank in that bank's own notes and shared these out as if they were coin; that carried the crash to the whole country.
(fault, severity 4, cause read_in_code; known: new)

**Evidence.** Month by month (banks_37.py): what bank 94 owed on deposits went from 5.89 million (November 1851) to 0.58 (January 1852), and its notes from 0.11 to 4.52 million in the same weeks, while it had 5,266 pounds of coin on 12 January. In January bank 41's debts fell from 17.9 to 8.8 million, paid out largely in this paper. From 12 to 25 March 1852 22 banks shut, 94 among them, nearly all 'for want of coin'. Notes told for the whole region: 2.2 million in November, 8.4 in January, 2.1 in March.

**Cause.** Fetching a balance (BookAct::Settle, through books/src/notes.rs:153 hand) pays first in the payer's own notes as far as it may write any, since both houses are in one town where these pass. That limit is set as ready coin over the share usually asked in a month, less deposits (till.rs:215), so it jumps up as soon as a large deposit is taken out. The shut bank then reads its till by coin(), which counts other banks' notes (fail.rs:542), and pays its dividend out of it.

**In main.** Yes, the crates books and banks are the same.

**Next.** A bank that calls its balance home wants metal, as savers do who come out of fear (cost/src/saving.rs, fetches, asks for coin and not paper). And a deposit that turns into a note is as much a promise as before: the limit on notes should count both.

## venture-loans-died-of-a-hundred-pounds: Banks stopped lending on new works for good because the clerk's cost is reckoned on a loan of 100 pounds for ever, while wages rose elevenfold in coin.
(fault, severity 4, cause proven; known: In part: OPEN.md line 380 sees that thirty hours of a clerk are more than five in a hundred of a small loan. That inflation closes ventures for good is new.)

**Evidence.** Banks that ask a rate for ventures: 43 in 1772, 16 in 1790, 4 in 1820, 1 to 10 a year after 1825 (banks_25.py), so the venture rate in the figures is that of one bank or a few. In January 1844 the clerk alone made up 14.5 to 19 in 100 of every venture ask, and the ceiling was 10 to 14 (other/banks_follow1843.txt). Trial on 1843.world with banks::given::LOAN_USUAL=1000: bank 9 of Eelwaters offers venture loans at 10.1 in 100, and without it none (other/banks_loan1000.txt, banks_loan100.txt). Families still lend on ventures (18,957 loans, 2.2 million, in 1843, against 113 loans and 0.2 million of banks), so new works are not without any credit.

**Cause.** banks/src/lend.rs:227 divides the hours for one loan (150 a year for a venture, 30 for a safe one) by LOAN_USUAL = 100 pounds (given.rs:109), a sum of money that never moves, and asks that share of large loans as well. A loan of 10,000 pounds would cost the clerk 0.14 in 100 and is priced at 14.

**In main.** Yes, the same code.

**Next.** Ask for the papers in pounds and for the coin in a rate, so that a large loan pays little for the clerk. Look through the givens for other sums in pounds that prices leave behind: FIRST_OWN 10,000, LEAST_LOAN 5, SAVES_LEAST 10.

## own-capital-covers-only-loans: Banks keep as much of their own as their loans risk and nothing for what they keep with or put into other banks, so a trifle can shut a house with tens of millions in its till.
(fault, severity 3, cause read_in_code; known: In part: OPEN.md near line 1003 says banks own as little as on their first day because owners take home what they earn)

**Evidence.** 19 March 1769: bank 1 of Windheath shut with 26,211,174 pounds owed and 1,130 lacking; it had lent some 30,000 and nearly all the rest was coin, about two thirds of all the coin in the country. 22 September 1792: 19.7 million owed, 31,665 lacking; 25 banks shut from December 1791 to February 1794, and deaths of hunger were 4,385 and 7,281 in 1792 and 1793 against 1,129 in 1791 and 1,471 in 1794 (whether the banks had a part in that I have not shown). In January 1844 bank 41 had 876,000 of its own against 816,000 that its loans might lose, while 7.1 million lay with one other bank and 1.7 million in stakes that count for nothing there. (banks_33.py, 34)

**Cause.** at_stake (lend.rs:192) adds up loans only. pay_owners (till.rs:326) hands a twelfth of all that is beyond that to the owners every month, so nothing is ever put by. may_fail (fail.rs:453) shuts the doors as soon as own capital is nought, even where the till covers all but a ten thousandth part.

**In main.** Yes, the same code.

**Next.** Count what lies with and in other banks as at risk too, at the rate the bank has learnt for such houses (it has that figure: On::Bank). The partners then leave more in, and a house that holds other people's millions grows its own with them.

## doors-shut-before-anybody-hears: Nobody was told: bank 41 went from open to shut in one morning, and afterwards families reckon to lose only 0.05 in 100 a year with a bank.
(open_question, severity 2, cause suspected; known: OPEN.md lines 283 to 296 treats what savers lose; that a crash of this size leaves next to no fear is new)

**Evidence.** The last news of bank 41 before 31 December 1851 is a trifle of 17 pounds behind another's doors; it was not told as short or as losing much in the ten years before. On the last day 4,387 family groups have 556,000 pounds behind shut doors, yet the mean fear by coin is 0.055 in 100 a year, and among the 200 groups with most locked away the middle one is 0.06 (banks_28.py). Savings behind shut doors belong mostly to merchants (4.0 million), works (2.0), firms (0.9), the state (0.6), families (0.6) and councils (0.4). Shut bank 41 had paid 12.4 of 18.2 million by June 1854.

**Cause.** cost::fear_for (cost/src/lib.rs:640) goes by what the bank tells of itself, and that was false because of the stakes. Families do count all of it as lost on the day the doors shut (people/src/placed.rs, at_bank). I suspect that this weighs little because it is held against all they own over all the years they remember (judging/src/lost.rs).

**In main.** judging was not compared; cost is the same. The crate people differs by 124 lines in main, and I did not look whether at_bank is among them.

**Next.** Mend the stakes first, then see whether savers get a warning. Then follow one merchant with much money behind shut doors and ask what he does with the next pound.

## figures-of-banks-count-twice: Three figures on the page of money mislead: deposits count banks' balances with one another, own capital counts stakes twice, and M1 counts savings that nobody can fetch.
(display, severity 3, cause read_in_code; known: new)

**Evidence.** Deposits at the end of 1843 are told as 58.8 million; 27.3 of that banks owe one another and 31.6 they owe everybody else. The country has 40.6 million of metal in all. Own capital is told as 3.02 million and is 0.23 when stakes in one another are taken off. M1 (money_ready) was 58.7 million in late 1851 and 55.2 in 1854; without the 8.9 million behind shut doors it fell to about 46, by 21 in 100, and the price level fell by 24 in the same time. The tooltip says 'savings they can withdraw any day'. (banks_27.py, 31, 38)

**Cause.** record/src/list/money.rs:80 and 86 add up owes_savers and own over all banks as they stand; record/src/list/country.rs:144 (ready) adds at_bank without asking whether the doors are shut.

**In main.** I did not compare the crate record. The figures come out of board lines that are the same.

**Next.** For the region, leave out what banks owe to banks and hold in banks; count savings behind shut doors apart, as a figure of its own ('savings nobody can fetch'), which would have shown Stella the crash at once.

## safe-loans-lose-much: Safe loans to anybody but the state lose some 5 to 12 in 100 a year, about ten times what banks lost in life, and farms cost them most.
(open_question, severity 3, cause unknown; known: OPEN.md near line 1004 (13 in 100 a year on planet 7, mostly merchants) and line 1106 (land taken counts as lost until sold))

**Evidence.** What borrowers who failed did not pay, beside loans that are not to the state (banks_29.py): 6 in 100 in 1835, 12 in 1840, 8 in 1845, 6 in 1850. Banks that asked in 1843 had learnt 7.8 in 100 in the middle, some 26 to 33. In the 1840s farms failed 1,374 times and cost 3.3 million, merchants 30,429 times and cost 0.4 million. By the project's own source banks wrote off 0.5 to 1.1 in 100 in ordinary years (cost/src/given.rs, LOSES_VENTURE). Part of what is counted as lost on farms comes back when the land is sold, so the true loss is smaller.

**Cause.** I followed it only to the borrowers' side: the farms of a town fail as one body with everything they owe, often half a million pounds at once, and go on as before. Whether pledges are read too kindly I did not look into.

**In main.** Not compared beyond the crate banks, which is the same.

**Next.** Take one farming town, Hollowferry or Edraspring, and go through its loans and failures of a year deal by deal: what was lent, on what pledge, what it fetched.

## the-crash-left-works-alone: The largest crash in the game hardly touched works, building or bread, because banks lent next to nothing to works.
(open_question, severity 3, cause suspected; known: new)

**Evidence.** November 1851 to April 1854 (banks_31.py): hands in works 28,000 to 31,000, used capacity 0.05 to 0.08 as before, building 6.3 to 4.8 million a year; prices fell by 24 in 100 and real wages rose somewhat. Works owed banks only 135,000 pounds in 1843 and 86,000 in 1854. Deaths of hunger went from some 16,000 to between 15,000 and 22,000 a year, no more than they swing in other years.

**Cause.** What was lost was mostly idle coin, and works live on their own coin, on neighbours' loans and on goods on trust. So the banks moved money between idle savers and the state and little else.

**In main.** The same code, so I expect the same.

**Next.** Not a fault by itself, but it says that the banks do not yet do their work, which is lending to those who make things. Ventures, the ceiling and the losses come first.

## all-savers-in-one-bank: All savers of a town use the first open bank in the list, and when it shuts they all move to the next.
(fault, severity 2, cause read_in_code; known: OPEN.md line 381 says savings go only to the bank of one's own town; that it is always the first of them is new)

**Evidence.** Edraspring has four banks. Deposits of bank 95 were 15,264 pounds in April 1849 and 1,703,936 in June, fell to 350,208 in February 1851, rose to 1,998,848 in September and were 223,744 in December (banks_22.py). In Windheath savers other than banks had 3.6 million with bank 41 and 0.1 with bank 94 in 1843, though 94 paid 8.9 in 100 and 41 paid 5.4.

**Cause.** cost/src/saving.rs:28 bank_of takes the first bank of the town that serves; nobody compares what two houses pay or how sound they are.

**In main.** Yes, the crate cost is the same.

**Next.** Let each saver choose among the houses of his town by what they pay less what he fears, with some habit, as people choose a shop.

## what-works-at-banks: The bookkeeping of money and of a failed bank is sound and worth keeping: metal adds up over a century, expected inflation goes into the rates, claims share alike, and houses reopen.
(works_well, severity 3, cause read_in_code; known: described in design page 11 and in .claude/reports/money.md)

**Evidence.** All purses less all notes come to 40.6 million in 1843 and 40.5 in 1854, beside the 40.7 million of coin in the record (banks_27.py). Notes become claims on the morning the doors shut, and savers, note holders and other banks are paid by one share. Of 36 houses wound up to the end 28 paid 97 in 100 or more, and the worst paid 44. Attorneys became bankers 127 times by their own choice. The rate follows expected inflation from plus 8 to minus 2 in 100, as in life. A bank that recovers opens again by itself. Rates differ from town to town by some 2 points between the quarters of 1846.

**Cause.** books/src/notes.rs, banks/src/fail.rs (wind_up) and banks/src/lend.rs do what their descriptions say.

**In main.** The same code.

**Next.** Keep it. The faults above lie in what a bank believes it owns and to whom it can turn, and not in these books.

- SHE SAID: The bank rates (savings, loan, venture) were quite stable, or at least converging to some level, and quite reasonable. -> partly: Stable is right: over all banks the loan rate went slowly from 19 in 100 (1777) to 10.5 (1843) and differed little from town to town. But it is the ceiling a banker sets himself and not a price that lenders and borrowers found, and after expected inflation it stood at 12 to 13 in 100 for 75 years, where life had 4 to 5 (from memory). Savings paid 0.1 in 100 until 1780 and 7 to 8 in the 1830s, fed by the state's interest. The venture rate after 1825 is that of one bank or a few, and for some years nobody asked one. In 1852 and 1853 all of it broke down.
- SHE SAID: There's a lot of shipping of silver around as coinage is like put into circulation. -> partly: Coin did go from 2.0 to 38.5 million pounds by 1770. But most of it did not circulate: it was brought to banks and then to one great bank, which owed 26.2 million in March 1769 and had lent some 30,000. Much of what was carried about was banks sending their balances to that house. I did not follow the carriers themselves.
- SHE SAID: After about 50 to 100 years the game did settle, with some amount of government action. -> partly: On the side of money it only looked settled. The state became the main borrower, 21 million pounds in the 1830s and three quarters of all bank loans in 1843, and it paid without fail. Under that calm 11 to 17 in 100 of the banks shut in a usual year, and the largest one had been hollow since 1843 at the latest.
## Oddities
- In the tables of hl.py the row with month 0 is the December month and not the mean of the year for 1846 to 1853. Real wage 1850 reads 0.754 and the mean of its other months is 0.831; bank losses of 1853 read 5.0 million, and the twelve months give 6.2. Anybody who compares these years with earlier ones should know it.
- Of the 6.2 million pounds of losses in 1853 borrowers who failed account for 0.41 million; the rest are losses of banks on one another, and one loss is counted again at every bank it passes through.
- Bank 41 of Windheath belongs to 97.6 in 100 to bank 56 of Edraspring, a house with 50,602 pounds of its own in 1843. So when the owners were called on for the last shilling only 1,289 pounds came.
- Some shut banks wait mostly for one another: 6.8 million of the 15.6 million behind shut doors in June 1854 is owed by banks to banks.
- The state had 565,000 pounds behind shut doors and 3.08 million at bank 94 in June 1854, which makes it the largest saver of the bank to which it owes some 5 million.
- Interest runs on in the ledger while the doors are shut and goes out in one sum at the first closing of the month: bank 94 reopened on 9 July 1853 and its own capital fell from 1.25 to 0.70 million in August. Bank 41 has 1.74 million written down as earned and not paid.
- Bank 41 bid for 178 hours of banking work in a week at up to 15.9 pounds an hour in January 1844 and paid 3.18, while a clerk's hour cost 0.10: its bid is all its interest divided by its hours of ledgers (till.rs, an_hour_is_worth).
- Some leases of land between families and farms are 146 terms behind, one with 53,911 pounds (deal 1, since before the first day), and nothing comes of it.
- The project 211059 cost at least seven banks (49, 58, 128, 146, 168 and others) 5,000 to 11,500 pounds each between September 1850 and May 1853; I did not look what it was.
- In 1843 the poor rate or relief dwarfs everything else the state does: 20.1 million pounds a year of relief out of 22.9 million of taxes, against 3.3 million paid to its lenders. That follows from the laws Stella set on days 433 and 2164 and belongs to another side.
- Ten new attorneys set up in 1852 and 1853 beside banks that had shut, but only 6 new banks opened from 1851 to June 1854.
- On the last day the board shows no ask at all for secured loans at 5 of the 8 open banks.