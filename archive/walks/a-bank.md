# A walk: a bank that fails, and everybody who loses by it

This is how it went in the code as first drafted. It was read, not run. Since 24 December 2026 a bank ends otherwise: its doors shut, its notes become claims, its partners are called on, and it is wound up over years (treaties 105 to 110, `crates/banks/src/fail.rs`).

**The coin.** Every payment takes from one purse exactly what it puts into another, and first looks what is there. I found no step where the sum of all purses changes, and none where a purse goes below nought. What goes wrong below is not coin that vanishes. It is claims, and who is paid first.

1. **Savings come in.** About once a month a household looks at its purse ([people/purse](../../crates/people/src/purse.rs)). What it has beyond nine weeks' income, with six weeks' kept back, goes to the bank of its town, and the bank then owes it that much ([books/act](../../crates/books/src/act.rs)). **Here it goes wrong:** the interest it gets each month is taken for parish relief unless the household owns something, because `people` never reads who paid it and why.

2. **Asks and bids.** On the day loans meet, the bank offers its free coin in four parts, each dearer ([banks/lend](../../crates/banks/src/lend.rs)). Merchants, works, farms, the state and builders bid. Coin moves at once, and the debt is written down the same day ([world/market_day](../../crates/world/src/market_day.rs)).

3. **The papers are read that night** ([banks/papers](../../crates/banks/src/papers.rs)). What the pledge does not bear goes back next morning. **Here it goes wrong:** a loan sent back whole lacks one day's interest, so a few pence stay owed for years. Each of these counts as a full loan in the clerks' work, and that makes every later loan dearer. **Here it goes wrong:** a railway company's plan never reaches the bank, so the bank lends on its bill without asking what it will earn.

4. **The plan rises.** The owners put in their part ([building/hearing](../../crates/building/src/hearing.rs)). Each week the bank fills the builders' purse for the next quarter, up to about two thirds of the bill, and adds the interest to the debt. **Here it breaks:** nobody asks the owners for more when bricks turn out dearer. A company's first line starts with 32 of 100 from its owners and at most 65 from the bank, less interest. As reckoned, the coin runs out just before the end. The work stands for six years and is then given up.

5. **It is finished.** Walls, leftover coin and the debt go to the works ([building/ending](../../crates/building/src/ending.rs)). Within two weeks the bank turns the debt into even monthly payments.

6. **The works stops paying.** Each morning a purse pays wages first, then rent and taxes, then lenders ([books/due](../../crates/books/src/due.rs)). What is missing is noted as behind. A works that is short of wages lets a quarter of its hands go. **Here it goes wrong:** when their jobs end, the wages they are still owed are struck out, so they lose before any lender does.

7. **It is found out.** Once a week the bank looks for missed payments ([banks/fail](../../crates/banks/src/fail.rs)). It adds up all the firm has and all it owes. If the firm has more than it owes, it gets longer to pay. If not, it has failed. **Here it goes wrong:** what a works earns is told after its loan payments, and the loan is then held against it again. Sound works are called failed, and too much is written off.

8. **Who gets what.** Wages, rent and taxes that are behind keep their full claim. All lenders lose the same share. The owners lose everything.

9. **The new owner.** The bank names somebody of its town. Two days later the firm has new shares ([works/ending](../../crates/works/src/ending.rs)). Purse, shelves and hands stay, so the shop does open next day. The new owner brings no coin. **Here it goes wrong:** a merchant's house keeps its old owner, who is simply forgiven the debt. `banks` thinks `trade` changes the owner, and `trade` thinks `banks` does ([trade/founding](../../crates/trade/src/founding.rs)). **Here it goes wrong:** a railway company that fails while a second line is rising loses that line to the new owner as a person, and waits for it for ever.

10. **Works that end instead of failing.** **Here it goes wrong:** when a works is folded up or a merchant gives up, the owners are paid first. Then the book is closed and the bank's claim ends with it. If goods are left, the largest owner gets them together with the firm's debts, and owes them out of the household purse.

11. **The bank's own loss.** A week later the bank counts again. If it owes savers more than it has, it has failed. Its owners, the landlords, lose their shares first. Then every saver loses by one share, a little more than is missing, and gets shares in the bank for it. No coin moves. **Here it goes wrong:** losses that came by step 10, by another bank's judgement or by another bank's failure are never entered as losses. The bank does not learn from them, and the News says it failed "after losing £0".

12. **The till is empty.** Savers who ask in vain are put in line, and every morning what is there is shared among them. **Here it breaks:** a saver who waits can still spend from the bank at the market when some coin has come in that day. What the bank owes them falls, and what they asked for does not. If that happens on the last day of a month, the monthly check finds a claim larger than the debt and the game stops there. In a town with an empty till this will come soon.

13. **Plants stand half built.** The bank pays builders only what savers leave over. After two months without progress the work stops, and all hands are let go ([building/project](../../crates/building/src/project.rs)). Bricks are no longer bought, and brickmakers feel it through their sales. **Here it goes wrong:** once a work has stopped, the bank no longer counts its promise to it, even when the till is full again. The builders have to bid for a new loan beside everybody else.

14. **Other banks.** A bank with coin at the failed one is a saver like any other. It loses the same share, finds out at its next count, and may fail too ([banks/till](../../crates/banks/src/till.rs)). So a chain can run from town to town. No loss is counted twice, except when two banks judge one borrower on the same day.

15. **The News.** It can tell the borrower's failure, that savers wait, that the works stopped and why, and the bank's failure with the share savers lost ([record/papers](../../crates/record/src/papers.rs)).

**Before any of this,** three parts will not compile. `banks`, `works` and `building` use the calls "stop this project" and "this was given up" in an older form than the board has now.
