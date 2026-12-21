#!/usr/bin/env python3
"""Roll an expedition: something to try in the game that no test would think of.

Stella, 21 December 2026: "maybe you could like write some kind of
randomization tool that would create a multi-dimensional grid of possibilities
across just dozens and dozens of metrics, like as many as you could think of,
and then we'll randomize out a thing to try. And it's also even fine if some
of those things are impossible. You just keep running the randomizer until you
get something that's like a good investigation thing."

    python tools/expedition.py              five cards, from the clock
    python tools/expedition.py --count 12   twelve
    python tools/expedition.py --seed 4107  that card again
    python tools/expedition.py --list       every dimension and its answers

A card is a planet, a start, a year, a place, a thing to follow, a way of
looking, perhaps a rule changed or an edit made by hand, somebody to be, and a
question to bring an answer back to. Some cards cannot be played. Roll again.
Play a card with the viewer's script (crates/isostate-viewer/src/script.rs),
take pictures, look at each, and write down what you saw.

A dimension is a list of answers. An answer written (weight, "words") is that
many times as likely as one written plainly. Add freely: a dull answer costs a
roll, a missing one is never tried.
"""

import argparse
import random
import sys
import time

DIMENSIONS = [
    ("Planet", [
        (3, "planet 7, the one a first game is played on"),
        "planet 1", "planet 2", "planet 3", "planet 4", "planet 5", "planet 6", "planet 8",
        "a planet nobody has played: pick a number over 20 (it takes some minutes to make)",
    ]),
    ("Start", [
        (5, "half settled, as a first game begins"),
        (2, "settled whole"),
        (3, "landfall: one harbour town"),
    ]),
    ("The region", [
        (6, "as it comes"),
        "set at 52 degrees north (--island lat=52,lon=0)",
        "set near the equator",
        "set far north, where the snow lies",
        "with no coal in the ground, if the settings allow it",
        "with twice the ore",
        "with half the people it would open with",
        "with twice the people it would open with",
    ]),
    ("Play until", [
        "1751, the first year only", "1765", "1790", "1810", "1830", "1850", "1875",
        "1900", "1925", "1950", "1975", "2000", "2025", (2, "2050, the end"),
    ]),
    ("Stop in", ["January", "April", "July", "October"]),
    ("How to play there", [
        (3, "straight through at top speed"),
        "a year at a time, looking at every year's end for the last ten years",
        "twenty-five years at a time with Run on, a picture at each stop",
        "to the year, then drag the timeline back fifty years and forward again",
        "at the slowest speed for one whole year, watching the months",
        "paused in the first month, with every panel opened before the clock moves",
    ]),
    ("Go to", [
        "the largest town", "the smallest town", "the newest town", "the oldest town",
        "a town that has shrunk", "the town furthest from the sea", "the harbour",
        "the edge of the settled land", "the emptiest land on the map",
        "the busiest road, half way between its towns", "where a canal meets a river",
        "a railway's end", "a pit at work", "a pit that has closed", "the highest ground",
        "a river's mouth", "the largest works on the map", "a works that has just opened",
        "wherever the newest item of News happened", "a farm far from any town",
        "the place a first-time player's eye would go to first",
    ]),
    ("Follow", [
        "a food", "a fuel", "an ore", "a metal", "a cloth or what it is spun from",
        "a machine", "a chemical", "something a house is built of", "a service",
        "the dearest good there is", "the good made in the fewest towns",
        "a good first made in the last ten years", "a good nobody makes any more",
        "the good the most hands make", "a good the region cannot make at all",
        "the wage", "the land's rent", "the people of one town, by age",
        "one idea, from where it was found to where it is used",
        "one works, from its founding", "one law of the book", "money itself",
    ]),
    ("Look through", [
        "the Goods tab", "the People tab", "the Towns tab", "the Ideas tab",
        "the Money tab", "the News", "the Rules tab", "the Edit tab",
        "a good's card: Made from, Goes into, By chain",
        "the map: Who makes it", "the map: Where it goes", "the map: What it costs",
        "the map: Deposits", "the map: Rent", "the map: Reach",
        "the map: Workers on the land", "the map: Market areas", "the map: Traffic",
        "the map: Residents", "the map: Town growth", "the map: Wages",
        "the map: People per km2", "the map: Migration",
        "the map: More views, the one whose name you understand least",
        "the cut through the ground", "the globe", "a town's own card",
        "a works' own card", "the graph inside a tooltip", "the timeline at the foot",
        "the help card (H) and its backlog",
    ]),
    ("And beside it", [
        (4, "nothing more"),
        "a second map view laid over the first",
        "the same view fifty years earlier",
        "the same view on the other half of the region",
        "the base changed: diorama, faded, paper, each once",
        "the interface put out of sight (Tab), for the picture alone",
    ]),
    ("Stand", [
        (3, "at the height the game opens at"),
        "as high as the camera goes, the whole region in one picture",
        "as close as the camera goes, in a street",
        "low, looking along a road or a river",
        "straight down",
        "turned to face south, then east, then north",
    ]),
    ("A rule changed", [
        (8, "none"),
        "the land's rent paid to everybody by head",
        "no school at all", "school for thirteen years", "a pension as early and as large as the chips allow",
        "money's growth: None", "money's growth: Double",
        "ideas found slower (the pace)", "ideas found faster (the pace)",
        "one rule of the Rules tab switched off: the one you would least expect to matter",
        "one rule of the Rules tab switched off: the one you would most expect to break the game",
        "every chip on one row tried in turn, ten years each",
    ]),
    ("Changed in", [
        (3, "the first month"), "1800", "1850", "1900",
        "fifty years before the year you play to", "the last year but ten",
    ]),
    ("An edit by hand", [
        (8, "none"),
        "found a town in the emptiest land", "found a town beside the largest town",
        "close the largest works", "forbid one method in one town: the one that town lives on",
        "a bad harvest", "three bad harvests running", "double one town's people",
        "halve one town's money", "give one town ten times its money",
        "discover an idea thirty years before its time", "paint a deposit under a town with the ground's brush",
        "found a university in the smallest town", "build a works where nobody would",
        "rename a town, then look for the old name anywhere",
    ]),
    ("Then", [
        (5, "let it stand"),
        "take it back after ten years (Ctrl+Z) and see what is left of it",
        "take it back at once and check that nothing moved",
        "do it again every decade",
    ]),
    ("Saving", [
        (6, "nothing"),
        "save half way, leave for the start page, open the save, go on",
        "Begin again half way, and compare the second game with the first",
        "leave and come back three times",
    ]),
    ("The window", [
        (5, "as it opens"), "small: 1280 by 720", "large: 2560 by 1440", "tall and narrow",
    ]),
    ("Be", [
        "somebody who has never seen the game and has ten minutes",
        "an economic historian who distrusts every number",
        "a city-builder player hunting for a pretty view",
        "a bug hunter", "a child who clicks everything",
        "somebody looking for the wage equation: what pins the wage here?",
        "somebody following one good from the ground to the table",
        "a landlord's accountant", "a labourer's wife in the smallest town",
        "somebody who reads only the News", "a geologist", "a railway promoter",
        "somebody who wants to break it", "Stella, coming back after a week away",
    ]),
    ("Bring back an answer to", [
        (3, "why is that there?"),
        "what did you expect here, and what did you get?",
        "what is the ugliest thing on the screen?",
        "what is the best thing on the screen?",
        "which number here is surely wrong, and what should it be?",
        "what did you want to click that could not be clicked?",
        "what changed here in fifty years, and does the game tell you why?",
        "who is poor here, and why?", "who is rich here, and from what?",
        "what would you build here, and does the game agree?",
        "what does the game say that you do not believe?",
        "what took too long?", "what jumped, flickered or moved under the pointer?",
        "what word on the screen did you have to read twice?",
        "where does this good go, and can you follow it all the way?",
        "what is missing from this picture that 1850 would have had?",
    ]),
    ("Bring back a number", [
        "the real wage, and whether you believe it", "one price, with its graph",
        "the people of the place, with their graph", "the rent of the ground you stand on",
        "the hands on the land, as a share", "work's share of income",
        "how long the year took to play", "how many works stand in sight",
        "the number of the screen's rows that read nothing or n/a",
        "the largest number on the screen, and what it counts",
    ]),
    ("Set it beside", [
        (4, "nothing"),
        "the same place fifty years earlier", "another town of the same region",
        "the same year on another planet", "the same game without your change",
        "what England had in that year, from a source you open",
    ]),
    ("Count", [
        (4, "nothing"),
        "the roads into the town", "the works with a chimney", "the fields of each crop round it",
        "the ships in the harbour", "the towns with a railway", "the goods on one shelf",
        "the clicks it takes to learn why one price is what it is",
    ]),
    ("Pictures", ["six", "eight", "twelve", "twenty, one of every stop"]),
]


