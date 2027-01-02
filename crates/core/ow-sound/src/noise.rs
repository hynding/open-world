//! What happened and was heard: said by the server, played by clients.

use crate::Recipe;
use ow_destruction::Material;
use ow_math::{DVec3, SeededRng};
use ow_wire::{ByteReader, ByteWriter, WireError};

/// What marks a message of noises.
pub const NOISES_MAGIC: [u8; 4] = *b"OWNZ";
/// The most noises one message holds: it must fit in one datagram.
pub const MOST_NOISES: usize = 32;

/// The energy at which a knock is as loud as [`Recipe::level_db`] says, in
/// joules: a full bottle that falls from a table.
const KNOCK_J: f32 = 10.0;
/// The same for what breaks a car or a wall, and for what breaks a pane or a
/// plank, in joules.
const CRASH_J: f32 = 100_000.0;
const SNAP_J: f32 = 2_000.0;
/// The same for what goes into the water, in joules, a person who jumps in, and for a bike that
/// comes down on its wheels, from about a metre.
const PLUNGE_J: f32 = 1_500.0;
const SPRINGS_J: f32 = 2_500.0;
/// The same for a part of a bridge, 250 tonnes that come down four metres, and for somebody whom a
/// diving board throws up half a metre, in joules.
const SPAN_J: f32 = 5_000_000.0;
const BOARD_J: f32 = 350.0;
/// The energy at which a building's own sound is as loud as [`Recipe::level_db`] says, in
/// joules: a house of two storeys. What breaks timber or walls with less than the second
/// number is part of a building, and more is one that comes down whole.
const FALL_J: f32 = 5.0e6;
const WHOLE_FROM_J: f32 = 3.0e5;
/// The same for a large building or a wing of one, in joules: some thousands of tonnes from
/// half of six storeys. What comes down whole with more than the second number is one.
const GREAT_FALL_J: f32 = 4.0e8;
const GREAT_FROM_J: f32 = 5.0e7;
/// The same for a foot on a ball that goes off at 15 m/s, a ball that comes down on grass from a
/// metre and a half, a bat on a ball that flies 35 m/s, and furniture of 50 kg and a metre and a
/// half that goes over, in joules.
const KICK_J: f32 = 50.0;
const BOUNCE_J: f32 = 6.0;
const BAT_J: f32 = 90.0;
const TOPPLE_J: f32 = 370.0;
/// The same for large things that go over, in joules: an empty container of two tonnes and a half,
/// a planter of stone of 250 kg that is knocked off its foot, and a metal table of 30 kg.
const BOX_J: f32 = 20_000.0;
const STONE_J: f32 = 800.0;
const FRAME_J: f32 = 150.0;
/// How high the voices of people are, of the one their sounds were made for: low ones and high
/// ones. None is lower or higher than the first and the last.
const LOW: (f64, f64) = (0.7, 0.9);
const HIGH: (f64, f64) = (1.12, 1.38);
/// Mixed into who somebody is to say what their voice is like.
const VOICE_SALT: u64 = 0x766f_6963;
/// How far from its usual loudness a noise can go, down and up, in decibels.
const SOFTER_DB: f32 = 30.0;
const LOUDER_DB: f32 = 15.0;
/// How much a sound drops in pitch for ten times the energy: what is hit
/// harder is mostly bigger.
const DEEPER: f32 = 0.93;
/// How much quieter the lesser half of a knock is, in decibels: the thing
/// that rings less.
const LESSER_DB: f32 = 5.0;
/// The bytes of one noise on the wire.
const NOISE_BYTES: usize = 1 + 1 + 1 + 4 + 3 * 4;

/// How high the voice of somebody with a number is, as a share of the one that the sounds were
/// made for: the same whenever they speak, and for everyone who hears them.
pub fn voice_of(number: u64) -> f32 {
    let mut rng = SeededRng::new(VOICE_SALT).fork(number);
    let (least, most) = if rng.next_f64() < 0.5 { LOW } else { HIGH };
    rng.range(least, most) as f32
}

