# Marking a version

About once a week, when main holds a game worth trying, it is marked as a version (0.7.0, 0.8.0, ...) and put on GitHub's releases page, so that it can be played on Windows, a Mac or Linux with no Rust and no repository. The Windows zip is made here and published by hand. The Mac and Linux archives are built on GitHub's machines once the version is published.

## The routine

1. On main, at origin's main, with nothing changed: raise `version` under `[workspace.package]` in `Cargo.toml` if the last version is tagged (the third number is for a mended version of the same week; until Stella has gone through the core systems it goes up for every version, 0.10.1, 0.10.2 and on, and none is called 0.11: [START.md](START.md), the first rule). Write or finish the version's part at the head of `docs/WHATS-NEW.md`: a `## VERSION` heading and its points. The game shows it on its What's new card, and the notes of step 8 begin with it. No version has to open an older one's saved games ([START.md](START.md), the first rule); say in one line there, and in `FIRST_GAME` in `tools/release.py`, which every archive's README.txt carries, which ones it opens. Take the recorded games again ([rules/README.md](rules/README.md)) and land with `--full`, which runs the whole set of tests. A slow test that fails only because a history now turns out otherwise is set aside with a note, not chased.
2. `python tools/release.py`. It refuses unless the checkout is clean, at origin's main, and its version not yet tagged.
3. It builds the game: `cargo build --profile dist -p isostate-viewer`, with the machine's folders taken out of the program, in `target/dist`. Ten to twenty-five minutes. The folder takes 4 GB and may be deleted between versions.
4. The program it built makes the planet the version carries: `isolated-state.exe --carry-planets dist/planets/VERSION-COMMIT` (below).
5. It gathers `dist/isolated-state-VERSION-windows-x64.zip`: the program, a README.txt for a player, the carried planets in `planets\`, `docs/BACKLOG.md` and `docs/DEVLOG.md` (the game reads them for its cards, from `docs\` beside the program), `docs/WHATS-NEW.md`, and the licences.
6. It looks for the home folder, the user name, and git's name and address in the program and in every file of the zip, and stops if it finds any.
7. It unpacks the zip into an empty folder away from the repository and has the game take one picture there with nobody at the window (a sandbox five years in), kept as `dist/isolated-state-VERSION-trial.png`. It stops unless the picture is there and not blank, and if the trial made a planet of its own instead of reading the carried one. Look at the picture. The trial never meets the start page: double-click the unpacked program once to see what a player sees first.
8. It writes `dist/isolated-state-VERSION-notes.md`: which archive is for which machine, the version's part of `docs/WHATS-NEW.md`, then the devlog's entries since the last tag. Read it and shorten it: it is a first draft. Stella's rule of 15 December 2026: **any funny changelog line makes it into the release notes**. Look for them in the devlog, the faults and the builders' notes since the last tag, and give each its place. Her example: "A slowly growing pile of rocks is not a house." A funny line is still a true one.
9. It prints the three commands that tag and publish the version and runs neither: `git tag -a`, `git push origin vVERSION`, `gh release create ... --prerelease`.
10. Run them. Give players the version's page (`/releases/tag/vVERSION`, printed whole), not `releases/latest`, which shows no pre-release.
11. Publishing starts the Mac and Linux builds. About half an hour later, look at their pictures and check that both archives are on the page.

`python tools/release.py --practice` does steps 2 to 9 from wherever the checkout stands, its refusals turned into warnings. It publishes nothing.

## The carried planet

A game is played on a region of a planet, and a planet is made the first time its number is played: about a minute on a fast desktop. It is then kept in `planets` in the saves folder (the last four). So that a first game does not wait, a version carries the planet the start page offers first, planet 7 as it comes, and the five ready planets of the new-game page (30, 1, 34, 38 and 39: `carried::READY`), in `planets` beside the program (in the Mac's app, `Contents/Resources/planets`).

- The game looks in the saves folder first and beside the program second, and makes the planet only if neither has it (`globeland::set_carried_dir` in the core, `src/carried.rs` in the viewer). The carried file is read where it lies.
- Six planets are carried: planet 7 as it comes (`carried::FIRST`; a test holds that the start page's first game is on it) and the five of `carried::READY`. Each adds about 33 MB, its region (about 20 MB since the region is twice the area, 20 December 2026) and its globe, so a zip is about 160 MiB.
- Each platform's archive carries a planet made by its own program. A planet and a game are meant to be the same to the byte everywhere, but each platform makes its own, so that the planet a version carries is the one its program would make.
- Each carried planet has its globe beside it, `planet-N-KEY-VIEWKEY.globe`, what the planet's own view draws (`isostate-planet`, about 12.5 MB, already deflated), so that the first visit to the globe opens at once and does not make the planet. `--carry-planets` makes the planet once for both, prints both names, and the release packs both. (Until 0.7.0 the second file was `planet-N-KEY.views`, the start page's small map of the planet, which nothing draws now.)

### How a planet is named

A carried planet is used only if its name is the one this game would give it: `planet-N-KEY.bin` (`globeland::cache_path`). The key is a hash of:

- the file's format, `globeland::FORMAT` (raise it by hand when the layout changes);
- the maker's key, taken when the program is built (`crates/isostate-core/build.rs`; `globeland/maker.rs` says what and why): every file of `crates/isostate-globe`, the core's `globeland/planet.rs`, the `Cargo.lock` entries of the crates the globe uses that make numbers (`libm`, `rand`, `rand_core`, `rand_pcg`), and `rustc -V`;
- the planet's number and every setting.

The code is read without comments and with one kind of line ending, so only a change of code moves the key. The version is not in it: a new version that changed none of this keeps every player's planets. `isostate-core planet-key` prints the key and planet 7's file name without making it. `crates/isostate-core/tests/planet_key.rs` fails if the planet's making reaches code the key does not hold. The key holds nothing of the machine. The planet's own view keeps its globe as `planet-N-KEY-VIEWKEY.globe`, the view key a hash of the planet crate's `src/globe.rs`.

## The Mac and Linux builds

Publishing a release starts `.github/workflows/mac-linux.yml`. It checks out the tag and runs `python tools/release.py --ci linux-x64` and `--ci macos`: the same build, the same search (for the home folder only), the same trial, and a carried planet made by that platform's program. No notes and no commands.

- **Linux**: built on Ubuntu 22.04, so the program asks for glibc 2.35 and no later. `isolated-state-VERSION-linux-x64.tar.gz` (a .tar.gz keeps the program's mode). The trial draws in software.
- **Mac**: one program for Apple silicon and one for Intel, joined with `lipo`. `isolated-state-VERSION-macos.zip` holds `Isolated State.app`, signed ad hoc. The planet is laid inside the app before signing. The trial takes the picture with both programs, the Intel one under Rosetta.
- **The game's checksum** (`crates/isostate-core/tests/golden_game.rs`, both starts to 1775) runs on Linux, Apple silicon and Intel against the hashes taken on Windows. A failed checksum still lets its job finish: read the job summary for both starts before marking a version. `ISOSTATE_GOLDEN_DUMP=DIR` writes the run's files for a diff.
- When both pass, a last job adds the two archives to the release. `gh run list --workflow mac-linux.yml`, then `gh run download NUMBER --pattern '*' --dir dist/run-NUMBER` fetches the pictures.
- A failed job adds nothing. `gh run view NUMBER --log-failed` says why; `gh run rerun NUMBER --failed` after a fault of GitHub's.
- `gh workflow run mac-linux.yml -f tag=vVERSION` builds a tag again and replaces its archives. `-f quick=true` tries the workflow on main in the `work` profile and publishes nothing.
- The builds cost nothing: the repository is public.

Neither build has been played at a real Mac or Linux desktop. The Mac's app is not notarised, so macOS asks once (below).

`.github/workflows/history-mac.yml` runs on request (`gh workflow run history-mac.yml --ref BRANCH`). It plays one Intel test program on an Intel Mac and under Rosetta, to find where the two histories part. `ISOSTATE_GOLDEN_TRACE=1` (or `serial`) with `--features wage-trace` does the same on any machine.

## The toolchain

The checkout and the workflows take Rust's version from `rust-toolchain.toml`. Check `rustc -V` in the checkout before building: a local override can win over the file.

Change the compiler on a branch of its own. Its version is in every planet's key, so each planet is made again once. Before landing, run on Windows and Linux:

```
cargo test --locked --profile work -p isostate-core --test golden_game
cargo test --locked --profile work -p isostate-core --test all -- same_maths:: test_land:: planet_key::
```

After landing, try the workflow on main with `quick` and read the checksum step for each target.

## What a player needs

- **Windows** 10 or 11, 64-bit, with graphics that do DirectX 12 or Vulkan.
- **Mac**: macOS 11 or later, Apple silicon or Intel.
- **Linux**: 64-bit x86, glibc 2.35 or later (Ubuntu 22.04, Debian 12, Fedora 36, SteamOS 3), X11 or Wayland, and a Vulkan driver.
- Nothing installed: the program carries its content, look, font and shaders. On Windows unpack the zip anywhere and double-click `isolated-state.exe`. On a Mac open the app. On Linux start `./isolated-state`.

## The warnings

The programs are not signed by a developer the systems know.

- **Windows**: SmartScreen says "Windows protected your PC". Click **More info**, then **Run anyway**. It asks again for each new version.
- **Mac**: macOS says it could not check the app. Click Done, open System Settings, Privacy & Security, and click **Open Anyway** by the line about Isolated State. On macOS 14 or earlier, Control-click the app and choose Open. If it says the app "is damaged": `xattr -dr com.apple.quarantine "Isolated State.app"`.
- **Linux** asks nothing.

## Saves and notes

The game keeps saves, notes (N) and planets in the system's usual place:

- Windows: `%APPDATA%\Isolated State\matter-saves`
- Mac: `~/Library/Application Support/Isolated State/matter-saves`
- Linux: `~/.local/share/isolated-state/matter-saves`, or under `$XDG_DATA_HOME`

The folder belongs to the machine and the account, not to the game's folder. A new version does not have to open an older one's saves, and refuses them in one sentence. Deleting the game deletes no save and no note. The games of 0.6.0 and earlier are kept in `saves` beside it, and this game cannot open them.

Notes stay on the machine they were made on. To bring them home, copy that machine's `notes` folder into a folder of its own inside the home machine's `notes` (two machines' notes of one day share names). `ISOSTATE_SAVES=FOLDER` keeps everything in another folder instead.
