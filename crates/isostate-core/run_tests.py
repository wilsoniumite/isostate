"""The core's tests, every test program at once.

usage: python crates/isostate-core/run_tests.py [--release | --profile NAME] [--quick] [--slowest N]
                                                [--timeout SECONDS] [-- ARGS FOR EVERY TEST PROGRAM]

`cargo test -p isostate-core` builds eight test programs (the library's own tests, the command's,
tests/all.rs, which gathers nearly every file of tests/ into one, and the five kept apart that the
crate's Cargo.toml names: golden_game, globeland, planet_hand, prospect and lists) and the examples, to
see that they compile, and runs the programs one after another, then the doc tests. (Until 15 December 2026 each file
of tests/ was a program of its own, ninety-nine in all, each linked on its own.) Most of its wall time is
spent on the three or four longest tests while the machine's other cores stand idle. This builds the same
programs with cargo in the same way and runs them all at the same time, each in the package's folder as
cargo runs it, with the doc tests beside them. The examples, which are not tests, it checks and does not
build (`cargo check --examples`: an example that no longer compiles fails here as it fails there, and
none of the ninety-six is given code or linked, which was four fifths of the build's processor time after
a change to the core). It ends with a non-zero exit code if the build or the check failed, or if any
program failed, would not start or ran past its time limit. Nothing is left out and nothing is added: the
same tests run, and must pass, as under cargo test.

The profile is the dev one unless `--release` is given. The dev profile optimises the core as the release
one does (Cargo.toml) and adds debug assertions and overflow checks, so it checks more, not less; the two
golden tests give the same hashes under both. Its build is also the one the viewer's build makes anyway.
`--profile NAME` builds and runs under any profile of the workspace's Cargo.toml (`--profile work`, the
working loop's, is the quickest to build again after a change to the core).

`--quick` leaves out the slowest tests, those named in QUICK_SKIPS below, so that the rest run in about
half a minute, and does not check the examples: for a builder while working
(`--profile work --quick`: a change, its build and these tests in under a minute). The whole set is run
once before a piece is handed over, and the gate runs it all. `--slowest N` lists, at the end, the N tests that took longest and their seconds
(each program's tests are timed by the test harness's own clock, with every program running at once).

It prints one line for each program as it finishes (its seconds, its tests and its verdict), then the
whole output of each program that failed, then a last line: `tests: N programs, P passed, F failed, ...`.
Anything after `--` is handed to every test program (a name to filter by, `--nocapture`, ...).
Environment variables (ISOSTATE_GOLDEN_PRINT and the like) reach the programs as they would under cargo.
The planets the tests play on are read from the folder ISOSTATE_GLOBE_CACHE names, else from
`isostate-globe-tests` in the machine's temporary folder, and made there when they are not kept: the
first run on a machine, or after the globe's format or the workspace's version changes, makes each of
them once (about a minute each on every thread; different planets side by side, which share the machine:
about thirteen minutes in all for the ten of 5 December 2026), and is that much longer.
Written for the gate after the first step back (19 November 2026), which found the core's tests three
quarters of a landing; docs/rules/README.md, "Running the tests".
"""
import json, os, re, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))