/// What made a noise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NoiseKind {
    /// One thing knocked against another.
    Struck(Material, Material),
    /// Something broke.
    Broke(Material),
    /// A fist landed.
    Punch,
    /// A ball was struck.
    Ball,
    /// A referee blew a whistle.
    Whistle,
    /// Onlookers cheered.
    Cheer,
    /// A driver sounded a horn.
    Horn,
    /// A bus driver did.
    BusHorn,
    /// A bus stopped and let its brakes go.
    AirBrake,
    /// A car's door closed.
    Door,
    /// An engine was started.
    Starter,
    /// A grappling hook was fired.
    Hook,
    /// A parachute opened.
    Canopy,
    /// Someone was hurt.
    Oof,
    /// Someone was startled.
    Yelp,
    /// Something went into the water.
    Splash,
    /// Gas that had gathered went off. Its energy says how large it was.
    Blast,
    /// A metal detector found something.
    Beep,
    /// What is left of a building's walls bears more than it can for long.
    Creak,
    /// Somebody took a bolt out or put one in.
    Ratchet,
    /// Somebody said something to a player.
    Says,
    /// Somebody asked a player something.
    Asks,
    /// A garage door began to open or shut.
    GarageDoor,
    /// A hitch or a hook was made fast, or let go.
    Clank,
    /// A winch takes a line in. It is said anew each second that it does.
    Winch,
    /// Somebody rang at a front door.
    DoorBell,
    /// A phone told its owner something.
    Buzz,
    /// Somebody who cannot get away from where they are called for help.
    Help,
    /// A cat was stroked and likes it.
    Purr,
    /// An animal ate out of somebody's hand.
    Crunch,
    /// A tyre burst.
    Burst,
    /// A car jack was turned once.
    Jack,
    /// A pump at a filling station runs. Said about once a second as long as it does.
    Pump,
    /// Petrol is poured out of a can. Said like that too.
    Pours,
    /// An electric car is being charged. Said like that too.
    Charges,
    /// The driver of a train sounded its horn.
    TrainHorn,
    /// The doors of a train or a tram open, or are about to shut.
    TrainDoors,
    /// The driver of a tram rang its bell.
    TramBell,
    /// A lift runs. It is said anew each second that it does.
    LiftRuns,
    /// The doors of a lift began to open or shut.
    LiftDoors,
    /// A lift has come to a floor.
    LiftBell,
    /// Somebody in a lift that is stuck rang for help.
    LiftAlarm,
    /// A door of a house or between two rooms was opened or shut.
    RoomDoor,
    /// An officer shouted at somebody.
    Shout,
    /// People who march called out together.
    Chant,
    /// The engine of an aeroplane missed.
    Sputter,
    /// A bell was rung for a prize.
    PrizeBell,
    /// Something was touched on the screen of a game.
    GameBlip,
    /// A ball or a life was lost there.
    GameLost,
    /// A balloon burst.
    BalloonPop,
    /// A wooden ball rolls up the lane of a game.
    BallRolls,
    /// The bell of a school rings.
    SchoolBell,
    /// A crew is sent out of its fire station.
    StationTones,
    /// The door of a bay of a fire station began to open or shut.
    BayDoor,
    /// A wheel went through the water in a hole.
    Puddle,
    /// The sirens of the coast warn of the sea. Said anew as long as they do.
    CoastSiren,
    /// The alarm of a car was turned off.
    AlarmOff,
    /// A flower was cut.
    Snip,
    /// The wheels of an aeroplane met the ground.
    TyreChirp,
    /// A bike came down on its wheels. Its energy says how hard.
    SpringsLand,
    /// A tree begins to come down.
    TreeCreaks,
    /// A tree came down.
    TreeLands,
    /// Somebody saws with a chain saw. It is said anew each second that they do.
    Saws,
    /// A horn set off a race.
    AirHorn,
    /// A cat yowled at another.
    Yowl,
    /// A raccoon scolded another.
    Chitter,
    /// A coyote or a large cat growled.
    Growl,
    /// A crow cawed at something.
    Caw,
    /// A hawk shrieked at another.
    Shriek,
    /// An owl hooted at another.
    Hoot,
    /// Somebody threw angry words at another.
    Argues,
    /// Onlookers drew in their breath.
    Gasp,
    /// A box was taken off a pile.
    BoxUp,
    /// The fuse of a transformer blew.
    FuseBlows,
    /// Current jumps a gap where something that brings power is broken.
    Arcs,
    /// Water comes out of a broken main. It is said anew each second that it does.
    Leaks,
    /// A telephone found no mast to talk to.
    NoService,
    /// Somebody sowed a bed or set a young tree in the earth.
    Sows,
    /// Somebody emptied a watering can over what grows.
    Waters,
    /// Somebody picked a fruit or what grew in a bed.
    Picks,
    /// The wind tore a limb off a tree.
    LimbFalls,
    /// Whoever works a crane sounded its horn before a lift.
    CraneHorn,
    /// A balloon fills with gas.
    GasFills,
    /// Somebody who directs the traffic let others go.
    WhistlePips,
    /// A part of a bridge gives way.
    SpanCracks,
    /// A part of a bridge comes down.
    SpanFalls,
    /// Somebody gets a lump out of what blocks a sewer.
    ClogGives,
    /// A blocked sewer runs again.
    MainRuns,
    /// Somebody counts for those who exercise with them.
    Coaches,
    /// Somebody says what comes next to those who do yoga with them.
    Guides,
    /// Somebody strikes a bowl as yoga begins anew.
    SingingBowl,
    /// A diving board throws somebody up.
    BoardSprings,
    /// Somebody comes down flat on the water.
    FlatFlop,
    /// Somebody digs in sand.
    SpadeSand,
    /// Somebody digs in earth.
    SpadeEarth,
    /// Somebody digs in clay.
    SpadeClay,
    /// A spade meets rock.
    SpadeRings,
    /// The bucket of a digger takes some of the ground.
    BucketBites,
    /// The bucket of a digger meets rock.
    BucketScrapes,
    /// The bucket of a digger is tipped.
    EarthFalls,
    /// Somebody has their hair cut.
    Scissors,
    /// Somebody has their hair dried.
    HairDryer,
    /// Somebody tries something on.
    TriesOn,
    /// A car is washed, said anew as long as it is.
    Washes,
    /// Somebody played a few bars on a piano or the like.
    PianoBars,
    /// Somebody took a bottle or a glass off a shelf.
    GlassUp,
    /// Somebody took a packet off a shelf.
    PacketUp,
    /// A bottle or a glass broke on a floor.
    BottleBreaks,
    /// A pot, a plate or the like broke on a floor.
    CrockeryBreaks,
    /// Food burst on a floor.
    FoodSplats,
    /// Furniture goes over. Its energy says how hard it comes down.
    GoesOver,
    /// Somebody paid at a counter.
    TillRings,
    /// Somebody who keeps a shop shouted after another.
    HeyThere,
    /// Somebody drank from a cooler or a fountain.
    CoolerGlugs,
    /// Somebody poured coffee or tea.
    CupFills,
    /// A machine sold something.
    VendingDrops,
    /// Somebody played a few bars on an organ.
    OrganBars,
    /// Somebody drew a hand over the strings of a harp.
    HarpRuns,
    /// Somebody played a few bars on a cello.
    CelloBars,
    /// Somebody played the instruments of a one-man band.
    BandBars,
    /// Somebody rang a bell by its rope.
    RopeBell,
    /// Somebody rang a row of handbells.
    HandBells,
    /// Somebody ran on a belt.
    BeltRuns,
    /// Somebody pedalled or rowed on a machine.
    FlywheelSpins,
    /// Somebody lifted weights.
    WeightsClank,
    /// Somebody hit a punching bag.
    BagThuds,
    /// Somebody whipped heavy ropes along a floor.
    RopesSlap,
    /// Somebody trained on a bar or a mat.
    BarCreaks,
    /// Somebody jumped on a trampoline.
    Trampoline,
    /// Somebody jumped on a bouncy castle.
    SoftBounce,
    /// Somebody turned the pages of a book or a paper.
    PagesTurn,
    /// Somebody washed their hands.
    HandsWashed,
    /// Somebody took a shower.
    ShowerRuns,
    /// Somebody poured water over hot stones.
    SaunaHisses,
    /// A gas heater was lit.
    HeaterLights,
    /// Somebody warmed their hands.
    HandsRubbed,
    /// Somebody stepped onto a scale.
    ScaleSettles,
    /// Somebody used a cash machine.
    CashKeys,
    /// A copier copied a sheet.
    Photocopies,
    /// A shredder took a sheet.
    Shreds,
    /// A printer printed a sheet.
    Prints,
    /// A machine counted coins.
    CoinsCounted,
    /// A projector ran some film.
    ProjectorWhirrs,
    /// Somebody set an old computer to work.
    OldComputer,
    /// Somebody turned a wheel with their foot.
    Treadle,
    /// Ice fell into a bin.
    IceTumbles,
    /// Somebody played a record on a gramophone.
    GreatHorn,
    /// Somebody turned the wind machine of a theatre.
    StageWind,
    /// Somebody kicked a ball. Its energy says how hard.
    FootKick,
    /// A goalkeeper held a ball.
    GlovesHold,
    /// A ball went into the net of a goal.
    NetCatches,
    /// A ball came down on grass. Its energy says how hard.
    BallOnGrass,
    /// Somebody called for the ball.
    WantsBall,
    /// A bat hit a ball. Its energy says how hard.
    BatCracks,
    /// A ball was caught in a leather glove.
    MittPops,
    /// An umpire called what it was.
    UmpireCalls,
    /// Somebody calls a player's phone.
    PhoneRings,
    /// Somebody said something to a player on the phone.
    PhoneTalk,
    /// Somebody asked a player something on the phone.
    PhoneAsks,
    /// A player called somebody back.
    PhoneDials,
    /// A call came to its end.
    CallEnds,
    /// A hull fills and goes down. It is said anew each second that it does.
    HullSinks,
    /// The bell in a cockpit warns of fire. It is said anew as long as it burns.
    FireWarning,
    /// A fire engine's ladder turns. It is said anew each second that it does.
    LadderTurns,
    /// The sections of a ladder run out or in. It is said anew each second that they do.
    LadderSlides,
    /// A ladder stands where it has to, and locks.
    LadderLocks,
    /// One of a crew talks somebody down a ladder.
    EasyNow,
    /// Whoever was in danger is safe.
    Relieved,
    /// A quarterback counts, and the ball is snapped.
    SnapCount,
    /// A football or a ball for a mitt is thrown.
    PassThrown,
    /// Somebody catches a football.
    HandsCatch,
    /// Whoever runs with the ball is touched.
    TwoHandsTouch,
    /// Somebody is glad of a good catch or of how well it goes.
    NiceOne,
    /// A runner takes a cup of water off a table.
    CupTaken,
    /// A voice from the loudspeakers of a race.
    RaceVoice,
    /// A runner crosses the mat at the line of a race.
    MatBeeps,
    /// A medal is hung round a neck.
    MedalHangs,
    /// Somebody talks another down.
    CalmWords,
    /// Whoever was angry lets it be.
    Sighs,
    /// A small can sprays, or an animal that sprays like one.
    SprayCan,
    /// Somebody breathes what burns, and coughs.
    Coughs,
    /// Handcuffs are put on somebody.
    CuffsClose,
    /// Handcuffs are taken off somebody.
    CuffsOpen,
    /// An arrow leaves a bow.
    BowString,
    /// A slingshot is let go.
    BandSnaps,
    /// A marker fires a ball of paint or of pepper.
    MarkerPops,
    /// A net is thrown out by a charge.
    NetFlies,
    /// An arrow sticks in something.
    ArrowSticks,
    /// A shot goes through boards.
    ThroughBoards,
    /// A shot goes through leaves.
    ThroughLeaves,
    /// A shot goes through thin steel.
    ThroughSteel,
    /// The doors of a bus open or close.
    BusDoors,
    /// Somebody on a bus asks for the next stop.
    StopBell,
    /// Somebody who boards pays.
    FareTaken,
    /// A bus says where it stops next.
    NextStop,
    /// A large hollow thing of steel goes over.
    HollowBoom,
    /// Something of stone or concrete goes over.
    StoneFalls,
    /// A light frame of metal goes over.
    FrameFalls,
}

