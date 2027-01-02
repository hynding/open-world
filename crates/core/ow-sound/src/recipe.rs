//! The sounds there are, how loud each is, and what each should be like.

use crate::synth;
use ow_destruction::Material;

/// A sound of the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Recipe {
    /// A shoe on paving.
    StepPaving,
    /// A foot in dry sand.
    StepSand,
    /// A foot in grass.
    StepGrass,
    /// A shoe on the boards of a pier.
    StepBoards,
    /// A shoe in a puddle.
    StepWet,
    /// Both feet coming down from a jump.
    Land,
    /// Someone going into the water.
    Splash,
    /// One stroke of a swimmer.
    Stroke,

    /// A car's engine, turning slowly: at [`Recipe::made_at`] turns a minute.
    EngineLow,
    /// The same engine turning fast.
    EngineHigh,
    /// The motor of an electric car, with the hum it has to make when slow,
    /// at [`Recipe::made_at`] metres a second.
    ElectricMotor,
    /// A bus's diesel engine.
    Diesel,
    /// A motorcycle's engine.
    Motorcycle,
    /// A boat's outboard motor.
    Outboard,
    /// A light aeroplane's engine and propeller.
    Propeller,
    /// A helicopter's engine and rotor.
    Rotor,
    /// A heavy helicopter's two engines and its rotor of four blades.
    HeavyRotor,
    /// The engines of a small jet, heard from near by.
    Turbofan,
    /// A jetpack.
    Jet,
    /// The engines of an airliner that passes high over.
    Airliner,
    /// A submersible's electric motor, heard from inside.
    Thrusters,
    /// The freewheel of a bicycle and its chain.
    Freewheel,
    /// Tyres on dry road, at [`Recipe::made_at`] metres a second.
    Tyres,
    /// Tyres on wet road.
    TyresWet,
    /// Tyres on earth, sand and small stones.
    TyresLoose,
    /// Tyres sliding.
    Skid,
    /// Water along a hull or a board.
    HullWash,
    /// Air going past the ears, at [`Recipe::made_at`] metres a second.
    AirRush,
    /// Cloth of a parachute or a wingsuit in the wind.
    Flutter,
    /// A car's horn.
    Horn,
    /// A bus's horn.
    BusHorn,
    /// The siren of an ambulance, rising and falling.
    Siren,
    /// A bus letting the air out of its brakes.
    AirBrake,
    /// A car door closing.
    Door,
    /// A starter motor and the engine catching.
    Starter,

    /// Rain on the ground.
    Rain,
    /// Rain on a car's roof.
    RainOnRoof,
    /// Wind in the open.
    Wind,
    /// Wind in leaves.
    Leaves,
    /// Lightning that struck near by.
    ThunderNear,
    /// Lightning that struck far off.
    ThunderFar,
    /// Gas that went off all at once.
    Blast,
    /// A firework that bursts high up, and its sparks crackling.
    Firework,

    /// One wave breaking on a beach and drawing back.
    Breaker,
    /// The sea from some way off: many waves at once.
    Surf,
    /// The water of a small creek running over stones.
    Brook,
    /// Being under water.
    Underwater,

    /// One stroke of a church's bell.
    Bell,
    /// A town from some way off.
    City,
    /// Crickets at night.
    Crickets,
    /// Tree frogs calling on a wet night.
    Frogs,
    /// The tail of a rattlesnake.
    Rattle,
    /// The hum of a power line or a transformer.
    Hum,

    /// A gull.
    Gull,
    /// A crow.
    Crow,
    /// A red-tailed hawk.
    Hawk,
    /// A small bird singing.
    Songbird,
    /// A dog barking twice.
    Bark,
    /// A coyote howling.
    Howl,
    /// A great horned owl hooting: one long, two short, two long.
    Hoot,
    /// A flock of parakeets screeching.
    Parakeets,
    /// A quail calling: three notes, the middle one the highest.
    Quail,
    /// A cat mewing.
    Mew,
    /// A deer that has been startled.
    Snort,
    /// A dolphin whistling.
    DolphinWhistle,
    /// A dolphin breathing out.
    DolphinBlow,
    /// A sea lion barking, over and over.
    SeaLionBark,
    /// A whale breathing out.
    WhaleBlow,

    /// Many people talking at once.
    Murmur,
    /// The breath knocked out of someone.
    Oof,
    /// Someone who has been startled.
    Yelp,
    /// People on a ride going over the top.
    Screams,
    /// People cheering a point.
    Cheer,

    /// Something struck that did not break.
    Struck(Material),
    /// Something breaking.
    Broken(Material),
    /// A fist landing.
    Punch,
    /// A ball struck with the hand.
    Ball,
    /// A referee's whistle.
    Whistle,
    /// A metal detector that has found something.
    Beep,
    /// A grappling hook being fired.
    Hook,
    /// A parachute opening.
    Canopy,
    /// Something burning.
    Fire,
    /// The ground shaking.
    Quake,

    /// The chain that draws a train up a roller coaster's lift.
    Lift,
    /// A roller coaster's train at speed, at [`Recipe::made_at`] metres a
    /// second.
    Coaster,
    /// The motor and the bearings of a big wheel.
    BigWheel,
    /// The organ of a carousel, playing a waltz.
    Organ,
    /// The chimes of an ice cream truck, playing its tune.
    Chimes,
    /// The pump and the arm of a garbage truck at work.
    Hydraulics,
    /// The fan and the brushes of a street sweeper at work.
    Sweeping,
    /// A flock of pigeons that claps up from the ground.
    WingClaps,

    /// A building coming down whole.
    Collapse,
    /// Timber and steel that bear more than they can for long.
    Creak,
    /// A wrench that takes a bolt out.
    Ratchet,
    /// A part of a car dragged along the road, or a wheel's rim on it, at
    /// [`Recipe::made_at`] metres a second.
    Scrape,
    /// Panels of a car that hang loose and knock.
    Clatter,
    /// Somebody sliding along the ground.
    Scuff,
    /// Somebody's clothes and bag as they roll or pull themselves up.
    Rustle,
    /// An arm, a bat or a club swung through the air.
    Whoosh,
    /// A skateboard's wheels, at [`Recipe::made_at`] metres a second.
    Rolling,
    /// The last of a wave on the sand: a thin sheet of water and foam, at
    /// [`Recipe::made_at`] metres a second.
    Swash,
    /// A gale whistling round roofs and wires.
    Gale,
    /// Air leaving something that sinks.
    Bubbles,
    /// Somebody saying a few words that cannot be made out.
    Talk,
    /// Somebody asking something.
    Ask,
    /// The engine of a sports car, at [`Recipe::made_at`] turns a minute.
    Sporty,
    /// The beeps of a truck that goes backwards.
    Backing,
    /// Water running from a tap or a shower.
    RunningTap,
    /// The motor and the chain of a garage door.
    GarageMotor,
    /// The bell of a burglar alarm.
    AlarmBell,
    /// The horn of a fire alarm: three blasts and a rest.
    FireHorn,
    /// The engine of a dirt bike, at [`Recipe::made_at`] turns a minute.
    DirtBike,
    /// A blade of a paddle that goes into the water, pulls and comes out.
    Paddle,
    /// A hitch that takes hold of its ball, or a hook that is made fast.
    Clank,
    /// A winch that takes a line in, for a little over a second.
    Winch,
    /// Mud that runs out over a road.
    Mudflow,
    /// Somebody who calls for help.
    Help,
    /// The radio of a police car.
    PoliceRadio,
    /// The bell of a front door.
    DoorBell,
    /// The shutter of a phone's camera.
    Shutter,
    /// A phone that shakes on its owner.
    Buzz,
    /// The legs of a crab that runs over the sand.
    Scuttle,
    /// A cat that is stroked.
    Purr,
    /// The voice of a parrot that somebody keeps.
    Parrot,
    /// An animal that eats something crisp out of a hand.
    Crunch,
    /// A drop that falls into a pool in a cave.
    Drip,
    /// Wind over the mouth of a cave.
    Moan,
    /// A wave that runs into a cave by the sea, slams on its end and gurgles out.
    Surge,
    /// A shoe on bare rock.
    StepStone,
    /// Heavy rain some way off, before it is here.
    Downpour,
    /// Sand and dust that the wind drives along.
    Grit,
    /// Cicadas in the brush on a hot day.
    Cicadas,
    /// A large building coming down, or a wing of one.
    GreatFall,
    /// The steel frame of a large building that is about to give way.
    Groan,
    /// A flat tyre that slaps the road, at [`Recipe::made_at`]
    /// metres a second.
    FlatTyre,
    /// A tyre that bursts, and its air going out.
    Burst,
    /// A starter motor that turns an engine which does not catch.
    Cranking,
    /// Steam out of the engine of a car that has boiled over.
    Steam,
    /// A pump that fills a car up, for a little over a second.
    FuelPump,
    /// A can that is emptied into a tank, for a little over a second.
    Pour,
    /// One turn of the handle of a car jack.
    Jack,
    /// An electric car being charged, for a little over a second.
    Charger,
    /// The bell that is rung for whoever wins at a fair.
    PrizeBell,
    /// A video game: something was touched.
    GameBlip,
    /// The same: something was lost.
    GameLost,
    /// A balloon bursts.
    BalloonPop,
    /// Something put down where it is to stand.
    PutDown,
    /// The hum of a refrigerator or of the coolers in a shop.
    Compressor,
    /// A large clock.
    Clockwork,
    /// An arcade machine that nobody plays.
    Arcade,
    /// The horn of a locomotive: five trumpets at once.
    TrainHorn,
    /// The wheels of a train on its rails, at [`Recipe::made_at`] metres a second.
    TrainWheels,
    /// The bell of a level crossing.
    CrossingBell,
    /// The brakes of a train, whose wheels sing.
    BrakeSqueal,
    /// The doors of a train or a tram, and the two notes that tell of them.
    TrainDoors,
    /// The bell of a tram, struck twice.
    TramBell,
    /// The slack between two cars of a freight train that runs out.
    Coupling,
    /// A lift that runs, for a little over a second.
    LiftMotor,
    /// The doors of a lift that slide open or shut.
    LiftDoors,
    /// The bell of a lift that has come.
    LiftBell,
    /// The bell for help in a lift.
    LiftAlarm,
    /// A door between two rooms, or that of a house.
    RoomDoor,
    /// A shoe on a floor indoors.
    StepFloor,
    /// A washing machine at work.
    Washer,
    /// An officer who shouts at somebody to stop.
    Shout,
    /// One call of a tree frog near by.
    Ribbit,
    /// Bats that hunt over a lamp.
    BatChirps,
    /// People who march call out together, once.
    Chant,
    /// The engine of a light aeroplane that misses and quits.
    Sputter,
    /// Hundreds of bees about where they hang.
    Bees,
    /// The few bars an arcade machine plays to call people over.
    ArcadeTune,
    /// A wooden ball that rolls up a lane.
    BallRolls,
    /// The bell of a school, that rings lessons in and out.
    SchoolBell,
    /// The chains of a swing as it turns at the end of its way.
    SwingCreak,
    /// Somebody who slides down a chute of sheet steel, at [`Recipe::made_at`]
    /// metres a second.
    Chute,
    /// The end of a seesaw that comes down.
    Seesaw,
    /// Somebody among the leaves and twigs of a tree.
    Boughs,
    /// A stalk that is cut.
    Snip,
    /// Paper lanterns and ribbons that hang in the wind.
    Paper,
    /// The tones that send a crew out of its fire station.
    StationTones,
    /// The door of a bay that an engine stands in, rolling up or down.
    BayDoor,
    /// A wheel that goes through the water in a hole.
    Puddle,
    /// One wail of the sirens that warn of the sea.
    CoastSiren,
    /// A car whose alarm was turned off.
    Chirp,
    /// Somebody at work in a shop that is to open.
    FittingOut,
    /// One breath of somebody who is fast asleep.
    Snore,
    /// A current that runs out to sea through the breakers.
    RipCurrent,
    /// The tune of the festival of lanterns.
    LanternTune,
    /// The tune of the festival in spring.
    BlossomTune,
    /// The tune of the festival in summer.
    SeasideTune,
    /// The tune of the festival in autumn.
    HarvestTune,

    /// The cover of a manhole dragged aside or back.
    ManholeLid,
    /// A shoe on an iron rung in the wall of a shaft.
    Rung,
    /// A hand that takes hold of a bar of steel.
    Grip,
    /// A tent that is pitched, or taken down.
    TentUp,
    /// The zip of a tent.
    Zip,
    /// Rain on the cloth of a tent, for whoever lies in it.
    RainOnTent,
    /// Hail that rattles down on the ground all round.
    Hail,
    /// Storm water that rushes through a drain.
    Culvert,
    /// A firework that is let off: its shell leaves the pipe.
    Mortar,
    /// The sparks of a firework that crackle as they go out.
    Crackle,
    /// A firework that whistles on its way up.
    ShellWhistle,
    /// People who look up at a firework.
    Ooh,
    /// Something that fries on a hot plate.
    Sizzle,
    /// Jets of water that fall back on stone.
    Jets,
    /// Lines that the wind knocks against hollow masts.
    Halyards,
    /// A floating dock: water under it, and the hinges it hangs on.
    Dock,
    /// A small bell of brass that the wind rings.
    ShipBell,
    /// An old house that is taken apart by hand.
    TearingDown,
    /// The timber frame of a house that goes up: a saw and a nail gun.
    Framing,
    /// A cement mixer at work.
    CementMixer,
    /// The hard heel of a leather shoe, with what it treads on left out.
    LeatherHeel,
    /// The thin heel of a high shoe on something hard.
    HeelClick,
    /// The thick sole of a boot coming down.
    BootThud,
    /// A sandal that slaps the foot in it, a moment after the step.
    SandalSlap,
    /// A bare foot on something hard.
    BarePat,
    /// A rubber sole that turns on a smooth floor.
    SoleSqueak,
    /// The motor that moves the flaps of an aeroplane, or tilts what drives a boat.
    FlapMotor,
    /// The wheels of an aeroplane come to rest in their bay, or lock as they are let down.
    WheelsLock,
    /// The wheels of an aeroplane meet the ground.
    TyreChirp,
    /// A bike comes down on its wheels after a leap or with one of them.
    SpringsLand,
    /// A tree gives way in the wind: its roots tear and its trunk groans.
    TreeCreaks,
    /// A whole tree comes down on a road.
    CrownLands,
    /// A chain saw in a trunk, for a little more than a second.
    ChainSaw,
    /// A horn with a can of gas, that sets off a race.
    AirHorn,
    /// Cowbells that watchers of a race shake.
    Cowbells,
    /// The shutters of many cameras.
    Cameras,
    /// The motor of a barrier's arm.
    ArmMotor,
    /// A fan that blows air: in a castle to bounce on, or through a machine that cools a house.
    Blower,
    /// Dry bearings of something the wind turns.
    VaneSqueak,
    /// A cat yowls at another and spits.
    Yowl,
    /// A raccoon scolds another.
    Chitter,
    /// A coyote or a large cat growls.
    Growl,
    /// Hens in their run.
    Clucks,
    /// Glasses, bottles and ice in a bar.
    BarGlasses,
    /// Many people who dance on a floor of boards.
    DanceFeet,
    /// A few people who laugh at a story.
    Laughs,
    /// Somebody who throws angry words at another.
    Argues,
    /// Onlookers who draw in their breath.
    Gasp,
    /// A carton that is taken off a pile.
    BoxUp,
    /// The machine that keeps the box of a truck cold.
    TruckCooler,
    /// The fuse of a transformer that blows.
    FuseBlows,
    /// Current that jumps a gap where a line or a transformer is broken.
    Arcing,
    /// All that ran in the houses of a street stops at once.
    WindsDown,
    /// A street takes up its hum again.
    WindsUp,
    /// The pumps that bring a quarter its water.
    WaterPumps,
    /// Water that comes out of a broken main, for a little more than a second.
    MainLeaks,
    /// The tones of a telephone that reaches nobody.
    NoService,
    /// Seeds that are sown, and the earth drawn over them.
    Sows,
    /// A watering can that is emptied over a bed.
    Watering,
    /// Something picked from its stalk.
    Picks,
    /// A limb torn off a tree, and its fall.
    LimbFalls,
    /// The tracks of a digger, at [`Recipe::made_at`] metres a second.
    Tracks,
    /// The ring that a crane turns on, and its motor.
    CraneTurns,
    /// The horn of a crane that is about to lift.
    CraneHorn,
    /// A small generator with a petrol engine.
    Generator,
    /// A balloon that fills with gas.
    GasFills,
    /// A large balloon that pulls at its line.
    SkinStrains,
    /// Two short blasts on a whistle, from somebody who directs traffic.
    WhistlePips,
    /// Concrete that splits and the steel in it that gives, as a part of a bridge lets go.
    SpanCracks,
    /// A part of a bridge that comes down flat.
    SpanFalls,
    /// Fuel that runs out of a car onto the road.
    FuelRuns,
    /// What is under a hood as it cooks before it burns.
    Smoulders,
    /// A car in flames.
    CarBurns,
    /// Flames that catch all at once.
    FlamesCatch,
    /// Water on something hot.
    Quenched,
    /// A length of tape pulled off its reel.
    TapePulled,
    /// Tape in the wind.
    TapeFlutters,
    /// Tape that is torn.
    TapeTears,
    /// What runs along a sewer.
    SewerFlow,
    /// A rat that runs.
    RatSqueaks,
    /// A lump that comes away from what blocks a sewer.
    ClogGives,
    /// A sewer that runs free again.
    MainRuns,
    /// Water that wells up through the cover of a sewer.
    WellsUp,
    /// People who breathe in and out together.
    Breaths,
    /// Somebody who counts aloud for those who exercise.
    Coaches,
    /// Somebody who says softly what to do next.
    Guides,
    /// A bronze bowl that is struck and sings.
    SingingBowl,
    /// The feet of several people who do star jumps.
    JumpFeet,
    /// A diving board as somebody leaves it.
    BoardSprings,
    /// Somebody who comes down flat on the water.
    FlatFlop,
    /// Somebody who whoops on a wave.
    Whoops,
    /// Children in cold water.
    Shrieks,
    /// A spade in sand.
    SpadeSand,
    /// A spade in earth.
    SpadeEarth,
    /// A spade in clay.
    SpadeClay,
    /// A spade that meets rock.
    SpadeRings,
    /// The bucket of a digger in the ground.
    BucketBites,
    /// The bucket of a digger on rock.
    BucketScrapes,
    /// Earth that falls out of a bucket.
    EarthFalls,
    /// Tyres that turn on a smooth floor.
    TyreSqueal,
    /// A car that goes over a joint between slabs.
    DeckJoint,
    /// A hull that comes down on the water.
    HullSlap,
    /// Scissors that cut hair.
    Scissors,
    /// A hair dryer.
    HairDryer,
    /// Clothes that are tried on.
    TriesOn,
    /// Jets and brushes on a car that is washed.
    Washes,
    /// A few bars played on a piano.
    PianoBars,
    /// A bottle or a glass that is lifted off a shelf.
    GlassUp,
    /// A packet that is taken into a hand.
    PacketUp,
    /// A bottle that breaks on a floor.
    BottleBreaks,
    /// A pot or a plate that breaks on a floor.
    CrockeryBreaks,
    /// Food that bursts on a floor.
    FoodSplats,
    /// Furniture that tips until it falls.
    GoesOver,
    /// A till as somebody pays at it.
    TillRings,
    /// Somebody who shouts after another.
    HeyThere,
    /// Water out of a cooler.
    CoolerGlugs,
    /// Coffee that is poured into a cup.
    CupFills,
    /// A machine that sells something.
    VendingDrops,
    /// A few bars played on a pipe organ.
    OrganBars,
    /// A hand drawn over the strings of a harp.
    HarpRuns,
    /// A few bars played on a cello.
    CelloBars,
    /// A few bars of somebody who plays drum, cymbals and mouth organ at once.
    BandBars,
    /// A bronze bell rung by its rope.
    RopeBell,
    /// A run played on small bells.
    HandBells,
    /// Somebody who runs on a belt.
    BeltRuns,
    /// A heavy wheel that somebody pedals or rows.
    FlywheelSpins,
    /// Plates on a bar that is set down.
    WeightsClank,
    /// Fists on a heavy bag.
    BagThuds,
    /// Heavy ropes whipped along a floor.
    RopesSlap,
    /// A bar that somebody hangs from.
    BarCreaks,
    /// A trampoline that throws somebody up.
    Trampoline,
    /// A floor full of air that somebody jumps on.
    SoftBounce,
    /// The leaves of a book.
    PagesTurn,
    /// Hands washed under a tap.
    HandsWashed,
    /// A shower that somebody stands under.
    ShowerRuns,
    /// Water on hot stones.
    SaunaHisses,
    /// A gas heater that lights.
    HeaterLights,
    /// Hands rubbed together for warmth.
    HandsRubbed,
    /// A scale with somebody on it.
    ScaleSettles,
    /// The keys and the slip of a cash machine.
    CashKeys,
    /// A copier that copies a sheet.
    Photocopies,
    /// A shredder that takes a sheet.
    Shreds,
    /// A printer that prints a sheet.
    Prints,
    /// A machine that counts coins.
    CoinsCounted,
    /// A projector that runs film.
    ProjectorWhirrs,
    /// Relays and a reel of a large old computer.
    OldComputer,
    /// A wheel turned with a foot.
    Treadle,
    /// Ice that falls into a bin.
    IceTumbles,
    /// A waltz out of the horn of a gramophone.
    GreatHorn,
    /// The wind of a theatre, made with a drum.
    StageWind,
    /// A foot that kicks a ball.
    FootKick,
    /// A keeper who holds a ball.
    GlovesHold,
    /// A ball in the net of a goal.
    NetCatches,
    /// A ball that comes down on grass.
    BallOnGrass,
    /// Somebody who wants the ball.
    WantsBall,
    /// A bat that hits a ball.
    BatCracks,
    /// A ball in a leather glove.
    MittPops,
    /// An umpire who calls what it was.
    UmpireCalls,
    /// A phone that rings for its owner.
    PhoneRings,
    /// Somebody who speaks on a phone.
    PhoneTalk,
    /// Somebody who asks something on a phone.
    PhoneAsks,
    /// A phone that rings at the other end.
    PhoneDials,
    /// A line that is shut.
    CallEnds,
    /// A hull that fills with water.
    HullSinks,
    /// The bell in a cockpit that warns of fire.
    FireWarning,
    /// A fire engine's ladder that turns on its table: a pump that whines and a gear.
    LadderTurns,
    /// The sections of a ladder that run out of each other or back in.
    LadderSlides,
    /// The pawls of a ladder that drop onto a rung.
    LadderLocks,
    /// A boot on a hollow rung of alloy.
    LadderRung,
    /// Somebody on a ladder who talks another down, one foot after the other.
    EasyNow,
    /// A breath let go, and thanks.
    Relieved,
    /// The count before a football is snapped.
    SnapCount,
    /// A football that leaves a hand and spins off.
    PassThrown,
    /// A football between two hands.
    HandsCatch,
    /// Two hands on a back, and shoes that tear at grass.
    TwoHandsTouch,
    /// Praise across a lawn.
    NiceOne,
    /// Hundreds of running shoes on a street.
    ManyFeet,
    /// People along a kerb who clap.
    Clapping,
    /// A paper cup taken off a table, crushed and dropped.
    CupTaken,
    /// Somebody with a microphone at the line of a race.
    RaceVoice,
    /// The mat at the line of a race that reads a runner's chip.
    MatBeeps,
    /// A medal hung round a neck.
    MedalHangs,
    /// Slow words with open hands.
    CalmWords,
    /// A breath let go by somebody who lets it be.
    Sighs,
    /// A small can that sprays.
    SprayCan,
    /// Somebody who coughs and catches their breath.
    Coughs,
    /// Handcuffs that run in over their teeth, one and the other.
    CuffsClose,
    /// Handcuffs that a key opens.
    CuffsOpen,
    /// A bow that is let go.
    BowString,
    /// The bands of a sling that snap back.
    BandSnaps,
    /// A puff of gas behind a ball of paint.
    MarkerPops,
    /// A charge that throws out a net.
    NetFlies,
    /// An arrow that goes in, and shakes.
    ArrowSticks,
    /// A shot through a fence of boards.
    ThroughBoards,
    /// A shot through a hedge.
    ThroughLeaves,
    /// A shot through the thin steel of a car.
    ThroughSteel,
    /// The doors of a bus.
    BusDoors,
    /// The bell over a bus driver.
    StopBell,
    /// The reader beside a bus driver that takes a fare.
    FareTaken,
    /// A bus that says where it stops next.
    NextStop,
    /// What is tied to a vehicle and knocks.
    LoadRattles,
    /// Straps over a load that hum in the wind.
    StrapsHum,
    /// An empty box of steel as large as a room that goes over.
    HollowBoom,
    /// A block of stone or concrete that goes over.
    StoneFalls,
    /// A frame of tubes, or a metal table, that clatters down.
    FrameFalls,
    /// A timed try that wins a medal.
    MedalWon,
    /// A timed try that ends without one.
    TryIsOver,
    /// A choice made.
    Tick,
    /// A list opening.
    Open,
    /// Money changing hands.
    Coins,
    /// Something to tell the player.
    Notice,
}

