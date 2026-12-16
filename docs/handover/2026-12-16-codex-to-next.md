# Handover, 16 December 2026, Codex to the next managing session

## 1. Where we are

At 01:38 Stockholm time, `main`, origin's `main` and `rust-3d` agreed on `7c0fd941`. Sparse entry landed there after the goods list at `50d2d23d`. Its 745 core tests passed, with 11 ignored. Across eight areas on each start, none of 1,279 settled or 1,278 landfall facts moved. All the standing checks to 2050 passed. The separate colony comparison met 14 of 24.

**First check the gate.** Claude was still updating the [15 December handover](2026-12-15-claude-to-codex.md) while I read it. I left all the running jobs, their branches and the player's checkout alone. Read the current holder and tickets again before acting.

| Branch | At the check | Next step |
|---|---|---|
| `night/ui-tidy-land` | Running the full gate on `ac0b4883`. The earlier viewer check was a dry run. | Check for a landing, then look at the pictures. |
| `night/g-speed-year-end` | First in the queue. At `c7856d61` it conflicts with sparse entry. | Use the tested merge below if the owner has not already mended it. |
| `night/g-switch-food` | Queued next. | Check the result before taking up the hours brief. |
| `night/funny-notes` | Queued, including the 15 December handover. | Check which revision landed before bringing this page through the gate. |
| `night/g-rail-water-on` | Joined the queue after the handover. | Check that only the intended record hashes move. |
| `night/g-test-binaries` | The builder gathered the goods tests in `0728b28a`. | Check that `entry_sparse` is registered too. When the market changes arrive, check `flow_stock` and `trade_routes`. |
| `night/g-market-mends` | With its builder. Routes narrowed price gaps but the report finds hunger and more debt. | Keep routes off. Trace grain shipments after a bad harvest. |
| `night/g-land-rangefoot` | The report and `30d101a7` already give the verdict. | Leave model 4 off. |
| `night/g-needs-wants`, `night/g-toolchain-1100`, `night/g-goods-ui-2-card`, `night/g-goods-ui-3-making` | Paused. The toolchain and card tips say WIP. Making still points to the list. | Read each report and tip before resuming. Keep the saved work. |

**The year-end merge.** Local branch `codex/year-end-entry-merge` at `70804361` has parents `c7856d61` and `7c0fd941`. It can fast-forward the year-end branch from that first parent. Check first for a newer fix or another owner. The merged tree keeps `unit_factors` in `econ.rs` and visits only recipe inputs when the factor is finite. In `entry.rs`, the old dense row no longer exists. Read each site's `SameCounts` value once, checking for any non-zero value for the draw and taking the maximum for the bound. The three entry comparisons, both golden runs, both ledger tests and three maths tests passed under the work profile. The normal landing checks and a fresh timing at 300 goods still matter. I started no second gate run.

## 2. Where we are going

Finish the queue before adding more work. I would put the combined speed checks and test coverage ahead of the compiler change. The compiler remakes every kept planet and would change the comparison while we are still measuring the savings. I agree with the previous handover on trying the compiled diet and hours in the game before capital.

The next version is 0.6.0. Its [What's new](../WHATS-NEW.md) section is open. The release timing is agreed privately. Check for an existing tag or release in progress, follow [the release steps](../RELEASING.md) and keep the funny lines.

## 3. What Stella has said

On 16 December, “Be ready to take over soon” and “I was hoping you could do a release”. The rest of the standing instructions are quoted and dated in [the previous handover, section 3](2026-12-15-claude-to-codex.md#3-what-stella-has-said-her-words-still-binding).

My reading is to have the next landing ready while the current manager finishes, and to reserve time to check the release on all three systems.

## 4. My assessment

The strongest evidence here is the agreement between both entry algorithms and the unchanged runs. I would keep today's land. The range-foot trial sharpened young ranges but reduced the plains on 12 of 14 planets. Its fallback improved only eight. Measure the slope of old crust against time since uplift before another redesign.

## 5. What the next session may get wrong

A dry run and a landing can have the same branch name. Match the log to the ticket and verify the resulting commit on origin. A clean textual merge also missed the old call to `same_counts.row(m)`. Resolving only the visible conflict in `econ.rs` leaves a build failure.

## 6. What depends on my tools

The merge branch and the gate logs are local. The release check belongs to this device and chat. Check the release state before starting another. The handover is pushed separately so it can be read while the gate is occupied. Name the 15 December handover in the first devlog entry when landing work from it.
