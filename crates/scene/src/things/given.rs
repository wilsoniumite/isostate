//! By how much the picture exaggerates what people have built, and how many real things one
//! drawn thing stands for. The economy reads none of these.
//!
//! [`crate::LARGER`] and [`crate::WIDER`] stand in the door of this crate, because trees and
//! rivers go by them too, and are only listed here. What follows from them:
//!
//! * **Fewer and larger.** A house drawn two and a half times as large as life takes two and a
//!   half times the frontage, so one drawn house stands for that many real ones. A street
//!   keeps its true length, and a town its true size.
//! * **A works keeps its true outline.** Its sheds are drawn larger and so they have fewer
//!   bays, but twice the plant still has twice as many of them.
//!
//! They are listed on the page of rules with everything else that is given. A sight carries no
//! changed givens, so what is drawn goes by the values here.

base::givens! { pub GIVENS:
    /// How many times as large as life houses, trees, animals, people and vehicles are drawn.
    LARGER_THAN_LIFE = crate::LARGER as f64, "times", Chosen, "design page 16: a town must be readable from above. One amount for all of them, so that among themselves they are true";
    /// How many times as wide as life roads, rails and rivers are drawn.
    WIDER_THAN_LIFE = crate::WIDER as f64, "times", Chosen, "design page 16: a road has to be seen from where one sees a town";

    // Traffic: on a kilometre of way one vehicle is drawn for so many that pass in a day.
    /// Carts, wagons and coaches.
    CARTS = 60.0, "a day", Chosen, "a road of 200 carts a day then has one every 300 m, which reads as busy and not as a queue";
    /// Lorries and buses.
    LORRIES = 120.0, "a day", Chosen, "they go ten times as fast as a cart, so fewer are met on a kilometre";
    /// Cars.
    CARS = 500.0, "a day", Chosen, "a main road of 10,000 a day has one every 50 m";
    /// Trains and trams. More are drawn than one would meet, or a line of ten trains a day would seem closed.
    TRAINS = 60.0, "a day", Chosen, "ten trains a day on 25 km give four";
    /// Barges and river boats.
    BARGES = 25.0, "a day", Chosen, "by eye";
    /// Ships on a lane of the sea.
    SHIPS = 60.0, "a day", Chosen, "one or two on a lane of a hundred kilometres with one a day";
    /// People on foot between places.
    WALKERS = 300.0, "a day", Chosen, "seen only from close by";
    /// Of those who travel by road on foot, how far most of them go.
    WALKS_KM = 12.0, "km", Chosen, "beyond that one takes the coach";
    /// Drawn houses to one person in the street.
    HOUSES_A_WALKER = 6.0, "houses", Chosen, "by eye";
    /// Wagons drawn behind an engine.
    WAGONS = 6.0, "wagons", Chosen, "design page 16: trains are shorter than life";
    /// Metres from one mast of an electric line to the next, in life.
    MASTS_M = 50.0, "m", Unchecked, "from memory: 50 to 65 m on straight line, less in a bend";
    /// Tonnes of coal a day that one bay of coal drops takes in.
    DROPS_T = 8.0, "t a day", Unchecked, "from memory: a bay holds some fifty tonnes, a merchant's stock for a week";
    /// The largest number of locks drawn on one slope of a canal.
    LOCKS = 3.0, "locks", Chosen, "design page 16: about three large locks, which stand for many";
    /// The most that one of them lifts a boat as it is drawn. A long flight has more than three, and is no tower.
    LOCK_LIFTS_M = 7.0, "m", Chosen, "by eye: four times as high as a boat with its mast down";

    // Works
    /// Share of a yard that buildings may cover as drawn.
    COVERED = 0.42, "share", Chosen, "carts have to turn between them";
    /// How much more ground a building covers as drawn than in life.
    SPREADS = 2.0, "times", Chosen, "less than the square of how much larger it is drawn: the rest is taken out of its bays";
    /// Years a derelict works keeps its roof.
    ROOF_YEARS = 12.0, "years", Chosen, "design page 16: first the windows, then the roof";
    /// Years for which the place of a works, a pit or a mine that was given up can still be seen.
    SCAR_YEARS = 60.0, "years", Chosen, "a pit is flooded and a tip is green, and later nobody knows";

    // Pits and tips
    /// Metres from one step of a pit to the next, as drawn.
    STEP_M = 9.0, "m", Unchecked, "benches of open pits are 10 to 15 m high, those of a quarry less";
    /// Height of a tip beside its width.
    TIP_STEEP = 0.3, "ratio", Unchecked, "loose rock lies at about 35 degrees, and a tip is flat on top";
    /// Years until a tip that nobody adds to is green.
    TIP_GREEN = 25.0, "years", Unchecked, "birch and grass on colliery spoil";

    // Farms
    /// Hectares of worked land to one farmstead: so many fields of the size they have there.
    FIELDS_A_FARM = 14.0, "fields", Chosen, "a farm of 1750 with 35 ha in fields of two and a half; one of 2000 with 400 ha in fields of thirty";
    /// Hands on a farm without which nobody lives there.
    HANDS_A_FARM = 1.5, "hands", Chosen, "a farmer and a boy";

    // Banks and cuttings
    /// Metres a drawn bank goes sideways for each metre up.
    LEANS = 1.5, "ratio", Unchecked, "the same as the land's own number for earth";
    /// A way that lies this near to the ground is said to lie on it.
    LIES_M = 0.8, "m", Chosen, "less than a step, and hidden by grass";
}
