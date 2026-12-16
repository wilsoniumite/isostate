# Marking a version

About once a week, when main holds a game worth trying, it is marked as a version (0.1.0, 0.2.0, ...) and put on GitHub's releases page, so that the game can be played on a Windows machine, a Mac or a Linux machine with no Rust and no repository. The Windows zip is made and published by hand: the managing session chooses the week's version, runs one command, reads what it printed, and publishes. The Mac and Linux archives follow by themselves, built on GitHub's machines once the version is published.

## The routine

1. On main, at origin's main, with nothing changed: raise `version` under `[workspace.package]` in `Cargo.toml` if the last version is already tagged (0.1.0 to 0.2.0; the third number is for a mended version of the same week). Write the version's part at the head of `docs/WHATS-NEW.md` too, a `## VERSION` heading and its points, or finish the part that pieces landed since the last tag have already opened under that number (a published version's part is closed): the game shows it at the head of its What's new card, and the notes of step 8 begin with it. If the last version's saved games cannot be gone on with, say so there and in `FIRST_GAME` in `tools/release.py`, which every archive's README.txt carries. Commit and push that.
2. `python tools/release.py`. It refuses unless the checkout is clean, at origin's main and its version not yet tagged.
3. It builds the game (`cargo build --profile dist -p isostate-viewer`, with the machine's folders taken out of the program, in `target/dist`): 10.6 minutes from nothing, and about as long after any new commit, because most of it is the game's own code built in one piece and optimised whole.
4. It has the program it has just built make the planet the version carries (see The carried planet, below): `isolated-state.exe --carry-planets dist/planets/VERSION-COMMIT`. It is done by this version's own program, because a planet's file is named by a key of the code that makes planets, the planet's number and its settings, and the game reads only a file of the name it would make itself. The version is not in the name (since 15 December 2026), so raising it moves no planet's name. A planet is never copied from a saved games' folder or from an earlier version. Run again on the same commit, it finds the planet whole and makes nothing.
5. It gathers `dist/isolated-state-VERSION-windows-x64.zip`: the program, a README.txt for a player, the carried planet in `planets\`, `docs/BACKLOG.md` and `docs/DEVLOG.md` for the backlog card and the What's new card (the only pages the game reads from disk; it looks for them in `docs\` beside the program), `docs/WHATS-NEW.md` to read, and the licences.
6. It looks for the home folder, the user name, and git's name and address in the program and in every file of the zip, and stops if it finds any.
7. It unpacks the zip into an empty folder in the system's temporary folder, away from the repository, and has the game take one picture there with nobody at the window (a sandbox five years in); it stops unless the picture is there and is not blank, and keeps it as `dist/isolated-state-VERSION-trial.png`. The trial's saved games' folder is empty, so the game has to read the carried planet: the command stops if the trial left a planet of its own making there. Look at the picture. A double click (a start with no arguments) opens the start page, which the trial, started with arguments, never meets: to see what a player sees first, double-click the unpacked program once.
8. It writes `dist/isolated-state-VERSION-notes.md`: a few lines on which archive is for which machine, then the version's part of `docs/WHATS-NEW.md` under "What's new", then the devlog's entries since the last version's tag, sorted into what is in the game and what is in the economy. Read it through and shorten it: it is a first draft. Keep every funny line while shortening: Stella's rule of 15 December 2026 is that any funny changelog line makes it into the release notes. Look for them in the devlog's entries, the faults and the builders' notes since the last tag, and give each one its place in the notes (her example, from the design of houses as a stock of room: "A slowly growing pile of rocks is not a house"). A funny line is still a true one: the model's real behaviour, said plainly.
9. It prints the three commands that tag the version and publish it, and runs neither: `git tag -a`, `git push origin vVERSION`, `gh release create ... --prerelease`.
10. Run them. The zip is then on the version's page, the repository's address followed by `/releases/tag/vVERSION` (the command prints it whole), to download from anywhere. Give that page, not `releases/latest`: a pre-release is not what `latest` shows, and GitHub answers 404 there while every version is a pre-release.
11. Publishing starts the Mac and Linux builds (below). About half an hour later, look at their pictures, and check that the two archives are on the version's page.
12. `python tools/release.py --practice` does steps 2 to 9 from wherever the checkout stands, its refusals turned into warnings, to try the command itself; it publishes nothing either, and what it prints is not to be run.

On 26 November 2026, on a machine shared with other builds, the whole command took 11.2 minutes from an empty build folder (the build 10.6, the trial 12 seconds), 16.3 minutes after a new commit with the other crates already built (the build 15.7, the machine busier), and 0.6 minutes run again on the same commit. The zip is 28 MiB, the program in it 87.5 MiB. On 5 December 2026, with the carried planet and a machine running two sets of tests beside it, a practice took 26.3 minutes (the build 24.0, the planet 1.6, the trial 13 seconds); the zip is 34.3 MiB, the program 96.1 MiB and the planet 9.1 MiB, about 3.5 MiB of the zip. The build folder, `target/dist`, takes 4 GB of the disk; it may be deleted between versions, at the price of the next build starting from nothing.

## The carried planet

A game is played on a region of a planet, and a planet is made the first time its number is played: about a minute on a fast desktop, longer on a laptop, with the start page or the terminal saying so. It is then kept in `planets\` in the saved games' folder (the four last played). So that a new player's first game does not begin with that wait, a version carries the planet of the game the start page offers first: planet 7 with the usual settings, in a folder `planets` beside the program (in the Mac's app, `Contents/Resources/planets`).

- The game looks in the saved games' folder first and beside the program second, and makes the planet only if neither has it (`globeland::set_carried_dir` in the core, `src/carried.rs` in the viewer). The carried file is read where it lies; nothing is copied into the saved games' folder.
- A carried planet is used only if its name is the one this game would give it: `planet-NUMBER-KEY.bin`, the key a hash of the file format, the maker's key (below), the number and every setting of the planet (`globeland::cache_path`). A planet made by other code, or with other settings, has another name and is not read; that planet is made as before.
- **How a planet is named** (since 15 December 2026; until then the key held the game's version, so every version made every player's planets again, 100 to 164 s each in the 0.5.0 tryout, and every sweep and gate after a version made its planets again once, 35 minutes after 0.5.0's). The maker's key is a hash of the code that makes a planet, taken when the program is built (`crates/isostate-core/build.rs`; `globeland/maker.rs` says what and why): every file of the globe crate (`crates/isostate-globe/src` and its `Cargo.toml`); the core's `globeland/planet.rs`, which holds all of the planet's making from the globe crate to the file's bytes and reaches nothing else of the core but the settings; the versions and checksums in `Cargo.lock` of the crates the globe uses that make numbers (`libm`, `rand`, `rand_core`, `rand_pcg`; `rayon`, `serde` and `getrandom` make none and are left out, each with its reason); and the compiler's version (`rustc -V`), since the standard library's sorts are part of a planet too. The code is read without its comments and with one kind of line ending, so a comment, a line broken otherwise, or Windows' checkout against Linux's keeps every name, and a change of one character of code moves it. A version that changed none of this keeps every player's planets; one that did makes them again, as it should; raising Rust makes them all again once. `isostate-core planet-key` prints the key and planet 7's file's name without making it, to set two builds side by side. The test `crates/isostate-core/tests/planet_key.rs` holds the hashed set closed: it fails if `planet.rs` comes to call anything of the core outside itself but the settings, if the globe reads a file or a variable the key does not hold, or if the globe comes to use a crate that is neither hashed nor said to make no number. `globeland::FORMAT` is still in the key and at the head of the file: raise it by hand when the file's layout changes. The planet's own view keeps its globe beside the planet as `planet-NUMBER-KEY-VIEWKEY.globe`, the view key a hash of its `src/globe.rs` (the planet crate's `build.rs`). The key holds nothing of the machine: no folder, no user, no host. The file itself is numbers in a fixed byte order with a checksum, and a file cut short or altered is made again. Since 0.3.1 each carried planet has a second file beside it, `planet-NUMBER-KEY.views` (86 KB), the whole planet drawn by height, climate and coal for the start page; `--carry-planets` prints both names, and the release packs both.
- Only planet 7 as it comes is carried (`carried::PLANETS`; a test holds that the start page's first game is on a carried planet). A planet with any setting moved, or another number, waits its minute once. Each further planet would add 9.1 MiB to the unpacked game and about 3.5 MiB to the archive.
- Each platform's archive carries a planet made by that platform's own program: the Mac and Linux builds run the same step on GitHub's machines. Until 0.5.0 a planet, like a game, could differ in a last digit between systems, whose mathematics libraries round differently. Since 0.5.0 the planet's mathematics is the pure-Rust `libm`'s (the globe's `FORMAT` 2), and since 15 December 2026 the economy's is too (docs/rules/README.md, "The same game everywhere"), so a planet and a game are meant to be the same to the byte on every system; but each platform still makes its own planet, so that the planet a version carries is the one its program would make.
- Measured on 5 December 2026, on the workstation, busy with other builds, with a practice archive unpacked into an empty folder and an empty saved games' folder. The trial's game (a sandbox of planet 7, five years played, one picture) took 77.6 s with the archive's `planets` folder set aside, and 12.7 s and then 9.8 s with it: the planet's making was 65 s of the first. With Planet settings open on the start page, the small map was on the page 1.1 s after it was asked for, where without the carried planet it was still not made after 45 s. The planet the game made for itself in the first case was the carried one to the byte, and so was the dev build's.
- Making the planet took the version's program 94 s in the command, with every core free to it in name and the machine busy. The dev build took 85 s, and 105 s held to four threads, about what one of GitHub's machines has.

## The Mac and Linux builds

A release published on GitHub starts `.github/workflows/mac-linux.yml` ("Mac and Linux builds" under the repository's Actions). On GitHub's machines it checks out the version's tag and runs the same command for the two other platforms, `python tools/release.py --ci linux-x64` and `--ci macos`: the same `dist` build with the machine's folders taken out, the same search of the program and the archive (for the home folder only: those machines have no names of ours to find), and the same trial, the archive unpacked away from the checkout and one picture taken with nobody at the window. Neither notes nor commands: those are the Windows command's.

- **Linux**: built on Ubuntu 22.04, the oldest GitHub offers, so that the program asks for glibc 2.35 and no later. `isolated-state-VERSION-linux-x64.tar.gz` holds `isolated-state` (a .tar.gz, because a zip unpacked on Linux often loses the mode that lets the program start), the README, the docs and the licences. Its trial draws in software (Mesa's lavapipe), since the machine has no graphics card.
- **Mac**: GitHub builds one program on Apple silicon and one on Intel. The two are joined on Apple silicon (`lipo`). `isolated-state-VERSION-macos.zip` holds `Isolated State.app`, with the docs inside it in `Contents/Resources/docs`, and beside it the README and the licences. The app is signed "ad hoc", by nobody in particular: Apple silicon runs nothing that is not signed at all, and the signature seals what the app holds. Its trial takes the picture twice, with the Apple silicon program and with the Intel one under Rosetta, and checks that the unpacked app's signature holds.
- **The carried planet** is made on each machine by the program just built there, as on Windows (`--ci` runs the same step). Linux's goes into `planets/` beside the program. The Mac's is made once, by the Apple silicon program, and laid in `Contents/Resources/planets` before the app is signed, so the signature covers it; the Intel program under Rosetta reads the same file. Each trial stops if its game made a planet of its own. On GitHub's machines the step adds two to three minutes to each job: for 0.5.0's commit (the quick run of 15 December 2026), "planet 7 made in 153 s" on Linux and "in 177 s" on the Mac, the two files of the same names and key as the Windows planet's (`planet-7-87ba0caeb034d0be`, the version's key then).
- **The game's golden test** (`crates/isostate-core/tests/golden_game.rs`) plays both starts on Linux, on Apple silicon and on Intel. Each program runs on its own processor and compares its histories with the Windows hashes. The job summary gives the result even when a failed check leaves the archives available. Read the log for both starts before marking a version. The logs distinguish two different histories on the same machine from a difference with Windows. Keep the separate [comparison under Rosetta](#when-the-two-intel-histories-disagree) for the case where an Apple silicon Mac is asked to translate the Intel program.
- When both have passed, a last job adds the two archives to the release, refusing them if their names do not carry the tag's version. The pictures stay with the run: `gh run list --workflow mac-linux.yml` gives its number, `gh run download NUMBER --pattern '*' --dir dist/run-NUMBER` fetches them (with the archives), and they can then be looked at.
- If a job fails, the release keeps what it had, and nothing half-made is added. `gh run view NUMBER --log-failed` says why. After a mend that needs no new commit (a machine of GitHub's that broke), `gh run rerun NUMBER --failed` runs the failed jobs again; otherwise the mend is a commit, and the Mac and Linux builds come with the next version.
- `gh workflow run mac-linux.yml -f tag=vVERSION` builds a version's tag again and adds its archives, replacing any there. It builds the tag's own code with the tag's own `tools/release.py`, so it cannot build a version older than the workflow: 0.1.0 has no Mac or Linux build.
- `gh workflow run mac-linux.yml -f quick=true` tries the workflow on main and publishes nothing: built in the `work` profile, which is much sooner, and kept with the run. Without `quick` it is the full build of main, also kept with the run only.
- Each build reads `rust-toolchain.toml` from the commit or tag it checks out. For old tags without that file the workflow uses Rust 1.97.1.
- The builds are free: GitHub's machines cost nothing for a public repository. On 27 November 2026, for 0.2.0's commit, Linux's job took 17 minutes (the build 13, from nothing; the picture in software 2.5), the Mac's two programs 25 and 23 minutes side by side, and the app 2 (its two pictures 32 and 39 seconds): half an hour from publishing to the archives on the page. Linux's archive is 33 MiB (the program 123 MiB), the Mac's 62 MiB (the program, both kinds in one, 208 MiB). A run with `quick` took 24 minutes, and 10 when an earlier run on the same branch had left its build behind (a run started by a release keeps none: a cache made under a tag is never found again).

What has not been done: neither build has been played at a real Mac or a real Linux desktop by us, only started on GitHub's machines. The Mac's app is not notarised (Apple's check of a developer-signed app, which needs a developer account at $99 a year), so macOS asks the player once, as below. A planet is the same on every machine since 0.5.0 (its mathematics is the pure-Rust `libm`'s). Until 15 December 2026 a game on it was not quite: the simulation's exponentials, logarithms and powers came from each system's own mathematics library, which may round a last digit differently, and the years carried such differences on. Planet 7's sandbox five years in had 133,122 people from the Mac's app on Apple silicon, 133,195 from its Intel program under Rosetta and 133,132 on Linux (0.5.0's commit, 15 December 2026; on 27 November, for 0.2.0, the Mac's two had 137,329 and 137,333). They are now the pure-Rust `libm`'s too, and the game is the same to the byte on Windows and Linux; the release workflow's golden test step says whether the Mac agrees. A save carried from one machine to another is played again there, and its opening card says if the region now stands differently.

## The toolchain

The checkout and the Mac and Linux workflow take the Rust version from `rust-toolchain.toml` at the repository root. Check `rustup show active-toolchain` and `rustc -V` in the checkout before building. A local override can take precedence over the file.

Change the compiler on a branch of its own. Its version is part of every planet's key (see “The carried planet”). Each planet will be made again the next time it is needed, except where the new version already carries it. Make the carried planet with the viewer being shipped and check the archive's trial.

Run both starts on Windows and Linux against the existing golden hashes. Check the arithmetic, island and planet key tests there too.

```
cargo test --locked --profile work -p isostate-core --test golden_game
cargo test --locked --profile work -p isostate-core --test all -- same_maths:: test_island:: planet_key::
```

Investigate any change to the hashes before proceeding. After landing, try the workflow on main with `quick` and read the golden step for Linux and for each Mac target. A failed golden step still lets its job finish successfully.

The run summary reports the [outcome before that allowance](https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#steps-context) for each target. If two runs of the same start differ, look for the earliest month and column in the log. This compares the numbers before the CSV rounds them. To keep both runs locally, set `ISOSTATE_GOLDEN_DUMP` to an empty directory for the golden test. Compare `game6-2050` with `game6-2050-again` for settled, or `landfall6-2050` with `landfall6-2050-again` for landfall. Keep the existing hashes while investigating.

### When the two Intel histories disagree

The [Intel history check](../.github/workflows/history-mac.yml)
runs on request. Start it on the branch that has the change under
test. It builds just the game test, makes no package and marks no
version.

```
gh workflow run history-mac.yml --ref main
```

The check runs one Intel executable on [two kinds of Mac](https://github.blog/changelog/2025-09-19-github-actions-macos-13-runner-image-is-closing-down/).
One plays it on Intel and the other through Rosetta on Apple
silicon. Both check the host architecture and the same SHA-256
before starting. In the first pass, the run to 1900 and the two
runs to 2050 can play together. In the second, each has its own
turn on a fresh thread. The second pass still runs after a failed
comparison in the first. Either failure fails the job. The other
Mac finishes its checks independently.

To repeat the check on another machine, set `ISOSTATE_GOLDEN_TRACE`
to `1` for concurrent histories or `serial` for one at a time and run

```
cargo test --locked --profile work -p isostate-core --test golden_game --features wage-trace -- --nocapture
```

The diagnostic build records the inputs to each town's wage search,
its result and the wage after any shortage. It checks land hiring
by plot before and after the machines and after rationing. In August
1751, August 1921 and May 1932, where earlier histories parted, it
also settles the month again from the same opening with all forty
bisections. The two searches must agree. This feature is left out
of the game and the package checks.

With tracing on, all three pairs report the first difference among
the fields watched and separately the first difference among all
eight random streams. Read December and the year's close separately.
A year's accounts are copied back to January, so a January difference
there can be the result of a change later in the year.
A change in a price followed years later by a change in draws needs
investigation back at the price. With tracing off, the usual test
still compares all the monthly readings of the two long histories
before rounding. `--test-threads=1` alone lets the three histories
of each start play together.

A disagreement under Rosetta concerns the Intel program translated
on Apple silicon. Check on Intel hardware as well before drawing a
conclusion about play there.

On [16 December](https://github.com/wilsoniumite/isostate/actions/runs/49851999194)
the very same Intel executable matched Windows twice on Intel.
Under Rosetta the settled histories first differed in January
1871 when played together. Playing one at a time, the landfall
histories first differed in June 1754. In both cases the random
streams still agreed at the time. The cause remains open.
Check both native programs at release. Keep the extra picture
under Rosetta when trying the assembled app.

## What a player needs

- **Windows** 10 or 11, 64-bit, with graphics that do DirectX 12 or Vulkan: nearly every card or laptop made since about 2015. The game finds whichever there is; it has not been tried on weak graphics (an old laptop's integrated chip), where it may be slow.
- **Mac**: macOS 11 (Big Sur) or later, Apple silicon or Intel.
- **Linux**: 64-bit on an x86 processor, glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36 or newer, SteamOS 3), X11 or Wayland, and a Vulkan driver (Mesa's for AMD and Intel, NVIDIA's own).
- Nothing installed: the program carries its content, look, font and shaders inside it. On Windows the zip is unpacked whole, anywhere, and `isolated-state.exe` double-clicked; a black window of the game's messages opens beside the game, and closing it closes the game. On a Mac the zip opens to a folder with the app in it. On Linux `./isolated-state` is started from its folder.

## The warnings

The programs are not signed by a developer the systems know (a certificate costs money every year and is not worth it for a game tried by a few people).

- **Windows**: the first time a new version is started, SmartScreen says "Windows protected your PC" and offers only "Don't run". Click **More info**, then **Run anyway**. Windows remembers that for this program; a new version asks again. A browser may also say the zip "is not commonly downloaded": keep it. If a virus scanner holds the program back, it is the same reason, and the program can be let through in the scanner's own settings.
- **Mac**: the first time the app is opened, macOS says it could not check it for malicious software, and offers only Done and Move to Trash. Click Done, open System Settings, Privacy & Security, and under the line saying Isolated State was blocked click **Open Anyway**, then **Open Anyway** again with the password. On macOS 14 or earlier, Control-click the app, choose Open, then Open. Should macOS say instead that the app "is damaged", that is the download's quarantine mark on an app it cannot check: `xattr -dr com.apple.quarantine "Isolated State.app"` in Terminal takes it off.
- **Linux** asks nothing.

## Saves and notes

The game keeps everything a player makes in the system's usual place for a program's own files: the island's autosaves, a sandbox's session, the games set aside, and in `notes/` each note typed with N, with its picture of the screen.

- Windows: `%APPDATA%\Isolated State\saves` (paste that into Explorer's address bar to open it).
- Mac: `~/Library/Application Support/Isolated State/saves` (the Finder's Go, Go to Folder).
- Linux: `~/.local/share/isolated-state/saves`, or `$XDG_DATA_HOME/isolated-state/saves` where that is set.

The folder belongs to the machine and the account, not to the game's folder, so:

- a new version unpacked beside an old one goes on with the same saves (a save made under older rules is played again under the new ones, and the opening card says if the game now stands differently). 0.3.0 is the exception: a game saved by 0.2 was played on an island, and 0.3.0 plays regions of planets, so those games do not carry over: the start page lists each, marked Unavailable, and says why. The planets a player has made are kept in `planets` in the same folder, the four last played, 9 MiB each;
- deleting the game's folder or the app deletes no save and no note;
- notes taken on another machine stay on that machine. To bring them home, copy that machine's notes folder (a USB stick, or a mail to yourself) into `%APPDATA%\Isolated State\saves\notes` at home; the managing session reads them from there at the start of a session. Notes are named by the day and their number in it, so two machines' notes of one day share names: copy those into a folder of their own inside `notes\` (`notes\away\`) rather than over the ones at home.

`ISOSTATE_SAVES=FOLDER`, set before the game is started, keeps everything in another folder instead (a folder in a cloud drive, say, which would carry the notes home by itself).
