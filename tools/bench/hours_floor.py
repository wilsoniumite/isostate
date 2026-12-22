"""One town, month by month, 1750 to 2050: what holds a wage up from below.

The bench of docs/designs/hours-floor.md. It touches no rule of the game and reads none of its files.

    python tools/bench/hours_floor.py            every table of the page
    python tools/bench/hours_floor.py floor      one table: floor, swing, once, land, weaver, orders, queue, moves,
                                                 laws, dials, check
    python tools/bench/hours_floor.py years VERSION    a version, every tenth year

Units. A hand is a man's month for hire, as the game counts it; a woman for hire is half a hand, by her pay. A month at
home is anybody's month: by hand a woman makes in it what a man does, as the game's rows have it, so whoever is paid
least for hire goes home first. The town's income is one shilling a head a month in every year, so what grows is what a
shilling buys and not the shilling: read a wage against a price, never alone.
The same numbers come out on every run: the only chance is a generator of its own with a fixed seed, and no clock is read.

What is GIVEN (picked by hand unless it says otherwise): the people, the land's yield, the share of income laid out on
plant and building, the mills' hours, the machines' cost. What COMES OUT: the wage, a month at home's price, food's and
cloth's prices, who works where. FITTED: the blind orders' queue, the households' share for wares and the share laid out
on plant, set together so that the wall reads near the game's own 2 to 6 (wage-bounds.md). Every other version runs on
the same numbers.
"""

import math
import sys
from dataclasses import dataclass, replace

START, END = 1750, 2050
HIRE = 0.40        # hands for hire a head (docs/rules/hands.md, 1750), of them
WOMEN = 0.08       # women's and children's, by the rates of hands.md laid on 1750's ages: 0.16 months at half a man's pay
PAID = 0.5         # their pay over a man's (hands.md)
TIED = 0.14        # months a head at home that no hirer takes: a seventh of the people the year through (the same page)
LAND_STEP = 0.15   # the land's step toward the hands it wants, a month (labor_adjust_ex)
WORK_STEP = 0.35   # the works' step (labor_adjust_firm)
HOME_STEP = 0.15   # how far a month at home's price moves in a month toward where the hours asked fit (line/sweep.rs)
RATE, WEAR = 0.10, 0.05
FARM = 0.55        # labour's part in a farm's crop


def path(points):
    """A line through dated points, straight in the logarithm."""
    def at(year):
        if year <= points[0][0]:
            return points[0][1]
        for (a, x), (b, y) in zip(points, points[1:]):
            if year <= b:
                return x * (y / x) ** ((year - a) / (b - a))
        return points[-1][1]
    return at


PEOPLE = path([(1750, 1.0), (1800, 1.4), (1850, 2.3), (1900, 3.6), (1950, 5.0), (2000, 6.0), (2050, 6.5)])
YIELD = path([(1750, 1.0), (1800, 1.22), (1850, 1.9), (1900, 3.6), (1950, 7.0), (2000, 16.0), (2050, 22.0)])
PLANT = path([(1750, 0.075), (1800, 0.08), (1850, 0.085), (1900, 0.09), (1950, 0.085), (2050, 0.07)])
MILL_HOURS = path([(1785, 0.35), (1820, 0.15), (1850, 0.07), (1900, 0.02), (2050, 0.003)])
MACHINE = path([(1780, 6.0), (1850, 3.0), (1900, 1.2), (1950, 0.35), (2000, 0.10), (2050, 0.05)])  # a man's month of
#                                                                      hauling by machine, over a 1750 month's wage


@dataclass(frozen=True)
class Version:
    name: str
    rule: str = "door"        # wall, switch, slow, pool, door
    step: float = 1.0         # switch: the part of the hands that goes each month
    once: str = "no"          # no: the crossing is found in the month. last: the making is asked at last month's wage.
    #                           walk: the same, and the hands walk LAND_STEP of the way. game: as the game's month could
    #                           play it, both the price at home and the hands walking
    orders: str = "read"      # blind: orders for materials ask whatever the price; read: they buy less when it is dear
    bend: float = 1.5         # how far a reading order bends to the price
    queue: float = 1.5        # blind orders that nobody filled stand and are asked again: how many months' worth are asked
    #                           at once
    wood: float = 0.5         # what a month's sawing takes in timber, over 1750's wage (0: the game today)
    saw_works: bool = False   # works come that saw and forge, as mills come for cloth
    machines: bool = False    # machines take the hauling they would do cheaper
    season: float = 0.0       # the farm's winter: its hands wanted swing this much about the year's mean
    land: str = "enclosed"    # enclosed; stint (a cow each); common (a share open to all); empty (a holding for asking)
    trade: float = 0.0        # weavers as a trade: the part that leaves it in a year when it pays less than hire (0: none)
    by_head: float = 0.0      # money a head a month that comes whether one works or not
    out_relief: float = 0.0   # paid to those out of work, over 1750's wage
    noise: float = 1.0
    seed: int = 7


