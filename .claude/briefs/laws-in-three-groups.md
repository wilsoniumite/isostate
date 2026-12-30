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

**Still to do:** what is left over as a law of its own, with `land_rent` going into it and "all of it" for the rent of land (4, 1); schools, sick and roads in the same three words "each, those who use it, everybody" (2); what a button would become (5); a government that lives on its chest and on loans before it ends, and says which laws it ended by (6). With all four at "no tax" it ends within the year without a word of warning.