# The tests --quick leaves out: the slowest, each by the whole name its program prints, which for a test
# of tests/all.rs begins with its file's name (`money::...`); a name that two programs share is left out
# of both.
# Read off `--profile work --slowest 500` on 26 November 2026: each of these took more than ten
# seconds with every program running at once, and together they were 98 per cent of the tests'
# processor time. Most run an island for a century or more, the golden tests among them, so the
# quick set does not hold the port byte for byte: only the whole set does. A slow test added later
# runs in the quick set until its name is put here; a name here that is no longer a test leaves
# nothing out.
QUICK_SKIPS = [
    # ablate
    'ablate::an_arm_is_the_sweep_with_the_same_set',

    # accounts
    'accounts::a_copy_of_the_island_shares_the_years_put_away',
    'accounts::a_game_gone_on_with_has_the_months_it_did_not_watch',
    'accounts::a_game_left_in_the_middle_of_a_year_goes_on_with_the_same_books',
    'accounts::a_loaded_game_has_its_books_again',
    'accounts::a_run_of_one_year_and_towns_not_yet_founded',
    'accounts::a_town_and_a_works_can_be_asked_for',
    'accounts::a_viewer_that_takes_the_months_as_they_come_is_told_the_years_figures',
    'accounts::a_works_founded_at_the_years_end_is_in_that_years_books',
    'accounts::the_books_agree_with_the_observer_and_the_families',
    'accounts::the_books_are_ready_for_the_island_made_by_water',
    'accounts::the_books_are_the_same_books_however_the_game_was_reached',
    'accounts::the_books_balance_under_the_game',
    'accounts::the_books_change_nothing',
    'accounts::the_books_do_not_change_what_a_save_is_checked_by',
    'accounts::the_books_follow_what_a_player_does_between_years',
    'accounts::the_books_keep_up_with_the_mines_and_the_canals',
    'accounts::the_books_repeat_and_go_into_the_run_file_and_the_live_view',


    # births: islands played to 1790, 1880 and 1950 (4 December 2026)
    'births::births_are_the_formula_in_every_town_of_a_year_on_the_settled_island',
    'births::births_are_the_formula_in_every_town_of_a_year_from_landfall',
    'without_the_cut_children_a_woman_never_fall_below_r0',

    # canals
    'canals::a_canal_is_surveyed_then_dug_then_copied',
    'canals::boats_carry_what_goes_far_and_the_railway_takes_it',
    'canals::canals_conserve_money_and_runs_are_deterministic',
    'canals::in_company_with_six_families_canals_are_dug_and_money_is_conserved',
    'canals::navvies_are_taken_on_and_let_go_by_degrees',
    'canals::switched_off_nothing_is_kept_or_recorded',
    'canals::the_links_are_the_network',

    # card
    'card::each_town_month_count_counts_its_own_case',
    'card::the_cards_facts_are_what_they_say',

    # care (two runs of island 7 to 1935 side by side; added with it on 26 November 2026)
    'care::nothing_moves_before_care_and_its_books_balance',

    # carting
    'carting::carters_come_out_of_the_supply_of_hands',
    'carting::carters_taken_on_by_degrees_do_not_set_the_wage_flipping',
    'carting::carting_conserves_money_and_runs_are_deterministic',
    'carting::measuring_the_bill_changes_nothing',

    # chronicle
    'chronicle::a_decade_keeps_a_handful',
    'chronicle::a_first_of_its_kind_is_the_first_ever',
    'chronicle::a_founding_redraws_only_the_districts_it_was_cut_from',
    'chronicle::a_live_games_marks_end_where_the_recorded_run_puts_them',
    'chronicle::a_run_from_1755_tells_its_decades_by_the_calendar',
    'chronicle::a_run_without_families_has_its_history_too',
    'chronicle::a_works_ordered_by_hand_is_told_as_it_was',
    'chronicle::every_observer_item_says_why',
    'chronicle::every_town_has_its_milestones',
    'chronicle::it_never_touches_the_economy_and_runs_are_deterministic',
    'chronicle::switched_off_it_leaves_no_trace',
    'chronicle::the_players_works_no_longer_flood_the_news',
    'chronicle::towns_and_districts_have_stories',

    # courses: island 5 to 1930, for its trunk roads (4 December 2026)
    'courses::a_trunk_road_pays_the_bill_of_the_courses_it_is_laid_on',

    # crossings
    'crossings::bridges_are_paid_for_and_money_is_conserved_on_the_new_land',

    # edits
    'edits::a_failed_harvest_by_hand_is_that_years_harvest_and_draws_nothing',
    'edits::a_familys_order_with_an_edit_waiting_is_tried_as_before',
    'edits::a_list_with_a_works_by_hand_is_played_before_january_and_refused_after',
    'edits::a_new_edit_refused_leaves_no_trace',
    'edits::a_refused_edit_leaves_no_trace',
    'edits::a_run_with_an_empty_list_of_edits_is_the_run_without',
    'edits::a_session_with_edits_saved_and_loaded_is_the_same_to_the_last_digit',
    'edits::a_town_founded_by_hand_stands_at_the_years_end_with_people_in_it',
    'edits::a_works_built_by_hand_at_a_turn_stands_and_its_cost_is_booked',
    'edits::a_works_by_hand_refused_leaves_no_trace',
    'edits::a_works_closed_by_hand_sends_its_cash_where_close_firm_does',
    'edits::a_works_ordered_by_hand_in_mid_year_waits_for_the_turn',
    'edits::an_idea_found_by_hand_spreads_to_a_second_town',
    'edits::money_by_hand_is_booked_where_the_money_check_reads_it',
    'edits::money_growth_set_to_nothing_by_hand_stops_the_issue',
    'edits::the_new_edits_saved_and_loaded_are_the_same_to_the_last_digit',
    'edits::which_switches_can_be_thrown_in_a_running_island',

    # engel
    'engel::richer_households_buy_less_bread_and_more_comfort',
    'engel::the_curve_conserves_money_and_runs_are_deterministic',

    # entry_sparse
    'entry_sparse::the_bound_passes_over_only_what_the_full_weighing_refuses',
    'entry_sparse::the_sparse_weighing_chooses_what_the_full_one_does_landfall',
    'entry_sparse::the_sparse_weighing_chooses_what_the_full_one_does_settled',

    # families
    'families::a_passive_family_trains_its_children_in_different_trades',
    'families::ai_families_play_by_the_same_rules',
    'families::families_conserve_money_and_runs_are_deterministic',
    'families::the_first_decision_waits_for_the_player',


    # gauges
    'gauges::runs_identical_with_the_gauges_on_and_off',
    'gauges::the_gauges_go_into_the_run_file_the_facts_and_the_live_view',
    'gauges::the_reckoning_adds_up',
    'gauges::without_the_books_the_gauges_do_nothing',


    # golden_game: the settled island, and landfall (one town in a corner)
    'seed_7_under_the_games_rules_is_unchanged',
    'landfall_seed_7_under_the_games_rules_is_unchanged',



    # hands
    'hands::a_town_short_of_hands_shares_out_the_hands_it_has',
    'hands::a_town_with_no_hands_left_hires_nobody',
    'hands::brambank_hires_no_more_than_it_has',
    'hands::rationed_runs_conserve_money_and_are_deterministic',

    # harvest
    'harvest::a_bad_year_is_dear_bread_and_a_lower_real_wage_and_the_news_says_so',
    'harvest::a_sweep_over_sizes_compares_the_same_weather',
    'harvest::harvests_are_recorded_and_the_news_is_sparse',
    'harvest::money_is_conserved_and_runs_repeat_with_harvests_on',
    'harvest::no_weather_and_the_ports_prices_tell_no_dearth',
    'harvest::with_families_money_holds_and_land_is_priced_on_an_average_year',

    # inspect
    'inspect::a_towns_ideas_are_every_idea_in_one_of_three_states_and_one_found_by_hand_is_known_there',
    'inspect::every_thing_is_told_and_what_is_not_there_is_refused',
    'inspect::telling_changes_nothing',
    'inspect::the_island_tells_what_the_hand_has_done',

    # island: the island's settings (island 7 to 1780 twice, with a save between; added with them on 27 November 2026)
    'island::a_game_made_with_three_settings_and_gone_on_with_is_the_one_played_straight_through',
    'island::each_setting_does_to_the_land_what_it_says',

    # lab
    'lab::an_arm_is_the_run_with_its_edits',
    'lab::the_arms_part_at_the_edit',
    'lab::the_control_is_the_plain_run',

    # land
    'land::a_lake_is_not_the_sea_and_a_tideway_s_mouth_is_a_harbour',
    'land::a_run_on_the_new_land_conserves_money_and_is_deterministic',
    'land::one_island_rivers_that_end_where_they_say_and_lakes_behind_their_lips',
    'land::rivers_reach_the_sea_by_their_estuaries',
    'land::the_same_seed_makes_the_same_island_and_another_seed_another',
    'land::the_world_is_whole',
    'land::water_runs_downhill_to_the_sea',

    # land_century
    'land_century::nitrogen_multiplies_the_crop_and_is_paid_for_in_fertiliser',
    'land_century::the_land_machines_table_has_its_old_rows_at_stage_one',
    'land_century::the_land_waits_for_its_machines',

    # ledger: island 7 to 2040 from each start
    'ledger::the_ledger_adds_up_on_the_settled_island',
    'ledger::the_ledger_adds_up_at_landfall',

    # longrun
    'longrun::a_short_run_is_conserved_with_the_stand_in',
    'longrun::the_chain_is_the_observers_and_the_anchor_its_mean_of_five_years',
    'longrun::the_facts',
    'longrun::the_freight_waits_for_its_year',

    # lorry
    'lorry::island_5_to_1955',
    'lorry::the_hauliers_till_to_2050',

    # machines
    'machines::machines_stand_for_years',
    'machines::money_is_conserved_and_runs_are_deterministic_with_machines_on',

    # mines
    'mines::a_fund_in_debt_is_repaid_by_its_rents_alone',
    'mines::a_lease_is_whole_and_nobody_sinks_inside_it',
    'mines::a_working_left_idle_is_abandoned_and_one_at_work_is_not',
    'mines::money_is_conserved_and_a_run_is_deterministic',
    'mines::the_viewer_is_given_the_workings',
    'mines::the_workings_give_the_surface_back',
    'mines::under_the_commons_a_fund_in_debt_levies_nobody',
    'mines::what_is_raised_is_counted_against_the_deposit',

    # money
    'money::the_issue_is_never_below_nothing',
    'money::the_level_of_money_is_what_the_island_began_with_grown_at_the_rate',
    'money::the_rate_is_1_764_per_cent_a_year_on_every_island',
    'money::twice_the_money_at_the_start_is_twice_the_money_in_every_month',
    'money::what_the_player_does_moves_money_between_purses_and_makes_none',

    # new_good
    'new_good::a_good_of_1950_leaves_island_7_as_it_was_to_1949',
    'new_good::idle_goods_leave_island_2_as_it_was_to_2050_under_the_game',

    # owners
    'owners::island_7_to_1850_holds_its_works_by_shares_that_add_up',
    'owners::off_is_the_game_without_it',

    # played: an island to 1900 from each start, the people set against the rows every year (4 December 2026)
    'played::the_people_are_the_rows_sum_every_year_to_1900_on_the_settled_island',
    'played::the_people_are_the_rows_sum_every_year_to_1900_from_landfall',

    # people
    'people::a_sailing_is_news_of_its_own_kind',
    'people::a_town_with_a_tiny_market_area_does_not_run_away',
    'people::in_company_no_wage_runs_away_or_flips',
    'people::people_conserve_money_and_runs_are_deterministic',

    # power
    'power::at_stage_one_the_island_is_the_island_as_it_was',
    'power::electricity_does_not_keep_and_a_town_without_a_station_has_none',

    # prices
    'prices::forty_years_conserve_money_and_come_out_the_same_twice',
    'prices::the_markup_steadies_iron_and_the_farm_share',
    'prices::the_wage_shortcut_agrees_with_the_plain_bisection',

    # rail_course: planet 3 to 1850, twice (10 December 2026)
    'rail_course::the_railways_course_moves_nothing_and_holds_its_points_levels_and_grade',
    # rail_course: planet 17 from landfall to 1852, twice (15 December 2026)
    'rail_course::round_water_no_course_coils_to_lose_height_and_nothing_else_moves',

    # railways
    'railways::a_line_opens_only_onto_track_that_is_there',
    'railways::branches_carry_the_network_past_the_ports',
    'railways::railways_conserve_money_and_runs_are_deterministic',
    'railways::the_news_keeps_the_trunks_and_folds_the_branches',

    # roads
    'roads::paid_roads_conserve_money_and_pay_their_way',
    'gauges::switched_off_nothing_is_kept',
    'roads::switched_off_nothing_is_kept',

    # rulebook
    'rulebook::the_dial_is_offered_in_multiples_and_set_by_hand_to_tenfold',
    'rulebook::what_the_walk_says_of_an_offer_is_what_the_edit_does_with_it',

    # save
    'save::a_decision_answered_late_in_the_year_takes_the_place_of_its_default',
    'save::a_file_that_says_what_no_game_could_have_written_is_refused',
    'save::a_game_to_2050_saved_after_1900_loads_again_to_the_same_island',
    'save::a_game_with_as_many_families_as_there_are_names_starts_and_plays',
    'save::a_games_last_year_is_kept_in_its_save_and_checked',
    'save::a_month_at_a_time_is_the_same_game_as_a_year_at_a_time',
    'save::a_save_made_at_a_turn_before_its_orders_are_carried_out_keeps_them',
    'a_save_made_before_the_switch_is_played_again_on_the_old_island',
    'save::a_save_the_rules_no_longer_agree_with_says_so',
    'every_save_says_its_land_and_is_played_again_on_it',
    'save::orders_given_in_the_middle_of_a_year_wait_for_its_end',
    'save::orders_that_name_anything_at_all_are_refused_or_carried_out_and_the_game_goes_on',
    'save::thirty_years_saved_and_loaded_are_the_same_to_the_last_digit',

    # shelves
    'shelves::a_debt_stays_with_the_merchants_who_owe_it',
    'shelves::a_district_that_goes_and_comes_back',
    'shelves::a_town_that_gives_away_its_last_district',
    'shelves::a_town_that_takes_three_districts_in_one_year',
    'shelves::no_hungry_january_after_a_town_takes_a_district',
    'shelves::the_shelves_go_with_a_district_to_an_old_town_and_nothing_is_lost',

    # squares
    'squares::the_book_holds_every_year_on_islands_1_to_8',
    'squares::a_works_keeps_its_first_square_while_it_stands',
    'squares::nothing_moves_with_the_switch',

    # state
    'state::a_chip_overrides_the_book_from_the_year_it_is_set',
    'state::the_book_pays_from_1901_and_the_treasury_balances',
    'state::the_state_with_nothing_in_it_is_the_run_without_it',

    # sweep
    'sweep::a_full_works_table_is_said_plainly',
    'sweep::a_tiny_sweep_writes_finite_facts',
    'sweep::no_fact_main_had_is_lost_or_renamed',
    'sweep::the_facts_no_file_holds_agree_with_the_record',

    # tasks
    'tasks::computing_off_is_off_and_on_stays_in_reach',
    'tasks::island_7_to_1931',
    'tasks::island_3_to_1945_on_the_land',
    'tasks::machines_work_once_they_stand',
    'tasks::models_off_is_off_and_held_from_the_first_month',
    'tasks::no_station_no_drive',
    'tasks::office_machines_hold_no_more_than_a_quarter',
    'tasks::starved_of_plant_nothing_is_held',
    'tasks::the_ceiling_waits_for_1950',

    # tending
    'tending::island_7_to_1950',
    'tending::own_run_feeds_no_shortage_of_its_own_good',

    # towns
    'towns::a_long_deep_decline_gives_ground_up_one_cell_a_year',
    'towns::a_new_town_is_reckoned_at_its_donors_wage',
    'towns::a_town_keeps_its_ground_and_grows_from_it',
    'towns::kept_ground_conserves_money_and_is_deterministic',
    'towns::the_record_and_the_live_view_carry_the_three_layers',

    # traffic
    'traffic::the_traffic_record_changes_nothing_played_and_is_the_roads_own_walk',

    # tree
    'tree::money_is_conserved_and_runs_are_deterministic_with_the_tree_laid',
    'tree::plant_waits_and_the_bricklayers_are_served',
    'tree::the_island_opens_with_builders_and_they_take_the_quarries_work',
    'tree::the_tree_alone_runs_under_the_ports_rules',
    'tree::without_a_stage_plant_waiting_does_nothing',

    # university
    'university::a_university_is_founded_and_closed_by_hand',
    'university::the_book_founds_a_university_in_the_seat_and_its_students_come',
    'university::with_the_university_off_the_purse_has_its_seat_and_nothing_more',

    # who_works
    'who_works::nobody_is_counted_twice',

    # woods
    'woods::it_is_found_after_its_year_spreads_and_grows_the_woods_back_faster',
    'woods::with_the_rule_off_it_is_never_sought_and_the_island_is_the_island_without_it',

    # works
    'works::a_family_extends_the_works_it_has',
    'works::a_works_pays_for_its_order_before_its_owners',
    'works::the_life_cycle_conserves_money_and_is_deterministic',
    'works::the_works_of_1749_stand_on_cells_of_their_own',
    'works::works_grow_where_they_stand',
]