class Dice:
    """A generator of the bench's own (Park and Miller)."""
    def __init__(self, seed=7):
        self.s = seed

    def bell(self):
        total = 0.0
        for _ in range(12):
            self.s = self.s * 48271 % 2147483647
            total += self.s / 2147483647
        return total - 6.0


def crossing(ask, have, lo, hi):
    """The price at which a falling `ask` meets a rising or level `have`; the bound where they never meet."""
    for _ in range(50):
        mid = math.sqrt(lo * hi)
        if ask(mid) > have(mid):
            lo = mid
        else:
            hi = mid
    return math.sqrt(lo * hi)


W0 = 1.45          # 1750's wage, near enough: the yardstick for the things given in money
WARES, CLOTH, FOOD = 0.20, 0.08, 0.20   # shares of what is left over the food floor
FOOD_FLOOR = 0.50  # of 1750's income
MATERIAL = 0.65    # the part of what is laid out on plant and building that goes to things hands make at home
WEAVER = 0.7       # a weaver's pay over a labourer's when cloth is neither short nor plenty (Allen 2017, p. 6, for 1768)
OPEN_YIELD = 1.25  # what a man's month gives on empty land at 1750's hand, over what the hired hand's last month gives


def run(v):
    dice, rows = Dice(v.seed), []
    food_scale = 1.0 / (0.23 ** FARM)          # so that 0.23 hands a head on the land feed 1750 at a price of 0.6
    farm, open_l, others, haul = 0.23, 0.0, 0.13, 0.0
    mills = saws = 0.0
    was_home, weavers = [0.0, 0.0], 0.015
    pf_seen, w, w_ref, ph = 0.6, W0, W0, W0
    harvest = lumpy = 1.0
    for month in range((END - START) * 12):
        year = START + month / 12
        n = PEOPLE(year)
        hire, tied = HIRE * n, TIED * n
        if month % 12 == 8:
            harvest = math.exp(0.06 * v.noise * dice.bell())
        lumpy = math.exp(0.8 * math.log(lumpy) + 0.05 * v.noise * dice.bell())
        if v.by_head:                           # hours chosen (docs/rules/hours.md's log of rest, solved): money that
            hire *= 1 - 0.2 * v.by_head / HIRE / w      # comes anyway keeps hours back
        winter = 1 + v.season * math.cos(2 * math.pi * (month % 12) / 12)   # over 1 in winter: fewer wanted
        crop = YIELD(year) * food_scale

        # --- who asks for hired hands at a wage -------------------------------------------------------------------
        invest = PLANT(year) * n * lumpy
        spend = n - invest
        over_floor = max(spend - FOOD_FLOOR * n * pf_seen / 0.6, 0.2 * spend)
        farm_was, open_was, others_was = farm, open_l, others

        def farm_at(x):
            want = (FARM * pf_seen * crop * (2 - winter) / x) ** (1 / (1 - FARM))
            return farm_was + LAND_STEP * (want - farm_was)

        def others_at(x):
            left = 1 - WARES - CLOTH - FOOD
            want = (left * over_floor + 0.35 * invest) / x * (1 - haul)
            return others_was + WORK_STEP * (want - others_was)

        # Land nobody takes a rent for. On a common all share, so a hand goes while the MEAN month there pays; on
        # empty land each month pays alike.
        def open_at(x):
            if v.land == "common":
                ground = 0.12
                want = ground * (pf_seen * crop / x) ** (1 / (1 - FARM))
            elif v.land == "empty":
                pays = pf_seen * YIELD(year) ** 0.5 * OPEN_YIELD * food_scale * FARM * 0.23 ** (FARM - 1)
                want = hire * min(1.0, max(0.0, 8 * math.log(max(pays / x, 1e-9)) + 0.0)) if pays > x else 0.0
            else:
                return 0.0
            return open_was + LAND_STEP * (want - open_was)

        # --- who asks for things made by hand, at a price for a month of it ------------------------------------------
        mill_cost_hours = MILL_HOURS(year)
        wood = v.wood * W0

        def cloth_hours(x):
            """Hand-loom months asked: what the buyers take at the hand's price, less what the mills give."""
            return max(CLOTH * over_floor / x - mills, 0.0)

        def wares_hours(x):
            """Implements and the like, for households; sawn wood and iron for plant and building."""
            price = x + wood
            home = WARES * over_floor / price
            orders = MATERIAL * invest / (PAID * w_ref)     # loads, as a plan reckons them: at what hours at home are paid
            if v.orders == "read":
                orders *= (price / (PAID * w_ref)) ** -v.bend
            else:
                orders *= v.queue
            return max(home + orders - saws, 0.0), orders

        w_ref += (w - w_ref) / 12               # a plan reckons at a year's wages
        cow = 0.10 * tied if v.land == "stint" else 0.0

        def making(x):
            return cloth_hours(x) + wares_hours(x)[0] + cow

        def tied_at(x):
            """Hours tied to the house are worked for what they bring, and kept as rest when it is little."""
            return tied * min(1.25, max(0.0, 1.25 - 0.18 / x))

        def hired_at(x):
            return farm_at(x) + others_at(x) + open_at(x) + (mills * mill_cost_hours + saws * 0.12)

        lo, hi = w / 2, w * 2
        keep = v.out_relief * W0

        # --- the versions ---------------------------------------------------------------------------------------------
        women, men = WOMEN / HIRE * hire / PAID, (1 - WOMEN / HIRE) * hire       # months of each for hire
        weave_pay = None

        def leavers(x, ask):
            """Months of women and of men who are better paid at home at a man's wage of x: whoever is paid least for
            hire goes first. The home is asked at what each would need to go."""
            hers = min(max(ask(PAID * x) - tied_at(PAID * x), 0.0), women)
            his = min(max(ask(x) - tied_at(x) - women, 0.0), men)
            return hers, his

        def home_price(x, ask, hers, his):
            """What a month at home fetches, when so many months of the hired have gone there."""
            return crossing(ask, lambda y: tied_at(y) + hers + his, 1e-3, 1e3)

        def door(ask, taken=0.0):
            """The wage, with nobody kept from going home and nobody tied there able to hire out."""
            def hands(x):
                hers, his = leavers(x, ask)
                return hired_at(x) + PAID * hers + his + taken
            x = crossing(hands, lambda y: hire if y >= keep else 0.0, lo, hi)
            hers, his = leavers(x, ask)
            return x, hers, his, min(home_price(x, ask, hers, his), x)

        if v.trade:
            # Weavers are a trade: their pay is what cloth leaves them, and they leave it slowly.
            weave_pay = crossing(cloth_hours, lambda x: weavers, 1e-3, 1e3)
            w, hers, his, ph = door(lambda x: wares_hours(x)[0] + cow, WEAVER * weavers)
            if weave_pay < WEAVER * w:
                weavers *= 1 - v.trade / 12
            else:                               # learnt in weeks: they come as fast as a tenth of a trade a year
                weavers *= 1 + min(0.10, weave_pay / (WEAVER * w) - 1) / 12
        elif v.rule == "wall":
            w = crossing(hired_at, lambda x: hire, lo, hi)
            hers = his = 0.0                    # today's bound: never under what the hours are paid for hire
            ph = max(crossing(making, lambda x: tied, 1e-3, 1e3), PAID * w)
        elif v.rule in ("switch", "slow"):
            for who, (pay, there) in enumerate(((PAID, women), (1.0, men))):
                gone = was_home[who]
                if v.rule == "switch":          # to where last month paid most, so many of them at once
                    gone += v.step * ((there if ph > pay * w else 0.0) - gone)
                else:                           # hired by the year: a twelfth may choose this month; tools and learning
                    gain = ph / (pay * w) - 1   # cost a month's pay, which must come back within the year
                    if gain > 1 / 12:
                        gone += (there - gone) / 12 * min(1.0, gain)
                    elif gain < 0:
                        gone -= gone / 12 * min(1.0, -4 * gain)
                was_home[who] = min(gone, 0.97 * there)
            hers, his = was_home
            w = crossing(hired_at, lambda x: hire - PAID * hers - his, lo, hi)
            ph = home_price(w, making, hers, his)
        elif v.rule == "pool":                  # supply.md, piece 4, step 1, as written: one pool, one price, and a month
            w = crossing(lambda x: hired_at(x) + making(x), lambda x: hire + PAID * tied, lo, hi)   # at home is a man's
            ph, hers, his = w, 0.0, max(making(w) - PAID * tied, 0.0)
        elif v.once == "no":                    # the door that opens one way
            w, hers, his, ph = door(making)
        elif v.once == "game":
            # As the game could play it: the making is asked once, at last month's price of a month at home. Each group
            # for hire walks home while a month there pays over its hire, the faster the more it pays; where fewer
            # months are asked than there are, those who went walk back, the best paid for hire first. The price moves
            # HOME_STEP of the way and is never under what the hours are paid for hire.
            asked = making(ph)
            spare = max(tied + sum(was_home) - asked, 0.0)
            for who, (pay, there) in ((1, (1.0, men)), (0, (PAID, women))):
                back = min(spare, was_home[who])
                spare -= back
                pull = min(1.0, max(0.0, math.log(ph / (pay * w))))
                was_home[who] += LAND_STEP * (pull * (there - was_home[who]) - back)
            hers, his = was_home[0], min(was_home[1], 0.95 * men)
            w = crossing(hired_at, lambda x: hire - PAID * hers - his, lo, hi)
            ph = max(ph * (asked / (tied + hers + his)) ** HOME_STEP, PAID * w)
        else:
            want = leavers(w, making)
            for who in (0, 1):
                was_home[who] += (1.0 if v.once == "last" else LAND_STEP) * (want[who] - was_home[who])
            hers, his = was_home[0], min(was_home[1], 0.95 * men)
            w = crossing(hired_at, lambda x: hire - PAID * hers - his, lo, hi)
            ph = home_price(w, making, hers, his)
        at_home = PAID * hers + his             # in hands, taken from the hire
        if v.trade:
            at_home += WEAVER * weavers
        idle = max(hire - hired_at(w) - at_home, 0.0) if keep and w <= keep * 1.0001 else 0.0

        gap = abs(hired_at(w) + at_home - hire) / hire
        farm, others, open_l = farm_at(w), others_at(w), open_at(w)
        # --- the month's prices ----------------------------------------------------------------------------------------
        grown = crop * harvest * farm ** FARM
        if v.land == "common" and open_l > 0:
            grown += crop * harvest * 0.12 ** (1 - FARM) * open_l ** FARM
        if v.land == "empty":
            grown += harvest * YIELD(year) ** 0.5 * OPEN_YIELD * food_scale * FARM * 0.23 ** (FARM - 1) * open_l
        floor_food = FOOD_FLOOR * n / 0.6
        pf = FOOD * spend / max(grown * 0.85 - floor_food * (1 - FOOD), 0.12 * grown)
        pf = min(pf, 4 * pf_seen)
        pf_seen += (pf - pf_seen) / 12          # a farmer goes by a year's prices
        month_home = weave_pay if v.trade else ph
        # What a load of cloth costs a buyer, over the hours a hand loom gives it
        mill_price = w * mill_cost_hours + (RATE + WEAR) * 0.6 * W0
        hand_needed = cloth_hours(ph) > 1e-9
        p_cloth = month_home if (hand_needed or v.trade) else max(min(PAID * w, CLOTH * over_floor / max(mills, 1e-9)), mill_price)
        # --- mills and saw works: built while the hand sets a price over theirs ------------------------------------------
        if year >= 1785:
            mills = max(mills, 0.0005 * n)
            mills *= 1 + (0.10 if p_cloth > mill_price * 1.02 else 0.0) / 12 - (WEAR if p_cloth <= mill_price else 0) / 12
        if v.saw_works and year >= 1800:
            saws = max(saws, 0.001 * n)
            if ph > 0.12 * w + 0.12 * W0 and wares_hours(ph)[0] > 0:   # dearer than theirs, and somebody still buys
                saws *= 1 + 0.06 / 12
            elif ph < 0.12 * w + 0.10 * W0:
                saws *= 1 - WEAR / 12
        # --- machines at the hauling (two fifths of the works' hands), when they come ---------------------------------------
        cost = MACHINE(year) * W0
        meant = 0.45 * min(1.0, max(0.0, math.log(w / (0.3 * cost)) / math.log(100 / 0.3) * 1.6))
        if v.machines and year >= 1780:
            haul += (meant - haul) / 60

        orders = wares_hours(ph)[1]
        # A basket: 1750's food floor, cloth and wares as a household of 1750 bought them; bought, and made by hand.
        q_food, q_cloth, q_wares = FOOD_FLOOR / 0.6, CLOTH * 0.45 / (PAID * W0), WARES * 0.45 / (W0 * (PAID + 0.5))
        rent = (1 - FARM) * pf_seen * grown / 1.12
        bought = q_food * pf_seen + q_cloth * p_cloth + q_wares * (ph + wood)
        # By hand: food at 1750's yield on ground that is rented as dear as it is, or on ground that is free.
        if v.land == "empty":
            food_by_hand = w / (OPEN_YIELD * food_scale * FARM * 0.23 ** (FARM - 1))
        else:
            food_by_hand = (w / FARM) ** FARM * (max(rent, 1e-9) / (1 - FARM)) ** (1 - FARM) / food_scale
        food_by_hand /= 0.85                    # carried and wasted alike, so that only the making is compared
        by_hand = q_food * food_by_hand + (q_cloth + q_wares) * w + q_wares * wood
        rows.append(dict(year=year, w=w, ph=ph, ratio=ph / w, home=(min(tied if v.rule in ("wall", "pool") else tied_at(ph), making(ph)) + hers + his) / (tied + women + men),
                         gone=at_home / hire, hers=hers / women, his=his / men, real=w / bought, own=w / by_hand, pf=pf_seen, p_cloth=p_cloth,
                         weave=(weave_pay / w if v.trade else ph / w), weavers=(weavers / n if v.trade else cloth_hours(ph) / n),
                         mills=mills / n, orders=orders / max(making(ph), 1e-9), rest=ph > 0.999 * w, half=ph > 0.999 * PAID * w, over=ph > 1.05 * w,
                         gap=gap,
                         open=open_l / hire, haul=haul, idle=idle / hire,
                         cloth_pay=(p_cloth / w), farm=farm / hire))
    return rows