/// What a sound should measure like, for being what it says it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nature {
    /// How long it is, from least to most, in seconds.
    pub seconds: (f32, f32),
    /// Where the pitch that half of its power is below lies, in hertz.
    pub middle_hz: (f32, f32),
    /// Where its strongest single pitch lies, in hertz, when it has one that
    /// matters.
    pub strongest_hz: Option<(f32, f32)>,
    /// How noisy it is, from least to most: 0 is a pure tone.
    pub noisiness: (f32, f32),
}

/// How loud a loop is kept, and how loud the loudest twentieth of a second
/// of anything that is played once is, as shares of full scale.
const LOOP_LEVEL: f32 = 0.1;
const ONCE_LEVEL: f32 = 0.18;

impl Recipe {
    /// Every sound there is.
    pub fn all() -> impl Iterator<Item = Self> {
        use Recipe::*;
        const PLAIN: &[Recipe] = &[
            StepPaving,
            StepSand,
            StepGrass,
            StepBoards,
            StepWet,
            Land,
            Splash,
            Stroke,
            EngineLow,
            EngineHigh,
            ElectricMotor,
            Diesel,
            Motorcycle,
            Outboard,
            Propeller,
            Rotor,
            HeavyRotor,
            Turbofan,
            Jet,
            Airliner,
            Thrusters,
            Freewheel,
            Tyres,
            TyresWet,
            TyresLoose,
            Skid,
            HullWash,
            AirRush,
            Flutter,
            Horn,
            BusHorn,
            Siren,
            AirBrake,
            Door,
            Starter,
            Rain,
            RainOnRoof,
            Wind,
            Leaves,
            ThunderNear,
            ThunderFar,
            Blast,
            Firework,
            Breaker,
            Surf,
            Brook,
            Underwater,
            Bell,
            City,
            Crickets,
            Frogs,
            Rattle,
            Hum,
            Gull,
            Crow,
            Hawk,
            Songbird,
            Bark,
            Howl,
            Hoot,
            Parakeets,
            Quail,
            Mew,
            Snort,
            DolphinWhistle,
            DolphinBlow,
            SeaLionBark,
            WhaleBlow,
            Murmur,
            Oof,
            Yelp,
            Screams,
            Cheer,
            Punch,
            Ball,
            Whistle,
            Beep,
            Hook,
            Canopy,
            Fire,
            Quake,
            Lift,
            Coaster,
            BigWheel,
            Organ,
            Chimes,
            Hydraulics,
            Sweeping,
            WingClaps,
            Collapse,
            Creak,
            Ratchet,
            Scrape,
            Clatter,
            Scuff,
            Rustle,
            Whoosh,
            Rolling,
            Swash,
            Gale,
            Bubbles,
            Talk,
            Ask,
            Sporty,
            Backing,
            RunningTap,
            GarageMotor,
            AlarmBell,
            FireHorn,
            DirtBike,
            Paddle,
            Clank,
            Winch,
            Mudflow,
            Help,
            PoliceRadio,
            DoorBell,
            Shutter,
            Buzz,
            Scuttle,
            Purr,
            Parrot,
            Crunch,
            Drip,
            Moan,
            Surge,
            StepStone,
            Downpour,
            Grit,
            Cicadas,
            GreatFall,
            Groan,
            FlatTyre,
            Burst,
            Cranking,
            Steam,
            FuelPump,
            Pour,
            Jack,
            Charger,
            PrizeBell,
            GameBlip,
            GameLost,
            BalloonPop,
            PutDown,
            Compressor,
            Clockwork,
            Arcade,
            TrainHorn,
            TrainWheels,
            CrossingBell,
            BrakeSqueal,
            TrainDoors,
            TramBell,
            Coupling,
            LiftMotor,
            LiftDoors,
            LiftBell,
            LiftAlarm,
            RoomDoor,
            StepFloor,
            Washer,
            Shout,
            Ribbit,
            BatChirps,
            Chant,
            Sputter,
            Bees,
            ArcadeTune,
            BallRolls,
            SchoolBell,
            SwingCreak,
            Chute,
            Seesaw,
            Boughs,
            Snip,
            Paper,
            StationTones,
            BayDoor,
            Puddle,
            CoastSiren,
            Chirp,
            FittingOut,
            Snore,
            RipCurrent,
            LanternTune,
            BlossomTune,
            SeasideTune,
            HarvestTune,
            ManholeLid,
            Rung,
            Grip,
            TentUp,
            Zip,
            RainOnTent,
            Hail,
            Culvert,
            Mortar,
            Crackle,
            ShellWhistle,
            Ooh,
            Sizzle,
            Jets,
            Halyards,
            Dock,
            ShipBell,
            TearingDown,
            Framing,
            CementMixer,
            LeatherHeel,
            HeelClick,
            BootThud,
            SandalSlap,
            BarePat,
            SoleSqueak,
            FlapMotor,
            WheelsLock,
            TyreChirp,
            SpringsLand,
            TreeCreaks,
            CrownLands,
            ChainSaw,
            AirHorn,
            Cowbells,
            Cameras,
            ArmMotor,
            Blower,
            VaneSqueak,
            Yowl,
            Chitter,
            Growl,
            Clucks,
            BarGlasses,
            DanceFeet,
            Laughs,
            Argues,
            Gasp,
            BoxUp,
            TruckCooler,
            FuseBlows,
            Arcing,
            WindsDown,
            WindsUp,
            WaterPumps,
            MainLeaks,
            NoService,
            Sows,
            Watering,
            Picks,
            LimbFalls,
            Tracks,
            CraneTurns,
            CraneHorn,
            Generator,
            GasFills,
            SkinStrains,
            WhistlePips,
            SpanCracks,
            SpanFalls,
            FuelRuns,
            Smoulders,
            CarBurns,
            FlamesCatch,
            Quenched,
            TapePulled,
            TapeFlutters,
            TapeTears,
            SewerFlow,
            RatSqueaks,
            ClogGives,
            MainRuns,
            WellsUp,
            Breaths,
            Coaches,
            Guides,
            SingingBowl,
            JumpFeet,
            BoardSprings,
            FlatFlop,
            Whoops,
            Shrieks,
            SpadeSand,
            SpadeEarth,
            SpadeClay,
            SpadeRings,
            BucketBites,
            BucketScrapes,
            EarthFalls,
            TyreSqueal,
            DeckJoint,
            HullSlap,
            Scissors,
            HairDryer,
            TriesOn,
            Washes,
            PianoBars,
            GlassUp,
            PacketUp,
            BottleBreaks,
            CrockeryBreaks,
            FoodSplats,
            GoesOver,
            TillRings,
            HeyThere,
            CoolerGlugs,
            CupFills,
            VendingDrops,
            OrganBars,
            HarpRuns,
            CelloBars,
            BandBars,
            RopeBell,
            HandBells,
            BeltRuns,
            FlywheelSpins,
            WeightsClank,
            BagThuds,
            RopesSlap,
            BarCreaks,
            Trampoline,
            SoftBounce,
            PagesTurn,
            HandsWashed,
            ShowerRuns,
            SaunaHisses,
            HeaterLights,
            HandsRubbed,
            ScaleSettles,
            CashKeys,
            Photocopies,
            Shreds,
            Prints,
            CoinsCounted,
            ProjectorWhirrs,
            OldComputer,
            Treadle,
            IceTumbles,
            GreatHorn,
            StageWind,
            FootKick,
            GlovesHold,
            NetCatches,
            BallOnGrass,
            WantsBall,
            BatCracks,
            MittPops,
            UmpireCalls,
            PhoneRings,
            PhoneTalk,
            PhoneAsks,
            PhoneDials,
            CallEnds,
            HullSinks,
            FireWarning,
            LadderTurns,
            LadderSlides,
            LadderLocks,
            LadderRung,
            EasyNow,
            Relieved,
            SnapCount,
            PassThrown,
            HandsCatch,
            TwoHandsTouch,
            NiceOne,
            ManyFeet,
            Clapping,
            CupTaken,
            RaceVoice,
            MatBeeps,
            MedalHangs,
            CalmWords,
            Sighs,
            SprayCan,
            Coughs,
            CuffsClose,
            CuffsOpen,
            BowString,
            BandSnaps,
            MarkerPops,
            NetFlies,
            ArrowSticks,
            ThroughBoards,
            ThroughLeaves,
            ThroughSteel,
            BusDoors,
            StopBell,
            FareTaken,
            NextStop,
            LoadRattles,
            StrapsHum,
            HollowBoom,
            StoneFalls,
            FrameFalls,
            MedalWon,
            TryIsOver,
            Tick,
            Open,
            Coins,
            Notice,
        ];
        PLAIN
            .iter()
            .copied()
            .chain(Material::ALL.map(Struck))
            .chain(Material::ALL.map(Broken))
    }