impl NoiseKind {
    /// Whether somebody says it, each in the voice they have. A voice on a phone is not
    /// among them: nobody stands there who has it.
    pub fn is_spoken(self) -> bool {
        matches!(
            self,
            Self::Says
                | Self::Asks
                | Self::Help
                | Self::Shout
                | Self::Argues
                | Self::Coaches
                | Self::Guides
                | Self::HeyThere
                | Self::WantsBall
                | Self::UmpireCalls
                | Self::EasyNow
                | Self::Relieved
                | Self::SnapCount
                | Self::NiceOne
                | Self::CalmWords
                | Self::Sighs
                | Self::Coughs
        )
    }

    /// The kinds that carry no material, in the order of their numbers,
    /// which begin after the two that do.
    const PLAIN: &'static [(Self, Recipe)] = &[
        (Self::Punch, Recipe::Punch),
        (Self::Ball, Recipe::Ball),
        (Self::Whistle, Recipe::Whistle),
        (Self::Cheer, Recipe::Cheer),
        (Self::Horn, Recipe::Horn),
        (Self::BusHorn, Recipe::BusHorn),
        (Self::AirBrake, Recipe::AirBrake),
        (Self::Door, Recipe::Door),
        (Self::Starter, Recipe::Starter),
        (Self::Hook, Recipe::Hook),
        (Self::Canopy, Recipe::Canopy),
        (Self::Oof, Recipe::Oof),
        (Self::Yelp, Recipe::Yelp),
        (Self::Splash, Recipe::Splash),
        (Self::Blast, Recipe::Blast),
        (Self::Beep, Recipe::Beep),
        (Self::Creak, Recipe::Creak),
        (Self::Ratchet, Recipe::Ratchet),
        (Self::Says, Recipe::Talk),
        (Self::Asks, Recipe::Ask),
        (Self::GarageDoor, Recipe::GarageMotor),
        (Self::Clank, Recipe::Clank),
        (Self::Winch, Recipe::Winch),
        (Self::DoorBell, Recipe::DoorBell),
        (Self::Buzz, Recipe::Buzz),
        (Self::Help, Recipe::Help),
        (Self::Purr, Recipe::Purr),
        (Self::Crunch, Recipe::Crunch),
        (Self::Burst, Recipe::Burst),
        (Self::Jack, Recipe::Jack),
        (Self::Pump, Recipe::FuelPump),
        (Self::Pours, Recipe::Pour),
        (Self::Charges, Recipe::Charger),
        (Self::TrainHorn, Recipe::TrainHorn),
        (Self::TrainDoors, Recipe::TrainDoors),
        (Self::TramBell, Recipe::TramBell),
        (Self::LiftRuns, Recipe::LiftMotor),
        (Self::LiftDoors, Recipe::LiftDoors),
        (Self::LiftBell, Recipe::LiftBell),
        (Self::LiftAlarm, Recipe::LiftAlarm),
        (Self::RoomDoor, Recipe::RoomDoor),
        (Self::Shout, Recipe::Shout),
        (Self::Chant, Recipe::Chant),
        (Self::Sputter, Recipe::Sputter),
        (Self::PrizeBell, Recipe::PrizeBell),
        (Self::GameBlip, Recipe::GameBlip),
        (Self::GameLost, Recipe::GameLost),
        (Self::BalloonPop, Recipe::BalloonPop),
        (Self::BallRolls, Recipe::BallRolls),
        (Self::SchoolBell, Recipe::SchoolBell),
        (Self::StationTones, Recipe::StationTones),
        (Self::BayDoor, Recipe::BayDoor),
        (Self::Puddle, Recipe::Puddle),
        (Self::CoastSiren, Recipe::CoastSiren),
        (Self::AlarmOff, Recipe::Chirp),
        (Self::Snip, Recipe::Snip),
        (Self::TyreChirp, Recipe::TyreChirp),
        (Self::SpringsLand, Recipe::SpringsLand),
        (Self::TreeCreaks, Recipe::TreeCreaks),
        (Self::TreeLands, Recipe::CrownLands),
        (Self::Saws, Recipe::ChainSaw),
        (Self::AirHorn, Recipe::AirHorn),
        (Self::Yowl, Recipe::Yowl),
        (Self::Chitter, Recipe::Chitter),
        (Self::Growl, Recipe::Growl),
        (Self::Caw, Recipe::Crow),
        (Self::Shriek, Recipe::Hawk),
        (Self::Hoot, Recipe::Hoot),
        (Self::Argues, Recipe::Argues),
        (Self::Gasp, Recipe::Gasp),
        (Self::BoxUp, Recipe::BoxUp),
        (Self::FuseBlows, Recipe::FuseBlows),
        (Self::Arcs, Recipe::Arcing),
        (Self::Leaks, Recipe::MainLeaks),
        (Self::NoService, Recipe::NoService),
        (Self::Sows, Recipe::Sows),
        (Self::Waters, Recipe::Watering),
        (Self::Picks, Recipe::Picks),
        (Self::LimbFalls, Recipe::LimbFalls),
        (Self::CraneHorn, Recipe::CraneHorn),
        (Self::GasFills, Recipe::GasFills),
        (Self::WhistlePips, Recipe::WhistlePips),
        (Self::SpanCracks, Recipe::SpanCracks),
        (Self::SpanFalls, Recipe::SpanFalls),
        (Self::ClogGives, Recipe::ClogGives),
        (Self::MainRuns, Recipe::MainRuns),
        (Self::Coaches, Recipe::Coaches),
        (Self::Guides, Recipe::Guides),
        (Self::SingingBowl, Recipe::SingingBowl),
        (Self::BoardSprings, Recipe::BoardSprings),
        (Self::FlatFlop, Recipe::FlatFlop),
        (Self::SpadeSand, Recipe::SpadeSand),
        (Self::SpadeEarth, Recipe::SpadeEarth),
        (Self::SpadeClay, Recipe::SpadeClay),
        (Self::SpadeRings, Recipe::SpadeRings),
        (Self::BucketBites, Recipe::BucketBites),
        (Self::BucketScrapes, Recipe::BucketScrapes),
        (Self::EarthFalls, Recipe::EarthFalls),
        (Self::Scissors, Recipe::Scissors),
        (Self::HairDryer, Recipe::HairDryer),
        (Self::TriesOn, Recipe::TriesOn),
        (Self::Washes, Recipe::Washes),
        (Self::PianoBars, Recipe::PianoBars),
        (Self::GlassUp, Recipe::GlassUp),
        (Self::PacketUp, Recipe::PacketUp),
        (Self::BottleBreaks, Recipe::BottleBreaks),
        (Self::CrockeryBreaks, Recipe::CrockeryBreaks),
        (Self::FoodSplats, Recipe::FoodSplats),
        (Self::GoesOver, Recipe::GoesOver),
        (Self::TillRings, Recipe::TillRings),
        (Self::HeyThere, Recipe::HeyThere),
        (Self::CoolerGlugs, Recipe::CoolerGlugs),
        (Self::CupFills, Recipe::CupFills),
        (Self::VendingDrops, Recipe::VendingDrops),
        (Self::OrganBars, Recipe::OrganBars),
        (Self::HarpRuns, Recipe::HarpRuns),
        (Self::CelloBars, Recipe::CelloBars),
        (Self::BandBars, Recipe::BandBars),
        (Self::RopeBell, Recipe::RopeBell),
        (Self::HandBells, Recipe::HandBells),
        (Self::BeltRuns, Recipe::BeltRuns),
        (Self::FlywheelSpins, Recipe::FlywheelSpins),
        (Self::WeightsClank, Recipe::WeightsClank),
        (Self::BagThuds, Recipe::BagThuds),
        (Self::RopesSlap, Recipe::RopesSlap),
        (Self::BarCreaks, Recipe::BarCreaks),
        (Self::Trampoline, Recipe::Trampoline),
        (Self::SoftBounce, Recipe::SoftBounce),
        (Self::PagesTurn, Recipe::PagesTurn),
        (Self::HandsWashed, Recipe::HandsWashed),
        (Self::ShowerRuns, Recipe::ShowerRuns),
        (Self::SaunaHisses, Recipe::SaunaHisses),
        (Self::HeaterLights, Recipe::HeaterLights),
        (Self::HandsRubbed, Recipe::HandsRubbed),
        (Self::ScaleSettles, Recipe::ScaleSettles),
        (Self::CashKeys, Recipe::CashKeys),
        (Self::Photocopies, Recipe::Photocopies),
        (Self::Shreds, Recipe::Shreds),
        (Self::Prints, Recipe::Prints),
        (Self::CoinsCounted, Recipe::CoinsCounted),
        (Self::ProjectorWhirrs, Recipe::ProjectorWhirrs),
        (Self::OldComputer, Recipe::OldComputer),
        (Self::Treadle, Recipe::Treadle),
        (Self::IceTumbles, Recipe::IceTumbles),
        (Self::GreatHorn, Recipe::GreatHorn),
        (Self::StageWind, Recipe::StageWind),
        (Self::FootKick, Recipe::FootKick),
        (Self::GlovesHold, Recipe::GlovesHold),
        (Self::NetCatches, Recipe::NetCatches),
        (Self::BallOnGrass, Recipe::BallOnGrass),
        (Self::WantsBall, Recipe::WantsBall),
        (Self::BatCracks, Recipe::BatCracks),
        (Self::MittPops, Recipe::MittPops),
        (Self::UmpireCalls, Recipe::UmpireCalls),
        (Self::PhoneRings, Recipe::PhoneRings),
        (Self::PhoneTalk, Recipe::PhoneTalk),
        (Self::PhoneAsks, Recipe::PhoneAsks),
        (Self::PhoneDials, Recipe::PhoneDials),
        (Self::CallEnds, Recipe::CallEnds),
        (Self::HullSinks, Recipe::HullSinks),
        (Self::FireWarning, Recipe::FireWarning),
        (Self::LadderTurns, Recipe::LadderTurns),
        (Self::LadderSlides, Recipe::LadderSlides),
        (Self::LadderLocks, Recipe::LadderLocks),
        (Self::EasyNow, Recipe::EasyNow),
        (Self::Relieved, Recipe::Relieved),
        (Self::SnapCount, Recipe::SnapCount),
        (Self::PassThrown, Recipe::PassThrown),
        (Self::HandsCatch, Recipe::HandsCatch),
        (Self::TwoHandsTouch, Recipe::TwoHandsTouch),
        (Self::NiceOne, Recipe::NiceOne),
        (Self::CupTaken, Recipe::CupTaken),
        (Self::RaceVoice, Recipe::RaceVoice),
        (Self::MatBeeps, Recipe::MatBeeps),
        (Self::MedalHangs, Recipe::MedalHangs),
        (Self::CalmWords, Recipe::CalmWords),
        (Self::Sighs, Recipe::Sighs),
        (Self::SprayCan, Recipe::SprayCan),
        (Self::Coughs, Recipe::Coughs),
        (Self::CuffsClose, Recipe::CuffsClose),
        (Self::CuffsOpen, Recipe::CuffsOpen),
        (Self::BowString, Recipe::BowString),
        (Self::BandSnaps, Recipe::BandSnaps),
        (Self::MarkerPops, Recipe::MarkerPops),
        (Self::NetFlies, Recipe::NetFlies),
        (Self::ArrowSticks, Recipe::ArrowSticks),
        (Self::ThroughBoards, Recipe::ThroughBoards),
        (Self::ThroughLeaves, Recipe::ThroughLeaves),
        (Self::ThroughSteel, Recipe::ThroughSteel),
        (Self::BusDoors, Recipe::BusDoors),
        (Self::StopBell, Recipe::StopBell),
        (Self::FareTaken, Recipe::FareTaken),
        (Self::NextStop, Recipe::NextStop),
        (Self::HollowBoom, Recipe::HollowBoom),
        (Self::StoneFalls, Recipe::StoneFalls),
        (Self::FrameFalls, Recipe::FrameFalls),
    ];

    /// The sound of a kind that carries no material.
    fn plain_recipe(self) -> Recipe {
        Self::PLAIN
            .iter()
            .find(|(kind, _)| *kind == self)
            .map_or(Recipe::Tick, |(_, recipe)| *recipe)
    }

    fn numbers(self) -> [u8; 3] {
        match self {
            Self::Struck(a, b) => [0, a.number(), b.number()],
            Self::Broke(material) => [1, material.number(), 0],
            plain => {
                let at = Self::PLAIN.iter().position(|(kind, _)| *kind == plain);
                [2 + at.unwrap_or(0) as u8, 0, 0]
            }
        }
    }

    fn from_numbers([kind, a, b]: [u8; 3]) -> Option<Self> {
        match kind {
            0 => Some(Self::Struck(
                Material::from_number(a)?,
                Material::from_number(b)?,
            )),
            1 => Some(Self::Broke(Material::from_number(a)?)),
            plain => Self::PLAIN
                .get(usize::from(plain) - 2)
                .map(|(kind, _)| *kind),
        }
    }
}

