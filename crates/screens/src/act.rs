//! Everything a click or a key can do, in one list.

use crate::Page;
use base::*;
use board::{EditWhat, Thing};
use game::Order;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Act {
    // Getting about
    ToStart, ToPlanets, ToBeginning, ToGame, ToSettings, ToCredits, ToWhatsNew, Quit,
    Open(Page), Close, Back,
    Choose(Thing), GoTo(Thing), GoToSpot(Spot), Follow(Thing),
    ChooseGood(GoodId), ChooseIdea(IdeaId), ChooseDay(Option<Day>),
    Find(String), Web(String),
    // The planet page
    NewPlanet, MakePlanet, StopMaking, KeepPlanet(String), OpenPlanet(PathBuf), DeletePlanet(PathBuf), PlanetSetting { knob: usize, to: f64 }, PlanetAge(Option<usize>), PlanetLayer(usize), PlanetFlat(bool), Heights(f32), RemakeFrom(usize),
    PickRegion(planet::LatLon), StretchRegion([f64; 4]), SizeRegion(planet::Size), OfferRegion, Start,
    BeginSetting(String, f64), Name(String),
    Surprise, SurpriseNumber(String), LoadGame(PathBuf), CopyGame(PathBuf), LiveAgain(PathBuf), RenameGame(PathBuf, String), DeleteGame(PathBuf),
    // Time
    Order(Order), Season(Option<f32>),
    /// The light of an hour of the day; None is that of an afternoon, whatever the clock says.
    Hour(Option<f32>),
    // Maps
    View(views::Chosen), Unview(usize), ViewSet(usize), KeepSet(String), Compare2(Option<Day>), Slice(bool), HideAll(bool), Loop(Option<(Day, Day)>), PictureSheet,
    // Changing
    Edit(EditWhat), EditWith(Thing, String),
    /// The form of an edit beside the pointer, with what has been picked for it already. Without a name all that can be changed
    /// about the thing.
    ChangeHere(Thing, &'static str, Option<Pick>), Amount(String), Brush(Option<String>),
    // Tables and graphs
    Sort(ElKey, usize), Star(GoodId), Span(Option<i32>), ByRatio(bool), Pin(Thing),
    Setting(String, String), Typed(String, String), Nothing,

    // What the pages asked for beside these
    /// The last game, or the one behind the start page.
    Continue,
    ToKeptGames,
    /// Something in the panel that is no page of the rail.
    Show(Side),
    /// The planet's own number, typed.
    PlanetNumber(String),
    /// One of the settings that come with the game: lakes, mountains.
    Preset(usize),
    /// One of the planets that come with the game.
    Ready(usize),
    /// The same settings on a coarse net, made in seconds, to see what they do.
    TryPlanet,
    /// The past of the planet goes by as a film, or stops.
    PlayAges,
    ClearRegion,
    /// Asks first; the word is the question.
    Sure(Box<Act>, Said),
    Yes,
    No,
    /// The timeline is pulled to a year, with its fraction.
    Pull(f64),
    PlayPause, Faster, Slower,
    /// So many months on or back.
    Step(i32),
    /// When the next edit takes effect. None is now.
    EditDay(Option<Day>),
    Tool(Pick),
    /// Carries out the tool that is open.
    DoTool,
    CloseTool,
    /// The next line drawn on the map with the button held shuts in an area.
    DrawArea,
    /// The same walk round a town through all its years, a picture for each; and enough of it.
    Film,
    StopFilm,
    LetGoOfArea,
    /// A small choice a page keeps for itself: which tab, which column.
    Put(String, String),
    /// Opens the country in figures at a line, by the name it has there ([`views::figures::Series`]), with `@` and its number for a town.
    LookUp(String),
    /// Writes the lines that are looked at there into a sheet.
    WriteFigures,
    /// Every phrase of the game goes into a file, to be put into another language.
    WriteWords,
    /// The next key pressed will do this.
    KeyFor(String),
    WriteNote, KeepNote, GoToNote(usize),
    /// Lets a slid-in item go.
    Unslide(usize),
    Compare(Day),
    LiveOn,
    /// How the comparison across the map is parted.
    BesideGood(GoodId),
    BesideHistory,
    /// Keeps what is in view as a picture; the second with the pages over it.
    Picture,
    PicturePage,
    DeleteSet(usize),
    /// A view that is on, with something about it changed.
    Swap(Box<views::Chosen>, Box<views::Chosen>),
}

/// What the panel can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Page(Page),
    Thing(Thing),
    /// The past of one town, works or good on one page.
    Story(Thing),
    /// The region's own story.
    Chronicle,
    /// What goes in, what is made of it, and where it goes.
    Making(Option<TownId>),
    /// Where the country's matter is, and one element of it by itself.
    Matter(Option<u8>),
    /// Every graph there is.
    Graphs,
    /// The country in figures: any line looked up, turned and laid beside others.
    Figures,
    Compare,
    Notes,
    Find,
    Surprise,
    /// The area that was drawn on the map.
    Area,
}

/// Something picked for the tool that is open on a card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pick {
    Good(GoodId), Idea(IdeaId), Recipe(RecipeId), Build(BuildId), Kind(WayKindId), Ore(OreId), Use(land::Use),
    /// Who gets the coin: 0 the council, 1 the farms, 2 everybody.
    Whom(u8),
    Size(f32),
    /// The other town of a way.
    Town(TownId),
}

/// Which table.
pub type ElKey = u64;