    /// Whether it goes round and round.
    pub fn is_loop(self) -> bool {
        use Recipe::*;
        matches!(
            self,
            EngineLow
                | EngineHigh
                | ElectricMotor
                | Diesel
                | Motorcycle
                | Outboard
                | Propeller
                | Rotor
                | HeavyRotor
                | Turbofan
                | Jet
                | Airliner
                | Thrusters
                | Freewheel
                | Tyres
                | TyresWet
                | TyresLoose
                | Skid
                | HullWash
                | AirRush
                | Flutter
                | Siren
                | Rain
                | RainOnRoof
                | Wind
                | Leaves
                | Surf
                | Brook
                | Underwater
                | City
                | Crickets
                | Frogs
                | Rattle
                | Hum
                | Murmur
                | Fire
                | Quake
                | Lift
                | Coaster
                | BigWheel
                | Organ
                | Chimes
                | Hydraulics
                | Sweeping
                | Scrape
                | Clatter
                | Scuff
                | Rolling
                | Swash
                | Gale
                | Bubbles
                | Sporty
                | Backing
                | RunningTap
                | AlarmBell
                | FireHorn
                | DirtBike
                | Mudflow
                | Moan
                | Downpour
                | Grit
                | Cicadas
                | FlatTyre
                | Steam
                | Compressor
                | Clockwork
                | Arcade
                | TrainWheels
                | CrossingBell
                | BrakeSqueal
                | Washer
                | Bees
                | Chute
                | Paper
                | FittingOut
                | RipCurrent
                | LanternTune
                | BlossomTune
                | SeasideTune
                | HarvestTune
                | RainOnTent
                | Hail
                | Culvert
                | Sizzle
                | Jets
                | Halyards
                | Dock
                | TearingDown
                | Framing
                | CementMixer
                | FlapMotor
                | Cowbells
                | Cameras
                | ArmMotor
                | Blower
                | VaneSqueak
                | Clucks
                | BarGlasses
                | DanceFeet
                | TruckCooler
                | WaterPumps
                | Tracks
                | CraneTurns
                | Generator
                | SkinStrains
                | FuelRuns
                | Smoulders
                | CarBurns
                | TapeFlutters
                | SewerFlow
                | WellsUp
                | Breaths
                | JumpFeet
                | TyreSqueal
                | ManyFeet
                | Clapping
                | LoadRattles
                | StrapsHum
        )
    }