# --- reading ----------------------------------------------------------------------------------------------------------
SPANS = [(1760, 1800), (1800, 1850), (1850, 1900), (1900, 1950), (1950, 2000), (2000, 2050)]


def mean(rows, key, a, b):
    xs = [r[key] for r in rows if a <= r["year"] < b]
    return sum(xs) / len(xs)


def swing(rows, key):
    """The mean month's move, in per cent, and the share of months that turn back a move of over 2% with another."""
    xs = [math.log(max(r[key], 1e-9)) for r in rows if r["year"] >= 1760]
    d = [b - a for a, b in zip(xs, xs[1:])]
    turns = sum(1 for a, b in zip(d, d[1:]) if a * b < 0 and min(abs(a), abs(b)) > 0.02)
    return 100 * sum(map(abs, d)) / len(d), 100 * turns / len(d)


def table(title, head, lines):
    print(f"\n### {title}\n\n| " + " | ".join(head) + " |\n|" + "---|" * len(head))
    for line in lines:
        print("| " + " | ".join(line) + " |")


def spans(rows, key, form="{:.2f}"):
    return [form.format(mean(rows, key, a, b)) for a, b in SPANS]


def pct(x):
    return f"{100 * x:.0f}%"


HEAD = [f"{a}-{b}" for a, b in SPANS]
TODAY = Version("the wall, orders blind, wood free (today)", rule="wall", orders="blind", wood=0.0)
WALL_READ = Version("the wall, orders read, wood paid", rule="wall")
SWITCH = Version("hard switch, all at once", rule="switch", step=1.0)
SWITCH4 = Version("hard switch, a quarter a month", rule="switch", step=0.25)
SWITCH12 = Version("hard switch, a twelfth a month", rule="switch", step=1 / 12)
SLOW = Version("hired by the year, tools and learning paid", rule="slow")
POOL = Version("one pool (supply.md as written)", rule="pool")
DOOR = Version("the door that opens one way")
BY_NAME = {"today": TODAY, "wall": WALL_READ, "switch": SWITCH, "slow": SLOW, "pool": POOL, "door": DOOR,
           "machines": replace(DOOR, name="door, machines and saw works", machines=True, saw_works=True)}