/// Something that happened and was heard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Noise {
    /// What it was.
    pub kind: NoiseKind,
    /// Where, in metres of the world.
    pub at: DVec3,
    /// How hard, in joules, of what knocks, what breaks, what goes off, what goes into the
    /// water, a bike that lands, a part of a bridge that comes down and whoever a diving board
    /// throws up, a foot or a bat on a ball, a ball that bounces and whatever goes over. Of a
    /// voice on a phone, how high it is, as a share of the middle one. Of a building that creaks, with how much it would come down.
    /// Of anything else it says nothing.
    pub energy_j: f32,
}

/// One sound to play for a noise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Voicing {
    /// The sound.
    pub recipe: Recipe,
    /// How loud it is a metre away, in decibels.
    pub level_db: f32,
    /// How fast to play it: 1 as it was made.
    pub pitch: f32,
}

impl Voicing {
    /// A sound as it was made.
    pub fn plain(recipe: Recipe) -> Self {
        Self {
            recipe,
            level_db: recipe.level_db(),
            pitch: 1.0,
        }
    }

    /// A sound of something done with some energy, where the sound was made
    /// for `usual_j`, both in joules.
    fn with_energy(recipe: Recipe, energy_j: f32, usual_j: f32) -> Self {
        let tenfold = (energy_j.max(1e-3) / usual_j).log10();
        let tenfold = tenfold.clamp(-SOFTER_DB / 10.0, LOUDER_DB / 10.0);
        Self {
            recipe,
            level_db: recipe.level_db() + 10.0 * tenfold,
            pitch: DEEPER.powf(tenfold),
        }
    }
}