    /// How loud the real thing is a metre away as it was made here, in
    /// decibels. Of what is all around, how loud it is where it is heard.
    pub fn level_db(self) -> f32 {
        use Recipe::*;
        match self {
            StepPaving | StepBoards | StepWet => 56.0,
            StepSand | StepGrass => 48.0,
            Land => 66.0,
            Splash => 78.0,
            Stroke => 60.0,

            EngineLow => 72.0,
            EngineHigh => 86.0,
            ElectricMotor => 60.0,
            Diesel => 88.0,
            Motorcycle => 92.0,
            Outboard => 92.0,
            Propeller => 112.0,
            Rotor => 110.0,
            HeavyRotor => 115.0,
            Turbofan => 121.0,
            Jet => 118.0,
            Airliner => 134.0,
            Thrusters => 60.0,
            Freewheel => 54.0,
            Tyres => 86.0,
            TyresWet => 90.0,
            TyresLoose => 86.0,
            Skid => 96.0,
            HullWash => 74.0,
            AirRush => 80.0,
            Flutter => 78.0,
            Horn | BusHorn => 108.0,
            Siren => 112.0,
            AirBrake => 88.0,
            Door => 74.0,
            Starter => 76.0,

            Rain => 62.0,
            RainOnRoof => 66.0,
            Wind => 54.0,
            Leaves => 52.0,
            ThunderNear | ThunderFar => 164.0,
            Blast => 160.0,
            Firework => 146.0,

            Breaker => 96.0,
            Surf => 58.0,
            Brook => 52.0,
            Underwater => 56.0,

            Bell => 112.0,
            City => 50.0,
            Crickets => 44.0,
            Frogs => 52.0,
            Rattle => 66.0,
            Hum => 48.0,

            Gull => 92.0,
            Crow => 92.0,
            Hawk => 94.0,
            Songbird => 82.0,
            Bark => 96.0,
            Howl => 100.0,
            Hoot => 80.0,
            Parakeets => 90.0,
            Quail => 82.0,
            Mew => 74.0,
            Snort => 84.0,
            DolphinWhistle => 82.0,
            DolphinBlow => 84.0,
            SeaLionBark => 98.0,
            WhaleBlow => 100.0,

            Murmur => 66.0,
            Oof => 74.0,
            Yelp => 86.0,
            Screams => 98.0,
            Cheer => 86.0,

            Struck(Material::Steel | Material::Aluminium) => 82.0,
            Struck(Material::Glass) => 74.0,
            Struck(Material::Fabric | Material::Soil | Material::Plant) => 66.0,
            Struck(_) => 76.0,
            Broken(Material::Steel | Material::Concrete | Material::Masonry) => 112.0,
            Broken(Material::Fabric | Material::Rope | Material::Soil) => 84.0,
            Broken(_) => 100.0,
            Punch => 74.0,
            Ball => 78.0,
            Whistle => 96.0,
            Beep => 62.0,
            Hook => 90.0,
            Canopy => 92.0,
            Fire => 72.0,
            Quake => 84.0,

            Lift => 84.0,
            Coaster => 98.0,
            BigWheel => 68.0,
            Organ => 84.0,
            Chimes => 88.0,
            Hydraulics => 80.0,
            Sweeping => 84.0,
            WingClaps => 70.0,

            Collapse => 128.0,
            Creak => 92.0,
            Ratchet => 72.0,
            Scrape => 98.0,
            Clatter => 84.0,
            Scuff => 66.0,
            Rustle => 54.0,
            Whoosh => 64.0,
            Rolling => 74.0,
            Swash => 72.0,
            Gale => 62.0,
            Bubbles => 70.0,
            Talk | Ask => 66.0,
            Sporty => 87.0,
            Backing => 97.0,
            RunningTap => 62.0,
            GarageMotor => 80.0,
            AlarmBell => 104.0,
            FireHorn => 100.0,
            DirtBike => 94.0,
            Paddle => 64.0,
            Clank => 84.0,
            Winch => 86.0,
            Mudflow => 100.0,
            Help => 94.0,
            PoliceRadio => 72.0,
            DoorBell => 74.0,
            Shutter => 54.0,
            Buzz => 52.0,
            Scuttle => 46.0,
            Purr => 52.0,
            Parrot => 80.0,
            Crunch => 56.0,
            Drip => 60.0,
            Moan => 66.0,
            Surge => 98.0,
            StepStone => 57.0,
            Downpour => 60.0,
            Grit => 56.0,
            Cicadas => 54.0,
            GreatFall => 136.0,
            Groan => 108.0,
            FlatTyre => 86.0,
            Burst => 118.0,
            Cranking => 82.0,
            Steam => 70.0,
            FuelPump => 70.0,
            Pour => 66.0,
            Jack => 72.0,
            Charger => 52.0,
            PrizeBell => 72.0,
            GameBlip => 58.0,
            GameLost => 60.0,
            BalloonPop => 88.0,
            PutDown => 62.0,
            Compressor => 50.0,
            Clockwork => 46.0,
            Arcade => 66.0,
            // 110 decibels at 30 m is what a locomotive's horn has to be at most.
            TrainHorn => 136.0,
            TrainWheels => 92.0,
            CrossingBell => 94.0,
            BrakeSqueal => 92.0,
            TrainDoors => 78.0,
            TramBell => 92.0,
            Coupling => 104.0,
            LiftMotor => 58.0,
            LiftDoors => 64.0,
            LiftBell => 66.0,
            LiftAlarm => 84.0,
            RoomDoor => 66.0,
            StepFloor => 56.0,
            Washer => 58.0,
            Shout => 92.0,
            Ribbit => 76.0,
            BatChirps => 66.0,
            Chant => 98.0,
            Sputter => 104.0,
            Bees => 58.0,
            ArcadeTune => 60.0,
            BallRolls => 66.0,
            SchoolBell => 98.0,
            SwingCreak => 64.0,
            Chute => 70.0,
            Seesaw => 72.0,
            Boughs => 62.0,
            Snip => 54.0,
            Paper => 56.0,
            StationTones => 98.0,
            BayDoor => 86.0,
            Puddle => 84.0,
            CoastSiren => 124.0,
            Chirp => 84.0,
            FittingOut => 75.0,
            Snore => 56.0,
            RipCurrent => 79.0,
            LanternTune => 86.0,
            BlossomTune => 86.0,
            SeasideTune => 87.0,
            HarvestTune => 87.0,
            ManholeLid => 86.0,
            Rung => 68.0,
            Grip => 62.0,
            TentUp => 70.0,
            Zip => 62.0,
            RainOnTent => 64.0,
            Hail => 68.0,
            Culvert => 75.0,
            Mortar => 118.0,
            Crackle => 132.0,
            ShellWhistle => 110.0,
            Ooh => 82.0,
            Sizzle => 64.0,
            Jets => 68.0,
            Halyards => 72.0,
            Dock => 62.0,
            ShipBell => 80.0,
            TearingDown => 82.0,
            Framing => 88.0,
            CementMixer => 80.0,
            LeatherHeel => 57.0,
            HeelClick => 62.0,
            BootThud => 58.0,
            SandalSlap => 55.0,
            BarePat => 46.0,
            SoleSqueak => 58.0,
            FlapMotor => 64.0,
            WheelsLock => 86.0,
            TyreChirp => 102.0,
            SpringsLand => 82.0,
            TreeCreaks => 104.0,
            CrownLands => 114.0,
            ChainSaw => 106.0,
            AirHorn => 118.0,
            Cowbells => 86.0,
            Cameras => 64.0,
            ArmMotor => 62.0,
            Blower => 72.0,
            VaneSqueak => 64.0,
            Yowl => 88.0,
            Chitter => 78.0,
            Growl => 82.0,
            Clucks => 66.0,
            BarGlasses => 61.0,
            DanceFeet => 68.0,
            Laughs => 77.0,
            Argues => 82.0,
            Gasp => 72.0,
            BoxUp => 66.0,
            TruckCooler => 76.0,
            FuseBlows => 126.0,
            Arcing => 86.0,
            WindsDown => 56.0,
            WindsUp => 57.0,
            WaterPumps => 74.0,
            MainLeaks => 78.0,
            NoService => 54.0,
            Sows => 58.0,
            Watering => 62.0,
            Picks => 58.0,
            LimbFalls => 108.0,
            Tracks => 86.0,
            CraneTurns => 82.0,
            CraneHorn => 108.0,
            Generator => 80.0,
            GasFills => 84.0,
            SkinStrains => 62.0,
            WhistlePips => 92.0,
            SpanCracks => 112.0,
            SpanFalls => 130.0,
            FuelRuns => 54.0,
            Smoulders => 60.0,
            CarBurns => 86.0,
            FlamesCatch => 104.0,
            Quenched => 82.0,
            TapePulled => 70.0,
            TapeFlutters => 58.0,
            TapeTears => 76.0,
            SewerFlow => 58.0,
            RatSqueaks => 66.0,
            ClogGives => 74.0,
            MainRuns => 92.0,
            WellsUp => 66.0,
            Breaths => 54.0,
            Coaches => 84.0,
            Guides => 68.0,
            SingingBowl => 78.0,
            JumpFeet => 68.0,
            BoardSprings => 86.0,
            FlatFlop => 94.0,
            Whoops => 90.0,
            Shrieks => 88.0,
            SpadeSand => 64.0,
            SpadeEarth => 70.0,
            SpadeClay => 70.0,
            SpadeRings => 84.0,
            BucketBites => 90.0,
            BucketScrapes => 100.0,
            EarthFalls => 86.0,
            TyreSqueal => 74.0,
            DeckJoint => 76.0,
            HullSlap => 92.0,
            Scissors => 62.0,
            HairDryer => 78.0,
            TriesOn => 58.0,
            Washes => 86.0,
            PianoBars => 74.0,
            GlassUp => 62.0,
            PacketUp => 58.0,
            BottleBreaks => 86.0,
            CrockeryBreaks => 84.0,
            FoodSplats => 68.0,
            GoesOver => 78.0,
            TillRings => 68.0,
            HeyThere => 82.0,
            CoolerGlugs => 60.0,
            CupFills => 58.0,
            VendingDrops => 70.0,
            OrganBars => 82.0,
            HarpRuns => 72.0,
            CelloBars => 74.0,
            BandBars => 80.0,
            RopeBell => 94.0,
            HandBells => 78.0,
            BeltRuns => 74.0,
            FlywheelSpins => 68.0,
            WeightsClank => 82.0,
            BagThuds => 76.0,
            RopesSlap => 76.0,
            BarCreaks => 64.0,
            Trampoline => 78.0,
            SoftBounce => 70.0,
            PagesTurn => 54.0,
            HandsWashed => 64.0,
            ShowerRuns => 70.0,
            SaunaHisses => 72.0,
            HeaterLights => 64.0,
            HandsRubbed => 54.0,
            ScaleSettles => 60.0,
            CashKeys => 60.0,
            Photocopies => 66.0,
            Shreds => 72.0,
            Prints => 64.0,
            CoinsCounted => 74.0,
            ProjectorWhirrs => 68.0,
            OldComputer => 66.0,
            Treadle => 64.0,
            IceTumbles => 78.0,
            GreatHorn => 72.0,
            StageWind => 78.0,
            FootKick => 82.0,
            GlovesHold => 76.0,
            NetCatches => 72.0,
            BallOnGrass => 66.0,
            WantsBall => 84.0,
            BatCracks => 100.0,
            MittPops => 84.0,
            UmpireCalls => 90.0,
            PhoneRings => 70.0,
            PhoneTalk => 66.0,
            PhoneAsks => 66.0,
            PhoneDials => 62.0,
            CallEnds => 62.0,
            HullSinks => 80.0,
            FireWarning => 88.0,
            LadderTurns => 82.0,
            LadderSlides => 84.0,
            LadderLocks => 88.0,
            LadderRung => 69.0,
            EasyNow => 72.0,
            Relieved => 66.0,
            SnapCount => 86.0,
            PassThrown => 67.0,
            HandsCatch => 70.0,
            TwoHandsTouch => 71.0,
            NiceOne => 78.0,
            ManyFeet => 74.0,
            Clapping => 78.0,
            CupTaken => 67.0,
            RaceVoice => 92.0,
            MatBeeps => 72.0,
            MedalHangs => 62.0,
            CalmWords => 70.0,
            Sighs => 64.0,
            SprayCan => 72.0,
            Coughs => 78.0,
            CuffsClose => 70.0,
            CuffsOpen => 64.0,
            BowString => 78.0,
            BandSnaps => 74.0,
            MarkerPops => 92.0,
            NetFlies => 94.0,
            ArrowSticks => 78.0,
            ThroughBoards => 90.0,
            ThroughLeaves => 72.0,
            ThroughSteel => 96.0,
            BusDoors => 78.0,
            StopBell => 70.0,
            FareTaken => 66.0,
            NextStop => 72.0,
            LoadRattles => 74.0,
            StrapsHum => 76.0,
            HollowBoom => 100.0,
            StoneFalls => 86.0,
            FrameFalls => 84.0,
            MedalWon => 64.0,
            TryIsOver => 60.0,

            Tick | Open => 56.0,
            Coins | Notice => 62.0,
        }
    }

    /// What it was made at, where it changes with speed: turns a minute of
    /// an engine, metres a second of what moves. 1 of everything else.
    pub fn made_at(self) -> f32 {
        use Recipe::*;
        match self {
            EngineLow => 1_500.0,
            EngineHigh => 4_000.0,
            ElectricMotor => 10.0,
            Diesel => 1_200.0,
            Motorcycle => 3_000.0,
            Outboard => 3_000.0,
            Propeller => 2_400.0,
            Rotor => 410.0,
            HeavyRotor => 255.0,
            Freewheel => 5.0,
            Tyres | TyresWet => 14.0,
            TyresLoose => 9.0,
            Coaster => 14.0,
            HullWash => 8.0,
            AirRush => 25.0,
            Sporty => 3_000.0,
            DirtBike => 5_600.0,
            Scrape => 10.0,
            Rolling => 4.0,
            TrainWheels => 15.0,
            Swash => 1.5,
            FlatTyre => 8.0,
            Chute => 3.0,
            _ => 1.0,
        }
    }

    /// The strongest pitch an engine should have at the speed it was made
    /// at: how often it fires, in hertz.
    fn fires_hz(self) -> f32 {
        use Recipe::*;
        // Of an engine that fires once in two turns, half its cylinders fire
        // each turn.
        let each_turn = match self {
            Motorcycle => 1.0,
            // One cylinder.
            DirtBike => 0.5,
            Diesel | Outboard | Sporty => 3.0,
            _ => 2.0,
        };
        self.made_at() / 60.0 * each_turn
    }