def under(v, orders):
    """The version under today's orders (blind, and wood free), or under mended ones."""
    return replace(v, orders="blind", wood=0.0) if orders == "today" else replace(v, orders="read", wood=0.5)


RULES = [replace(TODAY, name="the wall (today)"), SWITCH, SWITCH4, SWITCH12, SLOW, POOL, DOOR]
PLAYED = replace(DOOR, name="the door, as the game's month could play it", once="game")


def t_floor():
    for orders, what in (("today", "orders blind, wood free"), ("mended", "orders read their price, wood paid")):
        runs = [(v, run(under(v, orders))) for v in RULES + [PLAYED]]
        if orders == "today":
            base = mean(runs[0][1], "real", 1760, 1800)
        table(f"A month at home over a man's month for hire: {what}", ["version"] + HEAD, [[v.name] + spans(r, "ratio") for v, r in runs])
        table(f"Months at home, of all months worked or free to be: {what}", ["version"] + HEAD,
              [[v.name] + [pct(mean(r, "home", a, b)) for a, b in SPANS] for v, r in runs])
        table(f"Women for hire who have gone home; hands for hire gone home: {what}", ["version"] + HEAD,
              [[v.name] + [f"{pct(mean(r, 'hers', a, b))}; {pct(mean(r, 'gone', a, b))}" for a, b in SPANS]
               for v, r in runs if v.rule not in ("wall", "pool")])
        table(f"What a month's wage buys, 1760-1800 today = 1: {what}", ["version"] + HEAD,
              [[v.name] + [f"{mean(r, 'real', a, b) / base:.2f}" for a, b in SPANS] for v, r in runs])