/// How well a thing rings when it is knocked: the better, the more of the
/// sound is its own.
fn rings(material: Material) -> u8 {
    match material {
        Material::Glass => 6,
        Material::Steel | Material::Aluminium => 5,
        Material::Wood => 4,
        Material::Plastic => 3,
        Material::Concrete | Material::Masonry => 2,
        Material::Plant | Material::Rope => 1,
        Material::Fabric | Material::Soil => 0,
    }
}

impl Noise {
    /// The sounds it makes: one, or two when two different things met.
    pub fn voicings(&self) -> impl Iterator<Item = Voicing> + use<> {
        let energy_j = self.energy_j;
        let (first, second) = match self.kind {
            NoiseKind::Struck(a, b) => {
                let (more, less) = if rings(a) >= rings(b) { (a, b) } else { (b, a) };
                let knock =
                    |of: Material| Voicing::with_energy(Recipe::Struck(of), energy_j, KNOCK_J);
                let lesser = (more != less).then(|| {
                    let knock = knock(less);
                    Voicing {
                        level_db: knock.level_db - LESSER_DB,
                        ..knock
                    }
                });
                (knock(more), lesser)
            }
            NoiseKind::Broke(Material::Wood | Material::Concrete | Material::Masonry)
                if energy_j >= WHOLE_FROM_J =>
            {
                let falls = if energy_j >= GREAT_FROM_J {
                    Voicing::with_energy(Recipe::GreatFall, energy_j, GREAT_FALL_J)
                } else {
                    Voicing::with_energy(Recipe::Collapse, energy_j, FALL_J)
                };
                (falls, None)
            }
            NoiseKind::Creak if energy_j >= GREAT_FROM_J => (Voicing::plain(Recipe::Groan), None),
            NoiseKind::Broke(material) => {
                let usual_j = match material {
                    Material::Steel | Material::Concrete | Material::Masonry => CRASH_J,
                    _ => SNAP_J,
                };
                let broken = Voicing::with_energy(Recipe::Broken(material), energy_j, usual_j);
                (broken, None)
            }
            // Of a splash that says nothing of it, nothing is known but that there was one.
            NoiseKind::Splash if energy_j > 0.0 => {
                let plunge = Voicing::with_energy(Recipe::Splash, energy_j, PLUNGE_J);
                (plunge, None)
            }
            NoiseKind::SpringsLand => {
                let lands = Voicing::with_energy(Recipe::SpringsLand, energy_j, SPRINGS_J);
                (lands, None)
            }
            NoiseKind::SpanFalls if energy_j > 0.0 => {
                let falls = Voicing::with_energy(Recipe::SpanFalls, energy_j, SPAN_J);
                (falls, None)
            }
            NoiseKind::BoardSprings if energy_j > 0.0 => {
                let springs = Voicing::with_energy(Recipe::BoardSprings, energy_j, BOARD_J);
                (springs, None)
            }
            kind @ (NoiseKind::FootKick | NoiseKind::BallOnGrass | NoiseKind::BatCracks)
                if energy_j > 0.0 =>
            {
                let usual_j = match kind {
                    NoiseKind::FootKick => KICK_J,
                    NoiseKind::BallOnGrass => BOUNCE_J,
                    _ => BAT_J,
                };
                let hit = Voicing::with_energy(kind.plain_recipe(), energy_j, usual_j);
                (hit, None)
            }
            NoiseKind::GoesOver if energy_j > 0.0 => {
                let goes = Voicing::with_energy(Recipe::GoesOver, energy_j, TOPPLE_J);
                (goes, None)
            }
            kind @ (NoiseKind::HollowBoom | NoiseKind::StoneFalls | NoiseKind::FrameFalls)
                if energy_j > 0.0 =>
            {
                let usual_j = match kind {
                    NoiseKind::HollowBoom => BOX_J,
                    NoiseKind::StoneFalls => STONE_J,
                    _ => FRAME_J,
                };
                let goes = Voicing::with_energy(kind.plain_recipe(), energy_j, usual_j);
                (goes, None)
            }
            // A caller's voice comes as high as the caller's own.
            kind @ (NoiseKind::PhoneTalk | NoiseKind::PhoneAsks) if energy_j > 0.0 => {
                let voice = Voicing {
                    pitch: energy_j.clamp(LOW.0 as f32, HIGH.1 as f32),
                    ..Voicing::plain(kind.plain_recipe())
                };
                (voice, None)
            }
            plain => {
                let recipe = plain.plain_recipe();
                (Voicing::plain(recipe), None)
            }
        };
        [Some(first), second].into_iter().flatten()
    }