    /// What it should measure like. An engine's pitch is how often it fires;
    /// the calls of animals are where field guides put them.
    pub fn nature(self) -> Nature {
        use Recipe::*;
        let like = |seconds, middle_hz, noisiness| Nature {
            seconds,
            middle_hz,
            strongest_hz: None,
            noisiness,
        };
        let pitched = |seconds, middle_hz, strongest_hz, noisiness| Nature {
            seconds,
            middle_hz,
            strongest_hz: Some(strongest_hz),
            noisiness,
        };
        let engine = |middle_hz| {
            let fires = self.fires_hz();
            // The firing itself or one of its first overtones.
            pitched(
                (1.0, 4.0),
                middle_hz,
                (fires * 0.95, fires * 4.1),
                (0.0, 0.4),
            )
        };
        match self {
            LeatherHeel => like((0.04, 0.3), (700.0, 3_000.0), (0.0, 0.6)),
            HeelClick => like((0.03, 0.3), (1_500.0, 5_000.0), (0.0, 0.6)),
            BootThud => like((0.08, 0.4), (80.0, 500.0), (0.0, 0.5)),
            SandalSlap => like((0.1, 0.4), (600.0, 3_000.0), (0.0, 0.8)),
            BarePat => like((0.05, 0.3), (120.0, 900.0), (0.0, 0.6)),
            SoleSqueak => pitched(
                (0.06, 0.3),
                (1_400.0, 5_000.0),
                (1_400.0, 4_500.0),
                (0.0, 0.4),
            ),
            StepPaving => like((0.08, 0.4), (300.0, 2_500.0), (0.0, 0.6)),
            StepSand => like((0.1, 0.5), (900.0, 5_000.0), (0.1, 1.0)),
            StepGrass => like((0.1, 0.5), (400.0, 4_500.0), (0.05, 1.0)),
            StepBoards => like((0.1, 0.5), (120.0, 700.0), (0.0, 0.4)),
            StepWet => like((0.1, 0.6), (700.0, 5_000.0), (0.05, 1.0)),
            Land => like((0.1, 0.6), (70.0, 500.0), (0.0, 0.4)),
            Splash => like((0.6, 2.5), (500.0, 4_000.0), (0.05, 1.0)),
            Stroke => like((0.3, 1.2), (400.0, 3_500.0), (0.02, 1.0)),

            EngineLow => engine((60.0, 500.0)),
            EngineHigh => engine((130.0, 1_100.0)),
            ElectricMotor => like((1.0, 6.0), (200.0, 1_500.0), (0.0, 0.3)),
            Diesel => engine((60.0, 700.0)),
            Motorcycle => engine((60.0, 700.0)),
            Outboard => engine((140.0, 1_200.0)),
            Propeller => engine((80.0, 700.0)),
            Rotor => engine((40.0, 700.0)),
            HeavyRotor => engine((30.0, 600.0)),
            Turbofan => like((1.5, 6.0), (150.0, 2_600.0), (0.02, 1.0)),
            Jet => like((1.5, 6.0), (250.0, 3_000.0), (0.1, 1.0)),
            Airliner => like((6.0, 12.0), (60.0, 900.0), (0.0, 0.5)),
            Thrusters => like((1.0, 6.0), (90.0, 700.0), (0.0, 0.3)),
            Freewheel => like((1.0, 4.0), (1_500.0, 7_000.0), (0.02, 1.0)),
            Tyres => like((1.5, 6.0), (500.0, 1_300.0), (0.02, 0.9)),
            TyresLoose => like((1.0, 6.0), (400.0, 3_000.0), (0.1, 1.0)),
            TyresWet => like((1.5, 6.0), (1_500.0, 6_000.0), (0.2, 1.0)),
            Skid => pitched((0.8, 4.0), (700.0, 2_200.0), (600.0, 2_000.0), (0.0, 0.3)),
            HullWash => like((1.5, 8.0), (250.0, 2_000.0), (0.05, 1.0)),
            AirRush => like((1.5, 8.0), (200.0, 1_500.0), (0.02, 0.9)),
            Flutter => like((1.0, 5.0), (300.0, 2_500.0), (0.05, 1.0)),
            Horn => pitched((0.3, 1.0), (380.0, 2_200.0), (380.0, 2_200.0), (0.0, 0.05)),
            BusHorn => pitched((0.4, 1.4), (250.0, 1_600.0), (250.0, 1_600.0), (0.0, 0.05)),
            Siren => like((3.0, 6.0), (600.0, 2_600.0), (0.0, 0.1)),
            AirBrake => like((0.4, 1.8), (2_500.0, 9_000.0), (0.2, 1.0)),
            Door => like((0.15, 0.8), (70.0, 700.0), (0.0, 0.4)),
            Starter => like((0.6, 1.8), (150.0, 2_000.0), (0.0, 0.5)),

            Rain => like((3.0, 12.0), (2_000.0, 8_000.0), (0.4, 1.0)),
            RainOnRoof => like((3.0, 12.0), (500.0, 3_000.0), (0.05, 1.0)),
            Wind => like((6.0, 30.0), (150.0, 900.0), (0.0, 0.5)),
            Leaves => like((6.0, 30.0), (2_000.0, 6_500.0), (0.2, 1.0)),
            ThunderNear => like((4.0, 12.0), (80.0, 900.0), (0.0, 0.5)),
            ThunderFar => like((5.0, 14.0), (40.0, 250.0), (0.0, 0.2)),
            Blast => like((1.5, 6.0), (50.0, 700.0), (0.0, 0.5)),
            Firework => like((1.0, 4.0), (80.0, 2_000.0), (0.0, 0.6)),

            Breaker => like((4.0, 9.0), (250.0, 2_500.0), (0.02, 1.0)),
            Surf => like((8.0, 30.0), (250.0, 1_500.0), (0.02, 1.0)),
            Brook => like((4.0, 12.0), (500.0, 2_500.0), (0.02, 0.9)),
            Underwater => like((4.0, 20.0), (60.0, 500.0), (0.0, 0.2)),

            Bell => pitched((3.0, 9.0), (250.0, 1_600.0), (150.0, 900.0), (0.0, 0.1)),
            City => like((8.0, 30.0), (90.0, 700.0), (0.0, 0.3)),
            Rattle => like((1.0, 6.0), (4_000.0, 11_000.0), (0.3, 1.0)),
            Frogs => like((2.0, 10.0), (900.0, 3_200.0), (0.0, 0.5)),
            Crickets => pitched(
                (3.0, 12.0),
                (3_800.0, 5_500.0),
                (3_800.0, 5_500.0),
                (0.0, 0.1),
            ),
            Hum => pitched((1.0, 6.0), (110.0, 500.0), (110.0, 500.0), (0.0, 0.05)),

            Gull => pitched((1.0, 4.0), (900.0, 3_500.0), (800.0, 3_500.0), (0.0, 0.2)),
            Crow => like((0.5, 2.5), (900.0, 2_500.0), (0.0, 0.5)),
            Hawk => like((1.0, 3.5), (1_800.0, 4_500.0), (0.0, 0.5)),
            Songbird => pitched(
                (1.0, 4.0),
                (2_500.0, 7_500.0),
                (2_500.0, 7_500.0),
                (0.0, 0.2),
            ),
            Bark => like((0.3, 1.4), (400.0, 1_800.0), (0.0, 0.4)),
            Howl => pitched((2.0, 7.0), (350.0, 1_500.0), (300.0, 1_500.0), (0.0, 0.1)),
            Hoot => pitched((1.5, 5.0), (200.0, 600.0), (200.0, 500.0), (0.0, 0.1)),
            Parakeets => like((1.0, 3.0), (1_800.0, 5_500.0), (0.0, 0.6)),
            Quail => pitched((0.6, 2.0), (700.0, 2_600.0), (700.0, 2_400.0), (0.0, 0.3)),
            Mew => pitched((0.4, 1.4), (600.0, 2_400.0), (500.0, 2_200.0), (0.0, 0.2)),
            Snort => like((0.2, 1.0), (800.0, 4_000.0), (0.1, 1.0)),
            DolphinWhistle => pitched(
                (0.4, 2.0),
                (5_000.0, 14_000.0),
                (5_000.0, 14_000.0),
                (0.0, 0.2),
            ),
            DolphinBlow => like((0.4, 1.5), (800.0, 5_000.0), (0.2, 1.0)),
            SeaLionBark => like((0.8, 3.0), (250.0, 1_500.0), (0.0, 0.4)),
            WhaleBlow => like((1.0, 4.0), (300.0, 3_000.0), (0.1, 1.0)),

            Murmur => like((5.0, 20.0), (250.0, 1_200.0), (0.0, 0.4)),
            Oof => like((0.2, 0.8), (150.0, 1_200.0), (0.0, 0.3)),
            Yelp => like((0.2, 0.9), (400.0, 1_800.0), (0.0, 0.2)),
            Screams => like((1.5, 5.0), (700.0, 2_200.0), (0.0, 0.3)),
            Cheer => like((1.0, 4.0), (400.0, 1_800.0), (0.0, 0.4)),

            Struck(material) => {
                let middle_hz = match material {
                    Material::Glass => (1_800.0, 8_000.0),
                    Material::Steel => (300.0, 3_000.0),
                    Material::Aluminium => (700.0, 5_000.0),
                    Material::Wood | Material::Plastic => (200.0, 1_800.0),
                    Material::Plant | Material::Rope => (300.0, 4_500.0),
                    Material::Concrete | Material::Masonry => (100.0, 1_200.0),
                    Material::Fabric | Material::Soil => (50.0, 600.0),
                };
                like((0.08, 1.8), middle_hz, (0.0, 1.0))
            }
            Broken(material) => {
                let middle_hz = match material {
                    Material::Glass => (2_500.0, 9_000.0),
                    Material::Steel | Material::Aluminium => (250.0, 3_500.0),
                    Material::Wood | Material::Plastic | Material::Plant => (300.0, 4_500.0),
                    Material::Fabric | Material::Rope => (600.0, 7_000.0),
                    Material::Concrete | Material::Masonry => (70.0, 1_500.0),
                    Material::Soil => (50.0, 900.0),
                };
                like((0.4, 4.0), middle_hz, (0.0, 1.0))
            }
            Punch => like((0.08, 0.5), (70.0, 900.0), (0.0, 0.5)),
            Ball => like((0.08, 0.5), (150.0, 1_200.0), (0.0, 0.4)),
            Beep => pitched((0.08, 0.3), (600.0, 1_100.0), (600.0, 1_000.0), (0.0, 0.3)),
            Whistle => pitched(
                (0.4, 1.5),
                (2_400.0, 4_200.0),
                (2_400.0, 4_200.0),
                (0.0, 0.1),
            ),
            Hook => like((0.4, 1.6), (300.0, 4_500.0), (0.0, 1.0)),
            Canopy => like((0.5, 2.0), (100.0, 1_800.0), (0.0, 0.8)),
            Fire => like((4.0, 15.0), (150.0, 3_000.0), (0.0, 0.8)),
            Quake => like((4.0, 15.0), (30.0, 350.0), (0.0, 0.2)),

            Lift => like((1.0, 6.0), (300.0, 3_500.0), (0.0, 0.8)),
            Coaster => like((1.5, 8.0), (150.0, 1_500.0), (0.0, 0.7)),
            BigWheel => like((2.0, 10.0), (90.0, 700.0), (0.0, 0.3)),
            Organ => like((12.0, 60.0), (250.0, 1_500.0), (0.0, 0.1)),
            Sweeping => like((1.5, 8.0), (400.0, 3_000.0), (0.0, 0.8)),
            Hydraulics => like((1.5, 8.0), (120.0, 1_600.0), (0.0, 0.7)),
            WingClaps => like((0.6, 3.0), (300.0, 4_000.0), (0.1, 1.0)),
            Chimes => like((10.0, 60.0), (700.0, 3_000.0), (0.0, 0.1)),

            Collapse => like((4.0, 9.0), (70.0, 900.0), (0.0, 0.5)),
            Creak => like((0.8, 2.5), (250.0, 1_800.0), (0.0, 0.5)),
            Ratchet => like((0.6, 2.0), (1_500.0, 5_000.0), (0.0, 0.7)),
            Scrape => like((1.5, 6.0), (1_200.0, 4_000.0), (0.0, 0.8)),
            Clatter => like((1.5, 6.0), (300.0, 2_200.0), (0.0, 0.6)),
            Scuff => like((1.0, 5.0), (300.0, 2_500.0), (0.05, 1.0)),
            Rustle => like((0.2, 1.0), (900.0, 4_500.0), (0.05, 1.0)),
            Whoosh => like((0.15, 0.7), (500.0, 2_500.0), (0.0, 0.7)),
            Rolling => like((1.5, 6.0), (250.0, 1_600.0), (0.0, 0.8)),
            Swash => like((3.0, 12.0), (1_800.0, 6_000.0), (0.1, 1.0)),
            Gale => like((6.0, 30.0), (200.0, 1_000.0), (0.0, 0.4)),
            Bubbles => like((1.5, 8.0), (300.0, 1_500.0), (0.0, 0.5)),
            // The pitch of people who speak, and what their mouths make of it.
            Talk | Ask => like((0.6, 2.0), (180.0, 1_200.0), (0.0, 0.3)),
            Sporty => engine((150.0, 1_400.0)),
            Backing => pitched(
                (0.8, 2.0),
                (1_000.0, 1_600.0),
                (1_100.0, 1_400.0),
                (0.0, 0.2),
            ),
            RunningTap => like((2.0, 8.0), (900.0, 5_000.0), (0.03, 1.0)),
            // As long as the door takes.
            GarageMotor => like((2.5, 4.0), (120.0, 1_500.0), (0.0, 0.6)),
            AlarmBell => like((1.0, 4.0), (1_200.0, 4_500.0), (0.0, 0.4)),
            // The horns of the signal that says to leave are near three thousand hertz.
            FireHorn => pitched(
                (3.9, 4.1),
                (2_500.0, 3_500.0),
                (2_800.0, 3_300.0),
                (0.0, 0.2),
            ),
            DirtBike => engine((100.0, 1_300.0)),
            Paddle => like((0.4, 1.4), (400.0, 3_000.0), (0.0, 1.0)),
            Clank => like((0.2, 1.0), (400.0, 3_000.0), (0.0, 0.5)),
            Winch => like((1.0, 1.4), (300.0, 2_500.0), (0.0, 0.5)),
            Mudflow => like((3.0, 12.0), (80.0, 900.0), (0.0, 0.5)),
            Help => like((0.8, 2.2), (500.0, 2_000.0), (0.0, 0.2)),
            // A small loudspeaker leaves nothing low and nothing high.
            PoliceRadio => like((0.9, 2.5), (700.0, 2_600.0), (0.0, 0.6)),
            DoorBell => pitched((1.0, 3.0), (450.0, 1_500.0), (450.0, 1_000.0), (0.0, 0.1)),
            Shutter => like((0.05, 0.4), (1_200.0, 6_000.0), (0.0, 0.9)),
            Buzz => like((0.5, 1.4), (140.0, 900.0), (0.0, 0.3)),
            Scuttle => like((0.3, 1.2), (1_800.0, 6_500.0), (0.0, 1.0)),
            Purr => like((2.0, 4.5), (100.0, 900.0), (0.0, 0.5)),
            Parrot => like((0.4, 1.6), (900.0, 3_500.0), (0.0, 0.4)),
            Crunch => like((0.4, 1.6), (900.0, 5_000.0), (0.0, 1.0)),
            // The chord of the five trumpets that most locomotives in the country have.
            TrainHorn => pitched((1.5, 4.0), (300.0, 1_600.0), (300.0, 1_300.0), (0.0, 0.2)),
            TrainWheels => like((2.0, 6.0), (100.0, 1_200.0), (0.0, 0.7)),
            CrossingBell => like((1.0, 4.0), (600.0, 3_000.0), (0.0, 0.3)),
            BrakeSqueal => pitched(
                (2.0, 5.0),
                (1_500.0, 3_500.0),
                (2_000.0, 3_000.0),
                (0.0, 0.4),
            ),
            TrainDoors => like((1.5, 2.6), (400.0, 1_500.0), (0.0, 0.5)),
            TramBell => like((1.2, 2.2), (600.0, 2_500.0), (0.0, 0.3)),
            Coupling => like((0.4, 1.8), (100.0, 900.0), (0.0, 0.5)),
            LiftMotor => like((1.0, 1.4), (150.0, 700.0), (0.0, 0.4)),
            // As long as the doors take.
            LiftDoors => like((1.0, 1.5), (250.0, 1_600.0), (0.0, 0.8)),
            LiftBell => pitched((0.6, 1.8), (800.0, 1_800.0), (850.0, 920.0), (0.0, 0.1)),
            LiftAlarm => like((1.0, 2.0), (1_200.0, 4_000.0), (0.0, 0.3)),
            RoomDoor => like((0.6, 1.2), (150.0, 1_500.0), (0.0, 0.5)),
            StepFloor => like((0.08, 0.4), (180.0, 1_400.0), (0.0, 0.5)),
            Washer => like((4.0, 12.0), (110.0, 700.0), (0.0, 0.5)),
            Shout => like((0.8, 1.6), (300.0, 1_600.0), (0.0, 0.3)),
            // Field guides put its call between one and three thousand hertz.
            Ribbit => like((0.3, 0.8), (1_000.0, 3_200.0), (0.0, 0.3)),
            BatChirps => like((0.3, 0.9), (7_000.0, 13_000.0), (0.0, 0.5)),

            // The bubble that a drop takes under rings at about a thousand hertz.
            Drip => pitched((0.1, 0.5), (700.0, 3_000.0), (800.0, 1_800.0), (0.0, 0.4)),
            Moan => like((6.0, 20.0), (120.0, 500.0), (0.0, 0.3)),
            Surge => like((3.5, 8.0), (60.0, 1_200.0), (0.0, 0.5)),
            StepStone => like((0.08, 0.4), (500.0, 3_500.0), (0.0, 0.9)),
            Downpour => like((8.0, 30.0), (300.0, 1_400.0), (0.02, 0.9)),
            Grit => like((6.0, 20.0), (3_500.0, 8_000.0), (0.2, 1.0)),
            Cicadas => like((4.0, 15.0), (4_500.0, 7_500.0), (0.0, 0.6)),
            GreatFall => like((8.0, 14.0), (50.0, 800.0), (0.0, 0.5)),
            Groan => like((2.0, 5.0), (150.0, 1_200.0), (0.0, 0.4)),
            FlatTyre => like((1.5, 3.0), (120.0, 1_000.0), (0.0, 0.6)),
            Burst => like((0.6, 2.5), (150.0, 2_500.0), (0.0, 0.8)),
            Cranking => like((1.5, 3.5), (150.0, 1_500.0), (0.0, 0.5)),
            Steam => like((2.0, 10.0), (2_500.0, 7_000.0), (0.1, 1.0)),
            FuelPump => like((1.0, 1.4), (200.0, 1_500.0), (0.0, 0.5)),
            Pour => like((1.0, 1.4), (220.0, 1_500.0), (0.0, 0.5)),
            Jack => like((0.6, 1.4), (500.0, 2_200.0), (0.0, 0.5)),
            Charger => like((1.0, 1.4), (200.0, 1_100.0), (0.0, 0.3)),
            PrizeBell => like((0.8, 3.0), (1_200.0, 4_500.0), (0.0, 0.4)),
            GameBlip => like((0.04, 0.25), (600.0, 2_500.0), (0.0, 0.4)),
            GameLost => like((0.3, 1.2), (200.0, 1_200.0), (0.0, 0.3)),
            BalloonPop => like((0.03, 0.4), (500.0, 4_000.0), (0.0, 1.0)),
            PutDown => like((0.15, 0.6), (130.0, 800.0), (0.0, 0.4)),
            Compressor => like((2.0, 10.0), (110.0, 600.0), (0.0, 0.3)),
            Clockwork => like((1.9, 2.1), (800.0, 3_500.0), (0.0, 0.6)),
            Arcade => like((4.0, 15.0), (500.0, 2_500.0), (0.0, 0.3)),
            Chant => like((1.5, 2.6), (350.0, 1_800.0), (0.0, 0.3)),
            Sputter => like((1.0, 1.8), (180.0, 1_300.0), (0.0, 0.5)),
            Bees => like((3.0, 8.0), (220.0, 1_200.0), (0.0, 0.3)),
            ArcadeTune => like((1.0, 3.0), (500.0, 2_500.0), (0.0, 0.4)),
            BallRolls => like((0.8, 1.6), (120.0, 900.0), (0.0, 0.6)),
            SchoolBell => like((2.0, 4.0), (1_000.0, 4_500.0), (0.0, 0.4)),
            SwingCreak => like((0.3, 1.0), (600.0, 2_600.0), (0.0, 0.5)),
            Chute => like((1.0, 4.0), (250.0, 1_700.0), (0.0, 0.8)),
            Seesaw => like((0.3, 1.0), (110.0, 700.0), (0.0, 0.4)),
            Boughs => like((0.6, 1.5), (1_500.0, 6_000.0), (0.05, 1.0)),
            Snip => like((0.1, 0.4), (900.0, 6_500.0), (0.0, 0.7)),
            Paper => like((3.0, 8.0), (700.0, 3_500.0), (0.05, 1.0)),
            StationTones => like((2.5, 3.2), (500.0, 1_000.0), (0.0, 0.1)),
            BayDoor => like((2.5, 4.0), (150.0, 1_000.0), (0.0, 0.5)),
            Puddle => like((0.4, 1.2), (600.0, 4_000.0), (0.05, 1.0)),
            CoastSiren => like((6.0, 7.5), (300.0, 1_100.0), (0.0, 0.1)),
            Chirp => like((0.1, 0.4), (1_700.0, 3_000.0), (0.0, 0.1)),
            FittingOut => like((8.0, 16.0), (300.0, 2_500.0), (0.0, 0.6)),
            Snore => like((2.0, 3.2), (150.0, 900.0), (0.0, 0.4)),
            RipCurrent => like((4.0, 10.0), (350.0, 1_600.0), (0.02, 1.0)),
            LanternTune => like((10.0, 18.0), (200.0, 1_200.0), (0.0, 0.2)),
            BlossomTune => like((10.0, 18.0), (200.0, 1_400.0), (0.0, 0.2)),
            SeasideTune => like((6.0, 18.0), (250.0, 1_600.0), (0.0, 0.3)),
            HarvestTune => like((6.0, 18.0), (250.0, 2_200.0), (0.0, 0.2)),
            ManholeLid => like((1.0, 2.6), (250.0, 1_500.0), (0.0, 0.6)),
            Rung => like((0.1, 0.5), (300.0, 1_300.0), (0.0, 0.6)),
            Grip => like((0.1, 0.5), (500.0, 2_500.0), (0.0, 0.7)),
            TentUp => like((1.5, 3.0), (700.0, 3_000.0), (0.0, 0.7)),
            Zip => like((0.5, 1.5), (1_800.0, 5_000.0), (0.0, 0.7)),
            RainOnTent => like((3.0, 8.0), (400.0, 2_500.0), (0.0, 0.8)),
            Hail => like((3.0, 8.0), (1_500.0, 7_000.0), (0.0, 0.8)),
            Culvert => like((4.0, 8.0), (120.0, 900.0), (0.0, 0.7)),
            Mortar => like((0.2, 0.7), (80.0, 700.0), (0.0, 0.6)),
            Crackle => like((1.5, 3.0), (1_800.0, 5_500.0), (0.1, 0.9)),
            ShellWhistle => like((1.0, 2.5), (1_800.0, 3_500.0), (0.0, 0.3)),
            Ooh => like((1.0, 2.6), (200.0, 1_500.0), (0.0, 0.3)),
            Sizzle => like((4.0, 8.0), (2_500.0, 6_500.0), (0.1, 0.9)),
            Jets => like((4.0, 8.0), (500.0, 2_800.0), (0.1, 0.9)),
            Halyards => like((6.0, 10.0), (900.0, 3_000.0), (0.0, 0.5)),
            Dock => like((6.0, 12.0), (200.0, 1_000.0), (0.0, 0.6)),
            ShipBell => like((1.0, 3.0), (900.0, 2_600.0), (0.0, 0.2)),
            TearingDown => like((8.0, 14.0), (200.0, 1_800.0), (0.0, 0.6)),
            Framing => like((8.0, 14.0), (500.0, 3_200.0), (0.0, 0.6)),
            CementMixer => like((6.0, 10.0), (350.0, 2_200.0), (0.0, 0.8)),
            FlapMotor => like((1.5, 3.0), (400.0, 1_600.0), (0.0, 0.5)),
            WheelsLock => like((0.4, 1.0), (80.0, 700.0), (0.0, 0.5)),
            TyreChirp => like((0.4, 1.0), (500.0, 2_400.0), (0.0, 0.5)),
            SpringsLand => like((0.4, 1.0), (100.0, 1_200.0), (0.0, 0.6)),
            TreeCreaks => like((1.8, 3.5), (350.0, 1_800.0), (0.0, 0.5)),
            CrownLands => like((1.8, 3.5), (70.0, 1_500.0), (0.0, 0.6)),
            ChainSaw => like((1.1, 1.4), (400.0, 2_800.0), (0.0, 0.6)),
            AirHorn => like((0.8, 1.8), (800.0, 2_600.0), (0.0, 0.3)),
            Cowbells => like((4.0, 8.0), (650.0, 2_400.0), (0.0, 0.3)),
            Cameras => like((3.0, 8.0), (1_300.0, 4_500.0), (0.0, 0.8)),
            ArmMotor => like((0.8, 2.0), (250.0, 1_500.0), (0.0, 0.5)),
            Blower => like((2.0, 8.0), (300.0, 1_400.0), (0.0, 0.7)),
            VaneSqueak => like((3.0, 8.0), (650.0, 1_800.0), (0.0, 0.4)),
            Yowl => like((1.2, 2.4), (500.0, 2_200.0), (0.0, 0.3)),
            Chitter => like((0.8, 1.8), (700.0, 3_000.0), (0.0, 0.4)),
            Growl => like((1.2, 2.6), (180.0, 1_500.0), (0.0, 0.5)),
            BarGlasses => like((5.0, 12.0), (900.0, 4_500.0), (0.0, 0.5)),
            DanceFeet => like((3.5, 4.5), (110.0, 900.0), (0.0, 0.6)),
            Laughs => like((1.2, 2.4), (250.0, 1_600.0), (0.0, 0.3)),
            Argues => like((1.0, 1.8), (300.0, 1_700.0), (0.0, 0.3)),
            Gasp => like((0.6, 1.3), (500.0, 3_000.0), (0.0, 0.8)),
            BoxUp => like((0.4, 1.0), (150.0, 1_500.0), (0.0, 0.6)),
            TruckCooler => like((3.0, 6.0), (100.0, 900.0), (0.0, 0.5)),
            FuseBlows => like((1.2, 3.0), (100.0, 2_500.0), (0.0, 0.8)),
            Arcing => like((0.9, 2.0), (500.0, 4_000.0), (0.0, 0.8)),
            WindsDown => like((1.5, 3.5), (120.0, 900.0), (0.0, 0.5)),
            WindsUp => like((1.5, 3.5), (120.0, 1_000.0), (0.0, 0.5)),
            WaterPumps => like((3.0, 6.0), (200.0, 1_000.0), (0.0, 0.5)),
            MainLeaks => like((1.0, 1.4), (500.0, 4_000.0), (0.02, 1.0)),
            NoService => pitched((0.8, 1.5), (900.0, 1_900.0), (850.0, 1_850.0), (0.0, 0.1)),
            Sows => like((1.0, 1.8), (200.0, 3_000.0), (0.0, 1.0)),
            Watering => like((1.2, 2.4), (900.0, 5_000.0), (0.02, 1.0)),
            Picks => like((0.3, 0.9), (900.0, 5_000.0), (0.0, 1.0)),
            LimbFalls => like((1.5, 3.2), (150.0, 2_500.0), (0.0, 0.8)),
            Tracks => like((2.0, 4.0), (250.0, 2_000.0), (0.0, 0.7)),
            CraneTurns => like((3.0, 6.0), (200.0, 1_300.0), (0.0, 0.5)),
            CraneHorn => pitched((0.7, 1.4), (380.0, 2_200.0), (380.0, 2_200.0), (0.0, 0.1)),
            Generator => like((1.5, 3.0), (90.0, 1_300.0), (0.0, 0.6)),
            GasFills => like((1.2, 2.4), (400.0, 3_500.0), (0.0, 1.0)),
            SkinStrains => like((4.0, 9.0), (90.0, 1_500.0), (0.0, 0.5)),
            WhistlePips => pitched(
                (0.4, 0.9),
                (2_400.0, 3_500.0),
                (2_600.0, 3_200.0),
                (0.0, 0.2),
            ),
            SpanCracks => like((2.0, 3.4), (200.0, 680.0), (0.0, 0.2)),
            SpanFalls => like((3.8, 6.5), (330.0, 1_100.0), (0.1, 0.6)),
            FuelRuns => like((2.2, 3.9), (1_200.0, 4_100.0), (0.1, 0.5)),
            Smoulders => like((3.8, 6.5), (2_200.0, 7_300.0), (0.5, 1.0)),
            CarBurns => like((5.2, 9.1), (480.0, 1_700.0), (0.0, 0.5)),
            FlamesCatch => like((1.1, 2.0), (90.0, 300.0), (0.0, 0.5)),
            Quenched => like((2.1, 3.6), (2_700.0, 9_200.0), (0.5, 1.0)),
            TapePulled => like((0.7, 1.2), (2_100.0, 7_100.0), (0.4, 0.9)),
            TapeFlutters => like((3.0, 5.2), (1_800.0, 6_100.0), (0.4, 0.9)),
            TapeTears => like((0.4, 0.7), (2_600.0, 8_700.0), (0.3, 0.8)),
            SewerFlow => like((4.5, 7.8), (310.0, 1_100.0), (0.0, 0.3)),
            RatSqueaks => like((0.6, 1.0), (2_400.0, 8_100.0), (0.0, 0.2)),
            ClogGives => like((0.9, 1.6), (250.0, 850.0), (0.0, 0.3)),
            MainRuns => like((3.2, 5.5), (130.0, 450.0), (0.0, 0.3)),
            WellsUp => like((3.8, 6.5), (250.0, 830.0), (0.0, 0.3)),
            Breaths => like((5.2, 9.1), (1_600.0, 5_400.0), (0.4, 0.9)),
            Coaches => like((1.5, 2.5), (270.0, 920.0), (0.0, 0.2)),
            Guides => like((2.1, 3.6), (190.0, 640.0), (0.0, 0.2)),
            SingingBowl => like((4.9, 8.5), (140.0, 480.0), (0.0, 0.2)),
            JumpFeet => like((3.5, 6.1), (960.0, 3_200.0), (0.1, 0.5)),
            BoardSprings => like((1.1, 2.0), (85.0, 290.0), (0.0, 0.2)),
            FlatFlop => like((1.1, 2.0), (1_100.0, 3_700.0), (0.2, 0.7)),
            Whoops => like((0.9, 1.5), (240.0, 820.0), (0.0, 0.2)),
            Shrieks => like((1.1, 1.9), (1_100.0, 3_900.0), (0.0, 0.2)),
            SpadeSand => like((0.9, 1.6), (2_300.0, 7_700.0), (0.4, 0.9)),
            SpadeEarth => like((0.9, 1.6), (1_200.0, 4_100.0), (0.2, 0.7)),
            SpadeClay => like((1.0, 1.7), (300.0, 1_000.0), (0.0, 0.3)),
            SpadeRings => like((0.6, 1.1), (860.0, 2_900.0), (0.0, 0.2)),
            BucketBites => like((1.7, 3.0), (180.0, 610.0), (0.0, 0.4)),
            BucketScrapes => like((1.1, 2.0), (730.0, 2_400.0), (0.0, 0.4)),
            EarthFalls => like((1.5, 2.6), (1_000.0, 3_600.0), (0.3, 0.8)),
            TyreSqueal => like((2.2, 3.9), (660.0, 2_200.0), (0.0, 0.2)),
            DeckJoint => like((0.4, 0.8), (55.0, 190.0), (0.0, 0.2)),
            HullSlap => like((0.8, 1.4), (1_600.0, 5_400.0), (0.0, 0.5)),
            Scissors => like((1.0, 1.7), (2_400.0, 8_100.0), (0.0, 0.5)),
            HairDryer => like((3.8, 6.5), (2_500.0, 8_300.0), (0.3, 0.8)),
            TriesOn => like((1.2, 2.0), (1_700.0, 5_900.0), (0.4, 0.9)),
            Washes => like((1.0, 1.7), (1_900.0, 6_500.0), (0.5, 1.0)),
            PianoBars => like((2.0, 4.0), (200.0, 1_200.0), (0.0, 0.3)),
            GlassUp => like((0.4, 0.7), (1_000.0, 3_400.0), (0.0, 0.3)),
            PacketUp => like((0.5, 0.8), (2_100.0, 7_100.0), (0.3, 0.8)),
            BottleBreaks => like((1.0, 1.7), (2_200.0, 7_300.0), (0.0, 0.3)),
            CrockeryBreaks => like((0.8, 1.4), (1_000.0, 3_500.0), (0.0, 0.3)),
            FoodSplats => like((0.4, 0.8), (810.0, 2_700.0), (0.0, 0.4)),
            GoesOver => like((1.0, 1.8), (110.0, 380.0), (0.0, 0.3)),
            TillRings => like((1.3, 2.3), (1_000.0, 3_500.0), (0.0, 0.3)),
            HeyThere => like((0.7, 1.1), (160.0, 530.0), (0.0, 0.3)),
            CoolerGlugs => like((1.4, 2.5), (160.0, 550.0), (0.0, 0.3)),
            CupFills => like((1.6, 2.7), (700.0, 2_400.0), (0.0, 0.4)),
            VendingDrops => like((1.9, 3.2), (160.0, 530.0), (0.0, 0.3)),
            OrganBars => like((3.2, 5.5), (180.0, 610.0), (0.0, 0.3)),
            HarpRuns => like((2.4, 4.2), (290.0, 970.0), (0.0, 0.3)),
            CelloBars => like((3.0, 5.2), (120.0, 400.0), (0.0, 0.3)),
            BandBars => like((2.3, 4.0), (360.0, 1_200.0), (0.0, 0.3)),
            RopeBell => like((3.2, 5.5), (340.0, 1_200.0), (0.0, 0.3)),
            HandBells => like((2.2, 3.8), (540.0, 1_800.0), (0.0, 0.3)),
            BeltRuns => like((2.7, 4.7), (150.0, 510.0), (0.0, 0.3)),
            FlywheelSpins => like((2.4, 4.2), (290.0, 970.0), (0.0, 0.4)),
            WeightsClank => like((1.9, 3.2), (280.0, 940.0), (0.0, 0.3)),
            BagThuds => like((1.4, 2.5), (360.0, 1_200.0), (0.0, 0.5)),
            RopesSlap => like((1.8, 3.1), (790.0, 2_700.0), (0.1, 0.6)),
            BarCreaks => like((1.7, 2.9), (260.0, 880.0), (0.0, 0.3)),
            Trampoline => like((0.7, 1.2), (64.0, 220.0), (0.0, 0.3)),
            SoftBounce => like((0.6, 1.0), (370.0, 1_300.0), (0.0, 0.5)),
            PagesTurn => like((1.0, 1.8), (2_200.0, 7_500.0), (0.3, 0.8)),
            HandsWashed => like((2.2, 3.8), (2_000.0, 6_800.0), (0.6, 1.0)),
            ShowerRuns => like((2.5, 4.4), (2_600.0, 8_900.0), (0.7, 1.0)),
            SaunaHisses => like((2.2, 3.8), (2_400.0, 8_200.0), (0.5, 1.0)),
            HeaterLights => like((2.1, 3.6), (540.0, 1_800.0), (0.1, 0.6)),
            HandsRubbed => like((1.5, 2.6), (1_800.0, 6_000.0), (0.5, 1.0)),
            ScaleSettles => like((1.2, 2.1), (330.0, 1_100.0), (0.0, 0.3)),
            CashKeys => like((1.9, 3.2), (730.0, 2_500.0), (0.0, 0.5)),
            Photocopies => like((2.2, 3.8), (340.0, 1_100.0), (0.0, 0.5)),
            Shreds => like((1.7, 3.0), (350.0, 1_200.0), (0.1, 0.6)),
            Prints => like((2.3, 4.0), (320.0, 1_100.0), (0.0, 0.4)),
            CoinsCounted => like((2.0, 3.4), (1_200.0, 4_200.0), (0.0, 0.3)),
            ProjectorWhirrs => like((2.2, 3.9), (450.0, 1_500.0), (0.0, 0.4)),
            OldComputer => like((2.2, 3.9), (380.0, 1_300.0), (0.0, 0.3)),
            Treadle => like((2.5, 4.3), (250.0, 850.0), (0.0, 0.3)),
            IceTumbles => like((1.2, 2.1), (1_200.0, 4_100.0), (0.0, 0.3)),
            GreatHorn => like((3.4, 6.0), (430.0, 1_400.0), (0.0, 0.3)),
            StageWind => like((2.5, 4.4), (560.0, 1_900.0), (0.0, 0.4)),
            FootKick => like((0.2, 0.3), (77.0, 260.0), (0.0, 0.3)),
            GlovesHold => like((0.5, 0.9), (290.0, 980.0), (0.2, 0.7)),
            NetCatches => like((0.6, 1.1), (1_600.0, 5_200.0), (0.0, 0.5)),
            BallOnGrass => like((0.2, 0.3), (670.0, 2_300.0), (0.0, 0.5)),
            WantsBall => like((0.6, 1.1), (180.0, 620.0), (0.0, 0.3)),
            BatCracks => like((0.4, 0.7), (640.0, 2_200.0), (0.0, 0.3)),
            MittPops => like((0.2, 0.3), (960.0, 3_200.0), (0.0, 0.5)),
            UmpireCalls => like((0.8, 1.4), (190.0, 640.0), (0.0, 0.3)),
            PhoneRings => like((1.5, 2.5), (640.0, 2_200.0), (0.0, 0.3)),
            PhoneTalk => like((1.1, 1.9), (310.0, 1_000.0), (0.0, 0.3)),
            PhoneAsks => like((0.7, 1.3), (340.0, 1_100.0), (0.0, 0.3)),
            PhoneDials => like((1.6, 2.7), (260.0, 870.0), (0.0, 0.3)),
            CallEnds => like((0.8, 1.3), (230.0, 780.0), (0.0, 0.3)),
            HullSinks => like((1.0, 1.8), (170.0, 580.0), (0.0, 0.3)),
            FireWarning => like((0.9, 1.6), (900.0, 3_000.0), (0.0, 0.3)),
            LadderTurns => like((1.1, 1.3), (200.0, 900.0), (0.0, 0.3)),
            LadderSlides => like((1.1, 1.3), (350.0, 1_800.0), (0.0, 0.5)),
            LadderLocks => like((0.9, 1.3), (200.0, 900.0), (0.0, 0.5)),
            LadderRung => like((0.2, 0.5), (300.0, 1_200.0), (0.0, 0.5)),
            EasyNow => like((2.2, 2.9), (200.0, 1_200.0), (0.0, 0.3)),
            Relieved => like((1.4, 2.0), (300.0, 2_000.0), (0.0, 0.6)),
            SnapCount => like((1.3, 1.9), (300.0, 1_400.0), (0.0, 0.4)),
            PassThrown => like((0.4, 0.7), (500.0, 2_200.0), (0.05, 0.7)),
            HandsCatch => like((0.3, 0.6), (300.0, 1_600.0), (0.0, 0.6)),
            TwoHandsTouch => like((0.4, 0.8), (300.0, 2_000.0), (0.05, 0.7)),
            NiceOne => like((0.9, 1.4), (350.0, 1_400.0), (0.0, 0.3)),
            ManyFeet => like((3.5, 4.5), (400.0, 1_800.0), (0.05, 0.7)),
            Clapping => like((4.0, 6.0), (800.0, 2_500.0), (0.05, 0.7)),
            CupTaken => like((0.7, 1.2), (700.0, 3_500.0), (0.0, 0.7)),
            RaceVoice => like((2.6, 3.6), (500.0, 1_800.0), (0.0, 0.4)),
            MatBeeps => like((0.1, 0.2), (2_300.0, 3_300.0), (0.0, 0.2)),
            MedalHangs => like((1.1, 1.7), (1_500.0, 4_000.0), (0.0, 0.4)),
            CalmWords => like((2.2, 2.9), (180.0, 1_200.0), (0.0, 0.3)),
            Sighs => like((1.1, 1.7), (250.0, 1_700.0), (0.0, 0.6)),
            SprayCan => like((0.5, 0.8), (2_500.0, 7_000.0), (0.2, 0.9)),
            Coughs => like((1.4, 2.1), (400.0, 1_700.0), (0.0, 0.5)),
            CuffsClose => like((1.0, 1.6), (1_500.0, 5_000.0), (0.0, 0.5)),
            CuffsOpen => like((0.7, 1.3), (1_400.0, 5_000.0), (0.0, 0.5)),
            BowString => like((0.3, 0.6), (200.0, 1_600.0), (0.0, 0.5)),
            BandSnaps => like((0.15, 0.4), (500.0, 2_800.0), (0.0, 0.7)),
            MarkerPops => like((0.15, 0.4), (350.0, 1_800.0), (0.0, 0.7)),
            NetFlies => like((0.5, 1.0), (200.0, 1_500.0), (0.0, 0.7)),
            ArrowSticks => like((0.3, 0.8), (150.0, 1_200.0), (0.0, 0.6)),
            ThroughBoards => like((0.4, 0.8), (500.0, 2_600.0), (0.0, 0.7)),
            ThroughLeaves => like((0.6, 1.2), (1_800.0, 5_000.0), (0.1, 0.9)),
            ThroughSteel => like((0.5, 1.0), (500.0, 2_800.0), (0.0, 0.6)),
            BusDoors => like((1.2, 1.8), (500.0, 3_500.0), (0.05, 0.8)),
            StopBell => like((0.8, 1.4), (1_200.0, 2_200.0), (0.0, 0.2)),
            FareTaken => like((0.2, 0.5), (1_100.0, 2_500.0), (0.0, 0.2)),
            NextStop => like((2.5, 3.4), (350.0, 1_500.0), (0.0, 0.3)),
            LoadRattles => like((3.5, 4.5), (400.0, 2_500.0), (0.0, 0.6)),
            StrapsHum => like((3.5, 4.5), (300.0, 1_400.0), (0.0, 0.6)),
            HollowBoom => like((2.0, 3.0), (100.0, 700.0), (0.0, 0.5)),
            StoneFalls => like((1.0, 1.8), (150.0, 1_200.0), (0.0, 0.6)),
            FrameFalls => like((1.2, 2.0), (400.0, 2_200.0), (0.0, 0.5)),
            MedalWon => like((1.2, 1.9), (500.0, 1_700.0), (0.0, 0.2)),
            TryIsOver => like((0.6, 1.1), (200.0, 700.0), (0.0, 0.2)),
            Clucks => like((5.0, 10.0), (450.0, 1_800.0), (0.0, 0.4)),
            Tick => like((0.01, 0.2), (900.0, 4_000.0), (0.0, 0.6)),
            Open => like((0.05, 0.4), (400.0, 2_500.0), (0.0, 0.3)),
            Coins => like((0.2, 1.2), (2_500.0, 9_000.0), (0.0, 0.4)),
            Notice => like((0.3, 1.5), (500.0, 2_000.0), (0.0, 0.1)),
        }
    }