def t_swing():
    for orders, what in (("today", "orders blind, wood free"), ("mended", "orders read their price, wood paid")):
        lines = []
        for v in RULES + [replace(DOOR, name="the door, played once at last month's wage", once="last"),
                          replace(DOOR, name="the door, played once, hands walking", once="walk"),
                          PLAYED,
                          replace(DOOR, name="the door, with a farm's winter", season=0.35),
                          replace(TODAY, name="the wall, with a farm's winter", season=0.35)]:
            r = run(under(v, orders))
            a, b = swing(r, "w")
            c, d = swing(r, "ph")
            lines.append([v.name, f"{a:.1f}%", f"{b:.0f}%", f"{c:.1f}%", f"{d:.0f}%", pct(mean(r, "over", 1760, END))])
        table(f"The month-to-month move, and the saw: {what}",
              ["version", "wage, mean move", "months that turn back", "month at home, mean move", "months that turn back",
               "months at home pays 5% over a man's hire"], lines)


def t_once():
    lines = []
    global WARES
    keep = WARES
    for wares in (keep, 0.40, 0.60):
        for once in ("no", "last", "walk", "game"):
            WARES = wares
            r = run(replace(DOOR, once=once))
            WARES = keep
            a, b = swing(r, "w")
            lines.append([f"{wares:g}", {"no": "found in the month", "last": "last month's wage", "walk": "last month's, walking",
                                          "game": "as the game could"}[once],
                          f"{a:.1f}%", f"{b:.0f}%", pct(mean(r, "gone", 1850, 1900)), pct(mean(r, "gone", 2000, 2050)),
                          pct(mean(r, "over", 1760, END))])
    table("The door played once a month", ["households' share for hand-made wares", "how the making is asked", "wage, mean move",
                                         "months that turn back", "hands gone home 1850-1900", "2000-2050", "months at home pays 5% over hire"], lines)


