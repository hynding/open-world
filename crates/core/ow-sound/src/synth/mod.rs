//! How each sound is made.

mod blows;
mod fair;
mod life;
mod machines;
mod moves;
mod ruin;
mod steps;
mod weather;

use crate::Recipe;
use crate::tape::Tape;

/// Makes a sound, before it is brought to the level it is kept at.
pub(crate) fn make(recipe: Recipe) -> Tape {
    use Recipe::*;
    match recipe {
        StepPaving => steps::paving(),
        StepSand => steps::sand(),
        StepGrass => steps::grass(),
        StepBoards => steps::boards(),
        StepWet => steps::wet(),
        Land => steps::land(),
        Splash => steps::splash(),
        Stroke => steps::stroke(),

        EngineLow | EngineHigh => machines::car(recipe.made_at()),
        Diesel => machines::diesel(recipe.made_at()),
        Motorcycle => machines::motorcycle(recipe.made_at()),
        Outboard => machines::outboard(recipe.made_at()),
        Propeller => machines::propeller(recipe.made_at()),
        Rotor => machines::rotor(recipe.made_at()),
        Jet => machines::jet(),
        Airliner => machines::airliner(),
        ElectricMotor => machines::electric_motor(),
        Thrusters => machines::thrusters(),
        Freewheel => machines::freewheel(),
        Tyres => machines::tyres(),
        TyresWet => machines::tyres_wet(),
        TyresLoose => machines::tyres_loose(),
        Skid => machines::skid(),
        HullWash => machines::hull_wash(),
        AirRush => machines::air_rush(),
        Flutter => machines::flutter(),
        Horn => machines::horn(0.55, [415.0, 520.0]),
        BusHorn => machines::horn(0.8, [277.0, 349.0]),
        Siren => machines::siren(),
        AirBrake => machines::air_brake(),
        Door => machines::door(),
        Starter => machines::starter(),

        Rain => weather::rain(),
        RainOnRoof => weather::rain_on_roof(),
        Wind => weather::wind(),
        Leaves => weather::leaves(),
        ThunderNear => weather::thunder(true),
        ThunderFar => weather::thunder(false),
        Blast => blows::blast(),
        Firework => blows::firework(),
        Breaker => weather::breaker(),
        Surf => weather::surf(),
        Brook => weather::brook(),
        Underwater => weather::underwater(),
        Bell => fair::bell(),
        City => weather::city(),
        Fire => weather::fire(),
        Quake => weather::quake(),
        Hum => machines::hum(),

        Crickets => life::crickets(),
        Frogs => life::frogs(),
        Rattle => life::rattle(),
        Gull => life::gull(),
        Crow => life::crow(),
        Hawk => life::hawk(),
        Songbird => life::songbird(),
        Bark => life::bark(),
        Howl => life::howl(),
        Hoot => life::hoot(),
        Parakeets => life::parakeets(),
        Quail => life::quail(),
        Mew => life::mew(),
        Snort => life::snort(),
        DolphinWhistle => life::dolphin_whistle(),
        DolphinBlow => life::dolphin_blow(),
        SeaLionBark => life::sea_lion_bark(),
        WhaleBlow => life::whale_blow(),
        Murmur => life::murmur(),
        Oof => life::oof(),
        Yelp => life::yelp(),
        Screams => life::screams(),
        Cheer => life::cheer(),

        Struck(material) => blows::struck(material),
        Broken(material) => blows::broken(material),
        Punch => blows::punch(),
        Ball => blows::ball(),
        Whistle => fair::whistle(),
        Beep => fair::beep(),
        Hook => blows::hook(),
        Canopy => blows::canopy(),

        Lift => fair::lift(),
        Coaster => fair::coaster(),
        BigWheel => fair::big_wheel(),
        Organ => fair::organ(),
        Chimes => fair::chimes(),
        Hydraulics => machines::hydraulics(),
        Sweeping => machines::sweeping(),
        WingClaps => life::wing_claps(),

        Collapse => ruin::collapse(),
        Creak => ruin::creak(),
        Ratchet => ruin::ratchet(),
        Scrape => ruin::scrape(),
        Clatter => ruin::clatter(),
        Scuff => moves::scuff(),
        Rustle => moves::rustle(),
        Whoosh => moves::whoosh(),
        Rolling => moves::rolling(),
        Swash => weather::swash(),
        Gale => weather::gale(),
        Bubbles => weather::bubbles(),
        Talk => life::talk(),
        Ask => life::ask(),
        Sporty => machines::sporty(recipe.made_at()),
        Backing => machines::backing(),
        RunningTap => weather::running_tap(),
        GarageMotor => machines::garage_motor(),
        AlarmBell => machines::alarm_bell(),
        FireHorn => machines::fire_horn(),

        Tick => fair::tick(),
        Open => fair::open(),
        Coins => fair::coins(),
        Notice => fair::notice(),
    }
}