    /// How loud it is a metre away, in decibels.
    pub fn level_db(&self) -> f32 {
        self.voicings()
            .map(|voicing| voicing.level_db)
            .fold(f32::NEG_INFINITY, crate::louder_together_db)
    }
}

/// The noises of one tick, as they are sent.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Noises {
    /// They, no more than [`MOST_NOISES`].
    pub noises: Vec<Noise>,
}

impl Noises {
    /// The bytes of a message. What is past [`MOST_NOISES`] is left out.
    pub fn encode(&self) -> Vec<u8> {
        let mut writer = ByteWriter::new();
        for byte in NOISES_MAGIC {
            writer.u8(byte);
        }
        let noises = &self.noises[..self.noises.len().min(MOST_NOISES)];
        // Places are said from the first of them, so that they are short.
        let origin = noises.first().map_or(DVec3::ZERO, |noise| noise.at);
        for metres in [origin.x, origin.y, origin.z] {
            writer.f64(metres);
        }
        writer.varint(noises.len() as u64);
        for noise in noises {
            for number in noise.kind.numbers() {
                writer.u8(number);
            }
            writer.f32(noise.energy_j);
            let from = noise.at - origin;
            for metres in [from.x, from.y, from.z] {
                writer.f32(metres as f32);
            }
        }
        writer.into_bytes()
    }