def t_land():
    lines = []
    for land, head, name in (("enclosed", 0.0, "enclosed: no ground without rent"), ("stint", 0.0, "a stint: a cow each, and no more"),
                             ("stint", 0.09, "the same, its worth (a seventh of a hand's year) letting hours be kept"),
                             ("common", 0.0, "an open common, an eighth of the ground"), ("empty", 0.0, "empty land for the asking")):
        r = run(replace(DOOR, land=land, by_head=head))
        food = [mean(r, "w", a, b) / mean(r, "pf", a, b) for a, b in SPANS[:3]]
        lines.append([name] + [f"{x:.2f}" for x in food] + [pct(mean(r, "open", a, b)) for a, b in SPANS[:3]]
                     + [f"{mean(r, 'ratio', *SPANS[0]):.2f}", f"{mean(r, 'own', *SPANS[0]) / mean(r, 'real', *SPANS[0]):.2f}"])
    base = [float(x) for x in lines[0][1:4]]
    for line in lines:
        line[1:4] = [f"{float(x) / b:.2f}" for x, b in zip(line[1:4], base)]
    table("The land behind the floor", ["land", "wage in food, over enclosed, 1760-1800", "1800-1850", "1850-1900",
                                       "hands on it 1760-1800", "1800-1850", "1850-1900", "a month at home over the wage, 1760-1800", "making it all oneself over the wage, 1760-1800"], lines)


