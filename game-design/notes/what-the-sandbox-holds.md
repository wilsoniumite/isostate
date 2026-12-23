# What the sandbox already holds for a game

Read from the code on 23 December 2026, for whoever designs the game above it. It names what is there, what is close, and what is missing. It asks for nothing to be built now.

## There

| What | Where | What it gives a game |
|---|---|---|
| A firm has a name, a home town, a day it was founded, its works, coin, debts, worth, a year's earnings and **a list of owners with their parts** | `board::FirmLine` | A controlling share is a fact and not a flag. A share can be bought, sold, split and left to somebody |
| Coin moves only from one named purse to another, with a reason | `books` | Drawing money out of a firm is an ordinary payment. What the firm then cannot do (renew a boiler, pay for coal, borrow) follows without a rule |
| Owners are paid in one way, on each owner's deal | `TREATIES.md`, 3 | The house's draw has a place to stand beside an honest dividend |
| Debts are paid in a known order: wages, rent and taxes, lenders, owners last. A firm fails when it has missed what is due and owes more than it is worth | design page 11 | A house can truly ruin its firm, and the firm goes on under somebody else |
| Banks lend against things and refuse the worse plans | `banks` | A firm that was bled borrows dearer or not at all |
| **19 questions of law with 56 answers**, each with effects in the economy | `facts/laws.toml` | A policy game whose every law does something real |
| For every answer not in force: what each of six kinds of living would have paid or got last year, a head | `LawLine::would` | Who is for a law and who is against it is already reckoned, and why |
| Who has a voice: landowners, ratepayers, householders, every adult | the law `voice` | The electorate is itself a law one can fight over |
| A council in each large town, with a rate, water, drains, lamps, schools, beds, parks | `board::CouncilLine` | Town politics with something to decide |
| A treasury with takings, spendings, debts and a seat in one town | `board::TreasuryLine` | Somebody's money to fight over, and a capital |
| Groups of people by town, way of living, trade and generation, with pay, savings, schooling, how well each want is met and months of hunger | `board::GroupLine` | Grievances with causes, places and numbers |
| What it takes to get from one place to another, by the ways and carriers there are | `ways` | How far a person can get in a week in 1760 and in 1890 |
| News, chronicle, a town's story, causes | `record` | What a rival, a newspaper or a voter can know |
| Going back, and **two histories side by side**, with a measure of how far histories part by chance | `game`, `record::twins` | "What did my house really change?" can be answered honestly |
| The same choices give the same history | promised on design page 21 | Whatever a rival does has to be decided in the same way every time |

## Close

- **Laws come in by their date.** The page on government describes groups that weigh a law by gain and voice. That politics is meant to come after 1.0.
- **A firm has no people at its head.** It decides by rule. There is no manager with a name, a wish or a memory.
- **People are groups.** Nobody has a name, a parent or a face.
- **Shares are held by groups of people,** by founding and by failure. There is no market where a stranger can buy them. The design keeps that for later.

## Missing

Named persons and families; a memory of what one did to another; promises; an assembly with seats; sittings, bills and votes; newspapers as somebody's property; strikes, riots and boycotts; wills.

## Two warnings

- Firms are many and mostly small. By 1900 there may be thousands of works. A house needs **a few large things with names**, or it becomes "Fairfax Mill No. 338" again.
- Nothing in the economy may be bent for the game. If a gift of the head makes a furnace burn less coal, that is an entry with a name on it, seen in the books, and never a price moved behind the curtain.