    /// Works the sound out: one channel at [`crate::RATE_HZ`], from -1 to 1.
    /// The same every time.
    pub fn render(self) -> Vec<f32> {
        let tape = synth::make(self);
        if self.is_loop() {
            tape.kept(LOOP_LEVEL)
        } else {
            tape.trimmed().kept(ONCE_LEVEL)
        }
    }

    /// The sound as the bytes of a WAV file.
    pub fn wav(self) -> Vec<u8> {
        crate::wav(&self.render())
    }

    /// A few words for a player who cannot hear it, or `None` for what goes
    /// on all the time.
    pub fn caption(self) -> Option<&'static str> {
        use Recipe::*;
        Some(match self {
            Horn | BusHorn => "horn",
            Siren => "a siren",
            WingClaps => "wings clapping",
            Chimes => "an ice cream truck's tune",
            Bell => "a church bell",
            Skid => "tyres screeching",
            ThunderNear | ThunderFar => "thunder",
            Blast => "an explosion",
            Firework => "fireworks",
            Bark => "dog barking",
            Howl => "coyote howling",
            Hoot => "owl hooting",
            Parakeets => "parakeets screeching",
            Quail => "quail calling",
            Mew => "cat mewing",
            Snort => "deer snorting",
            SeaLionBark => "sea lion barking",
            Rattle => "rattlesnake rattling",
            WhaleBlow => "a whale breathing out",
            Yelp | Oof => "someone cries out",
            Screams => "screams from the ride",
            Cheer => "cheering",
            Whistle | WhistlePips => "whistle",
            PianoBars => "a piano",
            BottleBreaks => "glass shattering",
            CrockeryBreaks => "crockery breaking",
            FoodSplats => "something splattering",
            GoesOver => "furniture toppling",
            TillRings => "a till",
            HeyThere => "a shopkeeper shouting",
            VendingDrops => "a vending machine",
            OrganBars => "an organ",
            HarpRuns => "a harp",
            CelloBars => "a cello",
            BandBars => "a one-man band",
            RopeBell => "a bell tolling",
            HandBells => "handbells",
            BeltRuns => "a treadmill",
            WeightsClank => "weights clanking",
            BagThuds => "fists on a bag",
            RopesSlap => "ropes slapping the floor",
            Trampoline => "a trampoline",
            ShowerRuns => "a shower",
            SaunaHisses => "water hissing on hot stones",
            HeaterLights => "a heater lighting",
            CashKeys => "a cash machine",
            Photocopies => "a photocopier",
            Shreds => "a shredder",
            Prints => "a printer",
            CoinsCounted => "coins rattling",
            ProjectorWhirrs => "a film projector",
            OldComputer => "an old computer",
            IceTumbles => "ice tumbling",
            GreatHorn => "a gramophone",
            StageWind => "a wind machine",
            NetCatches => "a ball in the net",
            WantsBall => "a player calling for the ball",
            BatCracks => "the crack of a bat",
            UmpireCalls => "an umpire calling",
            PhoneRings => "a phone ringing",
            HullSinks => "a boat going down",
            FireWarning => "a fire warning",
            LadderTurns => "a ladder turning",
            LadderSlides => "a ladder running out",
            LadderLocks => "a ladder locking",
            LadderRung => "steps on a fire ladder",
            EasyNow => "somebody is talked down a ladder",
            Relieved => "somebody is safe and breathes out",
            SnapCount => "a quarterback's count",
            NiceOne => "praise for a good catch",
            ManyFeet => "many feet running",
            Clapping => "people clapping",
            RaceVoice => "a voice from loudspeakers",
            CalmWords => "calming words",
            SprayCan => "a hiss of spray",
            Coughs => "coughing",
            CuffsClose => "handcuffs closing",
            CuffsOpen => "handcuffs opening",
            MarkerPops => "a paint marker",
            NetFlies => "a net thrown",
            ThroughBoards => "boards holed",
            ThroughSteel => "a car holed",
            BusDoors => "bus doors",
            StopBell => "the bell on a bus",
            NextStop => "the next stop is announced",
            LoadRattles => "a load rattling",
            StrapsHum => "straps humming in the wind",
            HollowBoom => "a large box of steel booming",
            StoneFalls => "stone falling over",
            FrameFalls => "a metal frame clattering down",
            Beep => "beep",
            Punch => "a blow",
            Broken(Material::Glass) => "glass breaking",
            Broken(Material::Steel | Material::Aluminium) => "metal crashing",
            Broken(Material::Concrete | Material::Masonry) => "a wall coming down",
            Broken(Material::Wood | Material::Plant) => "wood splintering",
            Broken(_) => "something breaking",
            Struck(_) => "a thud",
            Collapse => "something large coming down",
            Creak => "creaking",
            Scrape => "metal scraping",
            Backing => "a truck backing up",
            GarageMotor => "a garage door",
            AlarmBell => "a burglar alarm",
            FireHorn => "a fire alarm",
            Clank => "a clank of steel",
            Winch => "a winch",
            TrainHorn => "a train's horn",
            CrossingBell => "a level crossing's bell",
            BrakeSqueal => "a train braking",
            TrainDoors => "a train's doors",
            TramBell => "a tram's bell",
            LiftBell => "a lift's bell",
            LiftAlarm => "a lift's alarm",
            RoomDoor => "a door",
            Shout => "an officer shouting",
            Mudflow => "mud running",
            Help => "someone calls for help",
            Chant => "people chanting",
            Sputter => "an engine sputtering",
            Bees => "bees humming",
            ArcadeTune => "an arcade machine's tune",
            SchoolBell => "a school bell",
            SwingCreak => "a swing creaking",
            Seesaw => "a seesaw",
            Boughs => "leaves rustling",
            Snip => "a snip",
            StationTones => "a fire station's alarm",
            BayDoor => "a large door rolling",
            Puddle => "a splash from a wheel",
            CoastSiren => "the sirens of the coast",
            Chirp => "a car chirping",
            Snore => "somebody snoring",
            ManholeLid => "a manhole cover dragged",
            Rung => "steps on a ladder",
            TentUp => "a tent being pitched",
            Zip => "a zip",
            Culvert | MainLeaks => "water rushing",
            Laughs => "laughter",
            Argues => "an argument",
            Gasp => "a gasp",
            FuseBlows => "a fuse blowing",
            Arcing => "sparks crackling",
            WindsDown => "the power going out",
            WindsUp => "the power coming back",
            NoService => "a phone losing its signal",
            LimbFalls => "a limb tearing off",
            CraneHorn => "a crane's horn",
            Generator => "a generator",
            SpanCracks => "a bridge cracking",
            SpanFalls => "part of a bridge coming down",
            FuelRuns => "fuel running out",
            Smoulders => "something smouldering",
            CarBurns => "something burning",
            FlamesCatch => "flames catching",
            Quenched => "a fire hissing out",
            TapeTears => "tape tearing",
            RatSqueaks => "rats squeaking",
            ClogGives => "something wet coming loose",
            MainRuns => "a sewer rushing free",
            WellsUp => "water welling up",
            Coaches => "a coach counting",
            Guides => "a calm voice leading",
            SingingBowl => "a singing bowl",
            BoardSprings => "a diving board",
            FlatFlop => "a flop on the water",
            Whoops => "a surfer whooping",
            Shrieks => "children shrieking in the water",
            SpadeRings => "a spade on rock",
            BucketBites => "a digger digging",
            BucketScrapes => "a bucket scraping on rock",
            TyreSqueal => "tyres squealing",
            HullSlap => "a hull slapping the water",
            Scissors => "scissors",
            HairDryer => "a hair dryer",
            Washes => "a car being washed",
            GasFills => "a balloon filling",
            Ooh => "a crowd marvelling",
            ShipBell => "a small bell",
            WheelsLock => "an aeroplane's wheels locking",
            TyreChirp => "tyres on a runway",
            SpringsLand => "a bike landing",
            TreeCreaks => "a tree giving way",
            CrownLands => "a tree crashing down",
            ChainSaw => "a chain saw",
            AirHorn => "an air horn",
            Cowbells => "cowbells",
            Cameras => "cameras clicking",
            Yowl => "cats yowling",
            Chitter => "raccoons squabbling",
            Growl => "an animal growling",
            PoliceRadio => "a police radio",
            DoorBell => "a doorbell",
            Buzz => "a phone buzzing",
            Purr => "a cat purring",
            Parrot => "a parrot",
            Gale => "the wind howling",
            Bubbles => "bubbles",
            Surge => "a wave booming in a cave",
            GreatFall => "a large building coming down",
            Groan => "steel groaning",
            Burst => "a tyre bursting",
            PrizeBell => "a bell for a prize",
            BalloonPop => "a balloon bursting",
            Cranking => "an engine that will not start",
            Fire => "fire crackling",
            Quake => "the ground rumbling",
            Jet => "a jetpack",
            Airliner => "an airliner",
            Propeller => "an aeroplane",
            Rotor => "a helicopter",
            HeavyRotor => "a heavy helicopter",
            Turbofan => "a jet",
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Measured, RATE_HZ, read_wav};
    use std::collections::HashSet;

    #[test]
    fn every_sound_measures_like_what_it_is() {
        let mut wrong = Vec::new();
        for recipe in Recipe::all() {
            let samples = recipe.render();
            assert!(samples.iter().all(|one| one.is_finite()), "{recipe:?}");
            let is = Measured::of(&samples, RATE_HZ);
            let nature = recipe.nature();
            let mut check = |what: &str, value: f32, (least, most): (f32, f32)| {
                if !(least..=most).contains(&value) {
                    wrong.push(format!("{recipe:?}: {what} {value}, not {least} to {most}"));
                }
            };
            check("seconds", is.seconds, nature.seconds);
            check("middle", is.middle_hz, nature.middle_hz);
            check("noisiness", is.noisiness, nature.noisiness);
            if let Some(range) = nature.strongest_hz {
                check("strongest", is.strongest_hz, range);
            }
            check("peak", is.peak, (0.12, 0.951));
            if !recipe.is_loop() {
                // Whatever happens at once is loud at once.
                check("first sample", samples[0].abs(), (0.0, 0.01));
                check("last sample", samples[samples.len() - 1].abs(), (0.0, 0.01));
            }
            // Heard on a telephone or a laptop too, but for what is felt
            // more than heard.
            let felt = matches!(
                recipe,
                Recipe::Quake | Recipe::ThunderFar | Recipe::Struck(_) | Recipe::Broken(_)
            );
            check(
                "share on small loudspeakers",
                is.on_small_speakers,
                (if felt { 0.02 } else { 0.25 }, 1.0),
            );
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn a_loop_goes_round_without_a_seam() {
        for recipe in Recipe::all().filter(|recipe| recipe.is_loop()) {
            let samples = recipe.render();
            let last = samples.len() - 1;
            // The step from the end to the start is no greater than the
            // steps the sound takes anyway.
            let step = (samples[0] - samples[last]).abs();
            let mut steps: Vec<f32> = samples.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
            steps.sort_by(f32::total_cmp);
            let usual = steps[steps.len() * 995 / 1_000];
            assert!(
                step <= usual * 1.5 + 1e-3,
                "{recipe:?}: {step} beside {usual}"
            );
            // And neither end is quieter than the rest.
            let part = |from: usize| {
                let window = &samples[from..from + 1_600];
                (window.iter().map(|one| one * one).sum::<f32>() / 1_600.0).sqrt()
            };
            let mut whole: Vec<f32> = (0..samples.len() / 1_600)
                .map(|n| part(n * 1_600))
                .collect();
            whole.sort_by(f32::total_cmp);
            let (quietest, loudest) = (whole[0], whole[whole.len() - 1]);
            for end in [part(0), part(samples.len() - 1_600)] {
                assert!(
                    end >= quietest * 0.7 && end <= loudest * 1.4,
                    "{recipe:?}: {end} at an end, {quietest} to {loudest} within"
                );
            }
        }
    }

    #[test]
    fn a_sound_is_the_same_every_time_and_reads_back_as_a_file() {
        for recipe in [Recipe::Gull, Recipe::Rain, Recipe::Broken(Material::Glass)] {
            let samples = recipe.render();
            assert_eq!(samples, recipe.render());
            let (rate, channels, read) = read_wav(&recipe.wav()).unwrap();
            assert_eq!((rate, channels, read.len()), (RATE_HZ, 1, samples.len()));
        }
    }

    #[test]
    fn loudness_is_in_the_order_ears_would_put_it() {
        use Recipe::*;
        let order = [
            StepSand,
            StepPaving,
            Murmur,
            EngineLow,
            Tyres,
            Bark,
            Horn,
            Rotor,
            Propeller,
            Jet,
            Blast,
            ThunderNear,
        ];
        for pair in order.windows(2) {
            assert!(pair[0].level_db() < pair[1].level_db(), "{pair:?}");
        }
        let once: HashSet<Recipe> = Recipe::all().collect();
        assert_eq!(once.len(), Recipe::all().count(), "a recipe stands twice");
    }
}