def t_weaver():
    years = [(1770, 1790), (1790, 1805), (1805, 1820), (1820, 1835), (1835, 1850), (1850, 1870)]
    lines = []
    for name, v in [("one wage, no trade", DOOR)] + [(f"a trade that {pct(t)} leave a year", replace(DOOR, trade=t))
                                                     for t in (0.03, 0.06, 0.12, 0.30)]:
        r = run(v)
        lines.append([name + ": pay over hire"] + [f"{mean(r, 'weave', a, b):.2f}" for a, b in years])
        lines.append([name + ": weavers a hundred people"] + [f"{100 * mean(r, 'weavers', a, b):.1f}" for a, b in years])
    table("The hand-loom weaver", ["version"] + [f"{a}-{b}" for a, b in years], lines)
    r = run(DOOR)
    lines = [["what a month at the loom fetches, over the wage"] + spans(r, "cloth_pay"),
             ["the wage in 1750's baskets, 1760-1800 = 1"] + [f"{mean(r, 'real', a, b) / mean(r, 'real', 1760, 1800):.2f}" for a, b in SPANS],
             ["what a month of making it all oneself gives, same unit, ground rented"]
             + [f"{mean(r, 'own', a, b) / mean(r, 'real', 1760, 1800):.2f}" for a, b in SPANS]]
    e = run(replace(DOOR, land="empty"))
    lines.append(["the same on empty land"] + [f"{mean(e, 'own', a, b) / mean(r, 'real', 1760, 1800):.2f}" for a, b in SPANS])
    table("Two floors: in money, and in goods", ["reading"] + HEAD, lines)


def t_orders():
    lines = []
    for rule, once in (("wall", "no"), ("door", "no"), ("door", "game")):
        for orders, queue in (("blind", 1.5), ("blind", 3.0), ("read", 1.0)):
            for wood in (0.0, 0.8):
                for saw in (False, True):
                    v = Version("", rule=rule, once=once, orders=orders, wood=wood, saw_works=saw, queue=queue)
                    r = run(v)
                    lines.append(["door, as the game" if once == "game" else rule, orders if queue < 3 else "blind, a queue of 3 months", "paid" if wood else "free", "come" if saw else "none"]
                                 + spans(r, "ratio") + [pct(mean(r, "gone", 1800, 1850)), pct(mean(r, "gone", 1900, 1950)), pct(mean(r, "gone", 2000, 2050))])
    table("Orders that read their price, wood that is paid for, and works that saw: a month at home over the wage",
          ["rule", "orders", "wood", "saw works"] + HEAD + ["hands gone home 1800-1850", "1900-1950", "2000-2050"], lines)


def t_queue():
    lines = []
    for queue in (1.5, 3.0, 4.5, 6.0, 9.0):
        r = run(replace(under(PLAYED, "today"), queue=queue))
        a, b = swing(r, "w")
        lines.append([f"{queue:g}"] + [f"{mean(r, 'ratio', *x):.2f}; {pct(mean(r, 'gone', *x))}" for x in SPANS] + [f"{a:.1f}%", f"{b:.0f}%"])
    table("The door as the game could play it, orders blind and wood free: a month at home over the wage; hands for hire gone home",
          ["months of orders asked at once"] + HEAD + ["wage, mean move", "months that turn back"], lines)


