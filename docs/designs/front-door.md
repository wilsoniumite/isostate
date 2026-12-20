# The front door: one window, the planet page, named planets

![Sketch of the planet page](img/planet-sketch.jpg)

Stella liked this sketch on 17 December 2026 ("I actually really liked all your layout tests"). Her wishes for it, the same day: "maybe the planet screen and the game start screen need to really be the same", "you'll maybe either generate a new planet, or you'll load a planet from a list of saved named planets", "I want to see the planet like moving even while it's loading", "I don't think there's a flat mode for the planet. I think somehow that got lost when I asked for it", "it should ask you to name the save game", and "when the game starts, it shouldn't close the window and go back to the command line".

## Today

- Menu, planet, Loading and game are states of one program in one window (`program.rs`). A state's end removes what it made. Piece 1 is built.
- A planet made in the view is watched as it forms (`isostate-globe`, `progress::watch`, Lexi's round 171): a picture of the plates after every step of every era, with each step's turn, is handed over while it is made, the planet the same to the bit. The film grows on the timeline and moves the crust between pictures as the plates moved it (`Film::between`). A planet kept or in hand has the eras' ends alone, moved by each era's turn.
- The globe has nine layers, the plates' film, and a region picked by a click. Its settings are on another card, and nine of 25 are shown.
- The only flat map is a thumbnail. Planets have no names: a hash, and the newest four are kept.

## To build, in this order

1. **One window.** Menu, planet and game are states of one Bevy program. Startup systems move to the state's entry, and everything a state made goes when it ends. The planet view is already a plugin that lives in the page's window, which shows the way. The second program, its arguments passed on and the Copy command button go.
2. **The plates move while they are made.** Built (Lexi's round 171, landed 20 December 2026). A callback, or a shared slot like `progress.rs`, hands each era's frame over as it is finished. The film grows on the timeline and can be dragged back while the rest is made. The planet must come out the same to the bit. Then the plates slide between eras (each plate's spin is known) where the film now fades.
3. **The planet page** as in the sketch: planets on the left, the globe or the flat map in the middle, settings and the region on the right, time along the bottom. Start here begins the game and asks for its name.
4. **The flat map** is the whole ball laid out by latitude and longitude, with the same layers and the same click.
5. **Named planets.** A planet is kept as a small file: its name, number, settings, the maker's version, and the planet it was made from. The globe's picture (about 14 MB) is kept beside it. A kept planet is never deleted by the game. When a new version would make it differently, the page says so and offers to make it again.
6. **Make again from a step.** Settings sit in three groups: plates and crust, water and ice, what lies in the ground. Changing the second keeps the plates. Changing the third keeps the land. To go back to an era, the planet keeps a checkpoint for each. One part of the map alone cannot be made again, because wind, sea and plates are one system.

## Done when

You can make a planet and watch it form, name it, change the rain without losing the plates, look at it flat, pick a region, name the game and play, in one window that never closes.

Facts and file lines behind this page: the stock-take of 17 December, in the handover.