def weighted(answers):
    """The answers, each as many times as its weight."""
    out = []
    for answer in answers:
        if isinstance(answer, tuple):
            out.extend([answer[1]] * answer[0])
        else:
            out.append(answer)
    return out


def roll(seed):
    """One card: an answer for every dimension, the same for the same seed."""
    rng = random.Random(seed)
    return [(name, rng.choice(weighted(answers))) for name, answers in DIMENSIONS]


def size():
    """How many different cards there are."""
    n = 1
    for _, answers in DIMENSIONS:
        n *= len(answers)
    return n


def main():
    parser = argparse.ArgumentParser(description="Roll an expedition into the game.")
    parser.add_argument("--seed", type=int, help="the card of this number")
    parser.add_argument("--count", type=int, default=5, help="how many cards (five)")
    parser.add_argument("--list", action="store_true", help="every dimension and its answers")
    args = parser.parse_args()
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")

    if args.list:
        for name, answers in DIMENSIONS:
            print(f"{name} ({len(answers)})")
            for answer in answers:
                weight, words = answer if isinstance(answer, tuple) else (1, answer)
                print(f"    {words}" + (f"  (x{weight})" if weight > 1 else ""))
        print(f"\n{len(DIMENSIONS)} dimensions, {size():.3g} cards.")
        return

    seeds = [args.seed] if args.seed is not None else [
        random.Random(time.time_ns() + i).randrange(1000, 100000) for i in range(args.count)
    ]
    for seed in seeds:
        print(f"Expedition {seed}")
        for name, answer in roll(seed):
            print(f"    {name + ':':26}{answer}")
        print()
    print("A card that cannot be played is no fault: roll again. Keep the number of the one you play.")


if __name__ == "__main__":
    main()