    /// Reads a message back.
    ///
    /// # Errors
    ///
    /// When it is not such a message, is cut short, or says something that
    /// cannot be.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut reader = ByteReader::new(bytes);
        for expected in NOISES_MAGIC {
            if reader.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let origin = DVec3::new(reader.f64()?, reader.f64()?, reader.f64()?);
        let count = reader.count(NOISE_BYTES)?;
        if count > MOST_NOISES {
            return Err(WireError::BlockTooLarge(count as u64));
        }
        let mut noises = Vec::with_capacity(count);
        for _ in 0..count {
            let numbers = [reader.u8()?, reader.u8()?, reader.u8()?];
            let kind = NoiseKind::from_numbers(numbers).ok_or(WireError::UnknownTag(numbers[0]))?;
            let energy_j = reader.f32()?;
            let from = DVec3::new(
                f64::from(reader.f32()?),
                f64::from(reader.f32()?),
                f64::from(reader.f32()?),
            );
            let at = origin + from;
            // A noise that is nowhere is not heard, and the rest are.
            if at.is_finite() && energy_j.is_finite() {
                noises.push(Noise { kind, at, energy_j });
            }
        }
        if !reader.is_finished() {
            return Err(WireError::BlockTooLarge(reader.remaining() as u64));
        }
        Ok(Self { noises })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn struck(a: Material, b: Material, energy_j: f32) -> Noise {
        Noise {
            kind: NoiseKind::Struck(a, b),
            at: DVec3::new(-2_500_000.0, 1.5, 4_600_000.0),
            energy_j,
        }
    }

    #[test]
    fn noises_read_back_and_nonsense_does_not() {
        let mut noises = vec![
            struck(Material::Steel, Material::Concrete, 900.0),
            Noise {
                kind: NoiseKind::Broke(Material::Glass),
                at: DVec3::new(-2_499_980.25, 3.0, 4_600_010.5),
                energy_j: 40.0,
            },
        ];
        let plain = NoiseKind::PLAIN.iter().map(|(kind, _)| Noise {
            kind: *kind,
            ..noises[0]
        });
        let plain: Vec<Noise> = plain.collect();
        // More kinds than one message holds.
        for noises in plain.chunks(MOST_NOISES).map(<[Noise]>::to_vec) {
            let message = Noises { noises };
            assert_eq!(Noises::decode(&message.encode()).unwrap(), message);
        }
        noises.extend(plain.into_iter().take(MOST_NOISES - 2));
        let message = Noises { noises };
        let bytes = message.encode();
        assert_eq!(Noises::decode(&bytes).unwrap(), message);
        for end in 0..bytes.len() {
            assert!(Noises::decode(&bytes[..end]).is_err());
        }
        let mut odd = bytes.clone();
        odd[29] = 250;
        assert!(Noises::decode(&odd).is_err());
        let full = Noises {
            noises: vec![message.noises[0]; MOST_NOISES + 9],
        };
        assert!(full.encode().len() < 1_000);
        assert_eq!(
            Noises::decode(&full.encode()).unwrap().noises.len(),
            MOST_NOISES
        );
    }

    #[test]
    fn a_harder_knock_is_louder_and_deeper() {
        let first = |noise: Noise| noise.voicings().next().unwrap();
        let soft = first(struck(Material::Steel, Material::Concrete, 5.0));
        let hard = first(struck(Material::Steel, Material::Concrete, 500.0));
        assert!((hard.level_db - soft.level_db - 18.0).abs() < 3.1);
        assert!(hard.pitch < soft.pitch);
        // However hard, it stays a sound that can be.
        let wild = struck(Material::Steel, Material::Soil, f32::MAX);
        assert!(wild.level_db() < 130.0);
    }

    #[test]
    fn a_house_that_falls_sounds_like_one_and_a_wall_like_a_wall() {
        let first = |material: Material, energy_j: f32| {
            let kind = NoiseKind::Broke(material);
            let noise = Noise {
                kind,
                ..struck(material, material, energy_j)
            };
            noise.voicings().next().unwrap()
        };
        // One section of its wall falls out.
        let wall = first(Material::Masonry, 75_000.0);
        assert_eq!(wall.recipe, Recipe::Broken(Material::Masonry));
        let house = first(Material::Wood, 3.0e6);
        assert_eq!(house.recipe, Recipe::Collapse);
        let hall = first(Material::Concrete, 3.0e7);
        assert_eq!(hall.recipe, Recipe::Collapse);
        assert!(hall.level_db > house.level_db && hall.pitch < house.pitch);
        assert!(house.level_db > wall.level_db);
        // A tower is not a loud house: it has a sound of its own, before and as it falls.
        let tower = first(Material::Concrete, 1.0e9);
        assert_eq!(tower.recipe, Recipe::GreatFall);
        assert!(tower.level_db > hall.level_db);
        let creaks = |energy_j: f32| {
            let creak = Noise {
                kind: NoiseKind::Creak,
                ..struck(Material::Wood, Material::Wood, energy_j)
            };
            creak.voicings().next().unwrap().recipe
        };
        assert_eq!(creaks(0.0), Recipe::Creak);
        assert_eq!(creaks(1.0e9), Recipe::Groan);
    }

    #[test]
    fn a_coin_in_a_fountain_is_not_a_person_who_jumps_in() {
        let first = |kind: NoiseKind, energy_j: f32| {
            let noise = Noise {
                kind,
                ..struck(Material::Wood, Material::Wood, energy_j)
            };
            noise.voicings().next().unwrap()
        };
        let usual = Voicing::plain(Recipe::Splash);
        assert_eq!(first(NoiseKind::Splash, 0.0), usual);
        let coin = first(NoiseKind::Splash, 0.4);
        assert!(coin.level_db < usual.level_db - 25.0 && coin.pitch > usual.pitch);
        let chest = first(NoiseKind::Splash, 9_000.0);
        assert!(chest.level_db > usual.level_db + 5.0);
        // A wheel that is let down is not a leap off a hump.
        let wheel = first(NoiseKind::SpringsLand, 300.0);
        let leap = first(NoiseKind::SpringsLand, 4_000.0);
        assert!(leap.level_db > wheel.level_db + 8.0);
    }

    #[test]
    fn a_shot_is_no_tap_and_every_caller_has_a_voice() {
        let first = |kind: NoiseKind, energy_j: f32| {
            let noise = Noise {
                kind,
                ..struck(Material::Wood, Material::Wood, energy_j)
            };
            noise.voicings().next().unwrap()
        };
        for kind in [
            NoiseKind::FootKick,
            NoiseKind::BallOnGrass,
            NoiseKind::BatCracks,
            NoiseKind::GoesOver,
            NoiseKind::FrameFalls,
        ] {
            let (soft, hard) = (first(kind, 2.0), first(kind, 100.0));
            assert!(hard.level_db > soft.level_db + 8.0, "{kind:?}");
            assert_eq!(first(kind, 0.0), Voicing::plain(hard.recipe));
        }
        let callers: Vec<f32> = (0..40).map(voice_of).collect();
        assert!(callers.iter().any(|it| *it < 0.9) && callers.iter().any(|it| *it > 1.1));
        for voice in callers {
            let heard = first(NoiseKind::PhoneTalk, voice);
            assert_eq!((heard.recipe, heard.pitch), (Recipe::PhoneTalk, voice));
            assert!((heard.level_db - Recipe::PhoneTalk.level_db()).abs() < 1e-3);
        }
        assert_eq!(first(NoiseKind::PhoneAsks, 900.0).pitch, HIGH.1 as f32);
    }

    #[test]
    fn what_rings_most_is_heard_most() {
        let noise = struck(Material::Soil, Material::Glass, 10.0);
        let heard: Vec<Voicing> = noise.voicings().collect();
        assert_eq!(heard.len(), 2);
        assert_eq!(heard[0].recipe, Recipe::Struck(Material::Glass));
        assert!(heard[0].level_db > heard[1].level_db);
        let same = struck(Material::Wood, Material::Wood, 10.0);
        assert_eq!(same.voicings().count(), 1);
    }
}