def main(argv):
    release, profile_name, quick, slowest, timeout, passed_on = False, None, False, 0, 1800.0, []
    if "--" in argv:
        k = argv.index("--")
        argv, passed_on = argv[:k], argv[k + 1:]
    it = iter(argv)
    try:
        for a in it:
            if a == "--release":
                release = True
            elif a == "--profile":
                profile_name = next(it)
            elif a == "--quick":
                quick = True
            elif a == "--slowest":
                slowest = int(next(it))
            elif a == "--timeout":
                timeout = float(next(it))
            elif a in ("-h", "--help"):
                print(__doc__)
                return 0
            else:
                print("unknown option %r\n%s" % (a, __doc__.splitlines()[2]), file=sys.stderr)
                return 2
    except (StopIteration, ValueError):
        print("option %r wants a value after it\n%s" % (a, __doc__.splitlines()[2]), file=sys.stderr)
        return 2
    if release and profile_name:
        print("--release and --profile cannot both be given (--release is --profile release)", file=sys.stderr)
        return 2
    if quick:
        # --exact: a name leaves out that test alone, not every test whose name contains it (it also
        # makes a name given after -- match whole names only)
        passed_on = passed_on + ["--exact"] + [x for name in QUICK_SKIPS for x in ("--skip", name)]
    # the test harness's own clock for each test: an unstable option of the harness, which the
    # variable below opens to it in the test programs only (the build and the doc tests never see it)
    timed = ["-Zunstable-options", "--report-time"] if slowest else []
    profile = ["--release"] if release else (["--profile", profile_name] if profile_name else [])
    t0 = time.time()
    # 1. the build, as cargo test does it, of the library, the command and the programs of tests/
    # (--tests: every target that is tested); cargo's own messages go to the terminal
    build = ["cargo", "test", "-p", "isostate-core", "--no-run", "--tests", "--message-format=json-render-diagnostics"] + profile
    proc = subprocess.run(build, cwd=HERE, stdout=subprocess.PIPE, text=True, errors="replace")
    if proc.returncode == 0 and not quick:
        # the examples, which cargo test would build too so that one that no longer compiles fails:
        # checked, which finds the same faults without making or linking ninety-six programs
        check = ["cargo", "check", "-p", "isostate-core", "--examples"] + profile
        checked = subprocess.run(check, cwd=HERE)
        if checked.returncode != 0:
            print("tests: the examples do not compile (%s), so nothing was run" % " ".join(check), file=sys.stderr)
            return checked.returncode
    programs = []
    for line in proc.stdout.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") == "compiler-artifact" and m.get("profile", {}).get("test") and m.get("executable"):
            kind = m["target"]["kind"][0]
            name = m["target"]["name"] if kind == "test" else "%s (%s)" % (m["target"]["name"], kind)
            programs.append((name, [m["executable"]] + passed_on + timed))
    if proc.returncode != 0:
        print("tests: the build failed (%s), so nothing was run" % " ".join(build), file=sys.stderr)
        return proc.returncode or 1
    if not programs:
        print("tests: the build gave no test programs", file=sys.stderr)
        return 1
    built = time.time() - t0
    # the doc tests, which cargo test runs last, as one more program beside the others
    programs.append(("doc tests", ["cargo", "test", "-p", "isostate-core", "--doc"] + profile + (["--"] + passed_on if passed_on else [])))
    print("built %d test programs in %.0f s; running them and the doc tests all at once" % (len(programs) - 1, built), flush=True)
    # 2. every program at once, each in the package's folder, as cargo runs it
    env = dict(os.environ, CARGO_MANIFEST_DIR=HERE, CARGO_PKG_NAME="isostate-core")
    # the planets the tests play on (the land as it comes is a piece of a globe, cut from a planet that
    # takes about a minute to make): kept in a folder of the tests' own from one run to the next, unless
    # the caller names one (the gate names its own). It is never pruned; a planet is made again only
    # when the globe's format or the workspace's version changes.
    if not env.get("ISOSTATE_GLOBE_CACHE"):
        env["ISOSTATE_GLOBE_CACHE"] = os.path.join(tempfile.gettempdir(), "isostate-globe-tests")
        os.makedirs(env["ISOSTATE_GLOBE_CACHE"], exist_ok=True)
    env_timed = dict(env, RUSTC_BOOTSTRAP="1") if slowest else env
    logs = tempfile.mkdtemp(prefix="isostate-tests-")
    running = []
    for name, cmd in programs:
        log = open(os.path.join(logs, re.sub(r"[^A-Za-z0-9_.-]", "_", name) + ".log"), "w+", encoding="utf-8", errors="replace")
        try:
            p = subprocess.Popen(cmd, cwd=HERE, env=env if name == "doc tests" else env_timed, stdout=log, stderr=subprocess.STDOUT)
        except OSError as e:
            log.write("could not start %s: %s\n" % (cmd[0], e))
            p = None
        running.append((name, p, time.time(), log))
    done, times = [], []
    while running:
        for r in list(running):
            name, p, start, log = r
            rc = -1 if p is None else p.poll()
            if rc is None and time.time() - start > timeout:
                p.kill()
                p.wait()
                log.write("\n(stopped: still running after %.0f s, the time limit)\n" % timeout)
                rc = -2
            if rc is None:
                continue
            seconds = time.time() - start
            log.flush()
            log.seek(0)
            text = log.read()
            log.close()
            counts = [0, 0, 0, 0]
            for m in re.finditer(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out", text, flags=re.M):
                for k in range(4):
                    counts[k] += int(m.group(k + 1))
            for m in re.finditer(r"^test (\S+) \.\.\. \w+ <([\d.]+)s>", text, flags=re.M):
                times.append((float(m.group(2)), name, m.group(1)))
            ok = rc == 0
            print("  %-6s %6.1f s  %-24s %d passed, %d failed, %d ignored%s" % ("ok" if ok else "FAILED", seconds, name, *counts[:3],
                ", %d left out" % counts[3] if counts[3] else ""), flush=True)
            done.append((name, ok, rc, counts, text))
            running.remove(r)
        time.sleep(0.2)
    failed = [d for d in done if not d[1]]
    for name, _, rc, _, text in failed:
        why = {-1: "it would not start", -2: "it ran past the time limit"}.get(rc, "exit code %d" % rc)
        print("\n---- %s failed (%s); its output:\n%s" % (name, why, text.rstrip()))
    total = [sum(d[3][k] for d in done) for k in range(4)]
    end = time.time()
    if slowest:
        print("\nthe %d slowest tests:" % min(slowest, len(times)))
        for seconds, program, test in sorted(times, reverse=True)[:slowest]:
            print("  %7.1f s  %-16s %s" % (seconds, program, test))
    print("\ntests: %d programs, %d passed, %d failed, %d ignored%s; %d program(s) failed; built in %.0f s, ran in %.0f s, %.0f s in all%s" % (
        len(done), total[0], total[1], total[2], ", %d left out by --quick" % total[3] if quick else "", len(failed), built,
        end - t0 - built, end - t0, "; their output is kept in " + logs if failed else ""), flush=True)
    if not failed:
        # the output is worth keeping only when something failed, and then it is printed above
        for f in os.listdir(logs):
            os.remove(os.path.join(logs, f))
        os.rmdir(logs)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