def t_moves():
    lines = []
    for name, v in [("no machines", DOOR), ("machines come", replace(DOOR, machines=True)),
                    ("saw works come", replace(DOOR, saw_works=True)),
                    ("both come", replace(DOOR, machines=True, saw_works=True)),
                    ("machines come, and the wall stands", replace(WALL_READ, machines=True)),
                    ("both come, and the wall stands", replace(WALL_READ, machines=True, saw_works=True))]:
        r = run(v)
        lines.append([name] + spans(r, "w") + [pct(mean(r, "gone", a, b)) for a, b in SPANS])
    table("When machines shed hands: the wage in shillings (income is 1 a head), and hands gone home",
          ["what comes"] + HEAD + ["gone " + h for h in HEAD], lines)


def t_laws():
    town = replace(DOOR, machines=True, saw_works=True)
    base = run(town)
    lines = [["none: the wage, in shillings"] + spans(base, "w") + ["0%", "0%"]]
    for name, v in [("rent by head, a tenth of income", replace(town, by_head=0.1)),
                    ("rent by head, a fifth", replace(town, by_head=0.2)),
                    ("paid to those out of work, 0.7 of 1750's wage", replace(town, out_relief=0.7)),
                    ("the same, 0.9", replace(town, out_relief=0.9)),
                    ("the same, 1.1", replace(town, out_relief=1.1))]:
        r = run(v)
        lines.append([name] + [f"{mean(r, 'w', a, b) / mean(base, 'w', a, b):.2f}" for a, b in SPANS]
                     + [pct(mean(r, "idle", 1800, 1850)), pct(mean(r, "idle", 2000, 2050))])
    table("Laws, where machines and saw works come: the wage over the same town without them", ["law"] + HEAD + ["idle 1800-1850", "2000-2050"], lines)


def t_dials():
    global TIED, WARES
    keep = (TIED, WARES)
    lines = []
    for name, tied, wares, bend in [("as the page has it", *keep, 1.5), ("tied hours halved", keep[0] / 2, keep[1], 1.5),
                                    ("tied hours half again", keep[0] * 1.5, keep[1], 1.5), ("wares wanted halved", keep[0], keep[1] / 2, 1.5),
                                    ("wares wanted half again", keep[0], keep[1] * 1.5, 1.5), ("orders bend 0.7", *keep, 0.7),
                                    ("orders bend 3", *keep, 3.0)]:
        TIED, WARES = tied, wares
        r = run(replace(DOOR, bend=bend))
        lines.append([name] + spans(r, "ratio") + [pct(mean(r, "hers", a, b)) for a, b in SPANS])
    TIED, WARES = keep
    table("The door with its made-up numbers turned: a month at home over a man's month for hire; women for hire at home",
          ["dial"] + HEAD + ["at home " + h for h in HEAD], lines)


def t_check():
    """The door's own statements, and whether another run of luck says the same."""
    rows = run(DOOR)
    print("\n### Checks\n")
    print(f"- the door: a month at home over the wage at most {max(r['ratio'] for r in rows):.6f}; hours asked less hours there "
          f"are, at most {max(r['gap'] for r in rows):.2e} of them")
    again = run(DOOR)
    print(f"- the same run twice is the same to the bit: {rows == again}")
    seeds = [7, 11, 19, 23, 101]
    for v in (TODAY, under(SWITCH, "today"), under(DOOR, "today"), under(PLAYED, "today")):
        got = [run(replace(v, seed=s)) for s in seeds]
        print(f"- {v.name}, five runs of luck: over the wage in 1900-1950 "
              + ", ".join(f"{mean(r, 'ratio', 1900, 1950):.2f}" for r in got)
              + "; the wage's mean move " + ", ".join(f"{swing(r, 'w')[0]:.1f}%" for r in got))


TABLES = {"floor": t_floor, "swing": t_swing, "once": t_once, "land": t_land, "weaver": t_weaver, "orders": t_orders, "queue": t_queue,
          "moves": t_moves, "laws": t_laws, "dials": t_dials, "check": t_check}

if __name__ == "__main__":
    args = sys.argv[1:]
    if args and args[0] == "years":
        rows = run(BY_NAME[args[1] if len(args) > 1 else "door"])
        keys = [k for k in rows[0] if k != "year"]
        print("year  " + " ".join(f"{k:>8}" for k in keys))
        for r in rows[::120]:
            print(f"{r['year']:.0f}  " + " ".join(f"{float(r[k]):8.3f}" for k in keys))
    else:
        for name in args or TABLES:
            TABLES[name]()
