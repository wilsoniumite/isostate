# Laws in three groups, with a tax mix (Stella and Claude, 30 December 2026)

Stella: "taxes shouldn't be absolute like that. You should be able to set a tax mix, and also payments mix"; "I don't think you should be dragging sliders like in Victoria 2 ... buttons with like distinct levels". She said of this sketch: "that does look good".

1. **Money in.** A law for each of the four taxes that `state/sums.rs laid` has already (land rent, pay, what works earn, what is bought): none, low, middle, high; land rent also "all of it". `facts/laws.toml` bundles them in one law `taxes` today, with the British years; each needs years of its own, that run until the player touches that tax.
2. **Money out.** Every law here asks "who pays for this?": each for himself, those who use it, everybody. Schools, university, the sick, the old, the hungry; roads as well (nobody, tolls, the county). A fixed sum by head is an answer for the hungry already.
3. **Rules:** what people may do.
4. **What is left over** is a law of its own: it lowers all taxes (as now), goes to everybody by head, or pays off debts. `land_rent` goes: it was a tax and a payout in one. With what is left going out by head, clerks and promises are paid first, and a bad year makes the payout smaller before anything else.
5. On top one line: takes in, pays out, left over; each button shows what it would become.
6. A government that takes in too little lives on its chest and on loans before it ends (`state/treasury.rs stand`), and the reason told names the laws.

Her country of 1918 as a trial: `D:/WS/isostate-work/scratch/gov-1920`, `away/1917.world`, `law.toml`; with both laws the government ended in September 1918 and 15 to 20 banks failed in 1919, without the second 4.

**Done in 0.18.25** (30 December, at night): the page in three groups; the tax mix as four laws `tax_sales`, `tax_rent`, `tax_pay`, `tax_works` (1, but for "all of it"); the answers of everything that moves money as buttons; the line on top (5, without what a button would become). Only the proportions of the four count, since all rise and fall in step (`state/sums.rs level`), and beside each stands what it takes today. A game keeps its own facts, so older games show the one question they were begun with.

**Done in 0.18.26:** what is left over is a law of its own, `left_over`: it lowers all taxes, or goes to everybody by head (4, without "pays off debts"); the rent of land can be taxed "all of it" (1); `land_rent` is gone from the facts and lives on in the code for older games. How it works:

* Where what is left lowers the taxes, only the proportions of the four count. Where it goes to everybody, no rate is ever lower than the law has it (`treasury.rs stands_at`), and of every pound that comes in, the part that nobody needs goes into the pot that is handed out by head (`for_everybody`, `visits.rs`). Clerks, judges, debts and promises come first, so a bad year makes the payout smaller before anything else.
* Land cannot be hidden, and nobody works it less because its rent is taxed: a rate on it brings in all of what it asks for, up to all of the rent (`sums.rs Laid::open`). Before, two thirds of a full tax on it would have vanished as with pay.
* A fault: the pot lay in the chest and was counted as the government's own, so it paid its clerks from what belonged to everybody (`treasury.rs keep_house`).

**Done in 0.18.27:** a government that takes in nothing lives on its chest first, and the news and the page name the laws (6): `treasury.rs stand, by_law, laws_behind`. In 1751, with all taxes taken away in January: before, it ended within five weeks with 1,196 pounds in its chest; now it is told of in April and ends in the summer of the next year, when the chest is empty.

**Done in 0.18.28:** each button says what it would come to (5): a tax what it would take of a pound (`treasury.rs would_take`, reckoned every day and not kept), everything else what would change hands in a year (`LawLine::moves`). These stand among the effects on the board, so the fingerprint of a run counts them in, though nothing in the country goes by them.

**Done in 0.18.31:** what is left over can pay off debts first (4). The rates then rise no higher than the law has them, and only as far as rids the government of its debts within a year (`treasury.rs aims_at`); in the meantime it borrows nothing for the towns. At the full rates a country of 1752 with debts of three thousand pounds had taken in a hundred and fifty thousand.

**Left out, on purpose:** the same three words "each, those who use it, everybody" for schools, the sick and roads (2). Their answers say already who pays ("Their families pay", "Insurance out of pay", "The state pays"; "Nobody's", "Toll companies'", "The county's"), and for schools it matters as well up to which age. With that the brief is done.
