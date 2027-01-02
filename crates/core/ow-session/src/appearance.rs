//! How a replicated entity should look, described without any renderer types.

use crate::NetId;
use crate::fit::{read_parts, write_parts};
use ow_math::Vec3;
use ow_props::{Broken, Prop};
use ow_vehicles::{Build, Held, MachineKind, Parts, ToldJoints};
use ow_wire::{ByteReader, ByteWriter, WireError};

/// How many bytes the cells of a [`Appearance::Screen`] take.
pub const SCREEN_BYTES: usize = 140;

/// A shape the client can build without loading a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrimitiveShape {
    /// A box. Its size is the full length of each side.
    Cuboid,
    /// An ellipsoid. Its size is the full diameter along each axis.
    Sphere,
    /// A flat rectangle facing up. Its size is the X and Z length; Y is ignored.
    Plane,
    /// A spade with its blade towards -Z. Its size is how wide the blade is, how thick
    /// the shaft is and how long it is altogether; the blade has its colour.
    Spade,
    /// A racket with its head towards -Z. Its size is how wide the head is, how thick the
    /// frame is and how long it is altogether; the frame has its colour.
    Racket,
    /// An ice cream upright in its cone. Its size is how wide the scoop is, how high it is
    /// altogether and how wide the scoop is again; the scoop has its colour.
    IceCream,
    /// A golf club with its head towards -Z. Its size is how wide the head is, how thick the
    /// shaft is and how long it is altogether; the head has its colour.
    Club,
    /// A metal detector with its coil towards -Z. Its size is how wide the coil is, how high
    /// all of it is and how long it is altogether; the box on its shaft has its colour.
    Detector,
    /// A model of the library, stretched to its size. Its main parts have its colour.
    Prop(Prop),
    /// A piece that has come off something: a box of its size, as far as it falls and lies,
    /// drawn as what it broke from.
    Broken(Broken),
}

/// A simple figure the client builds from a few solids, standing in for a
/// model that has not been made yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StandIn {
    /// A standing person. The size is shoulder width, height and depth; the
    /// origin is at the feet.
    Person,
    /// A car. The size is width, height and length; the origin is at the
    /// balance point, with the wheels reaching `ground_drop` below it.
    Car,
    /// A light aeroplane. The size is wing span, height and length; the
    /// origin is at the balance point, with the wheels reaching
    /// `ground_drop` below it.
    Plane,
    /// The same aeroplane on floats, whose keels are `ground_drop` below the balance
    /// point.
    Seaplane,
    /// A hole somebody has dug, with a rim round it: drawn on the ground, not cut
    /// into it. The size is how far across it is, how high its rim stands, and how far
    /// across it is again; the origin is on the ground in its middle.
    Hole,
    /// An open boat. The size is width, height and length; the origin is
    /// at the waterline amidships, with the keel `ground_drop` below it.
    Boat,
    /// A motorcycle or bicycle, whose rider is a figure of their own. The size
    /// is width, height with a rider, and length;
    /// the origin is on the ground between the wheels.
    Bike,
    /// A person lying flat in the air, arms and legs spread, as in freefall
    /// or a wingsuit. The size is arm span, body depth and height head to
    /// toe; the origin is at the middle of the body and -Z is head first.
    Flier,
    /// A person hanging under an open parachute. The size is shoulder
    /// width, the person's height and depth; the origin is at the feet and
    /// the canopy is above.
    Parachutist,
    /// A standing person with a jetpack on their back. The size is as for
    /// a person.
    Jetpacker,
    /// A bird in flight, wings spread. The size is wing span, the body's
    /// height and length beak to tail; the origin is under the belly and
    /// -Z is beak first.
    Bird,
    /// A dolphin. The size is width, height with the fin and length; the
    /// origin is under the belly amidships and -Z is nose first.
    Dolphin,
    /// A small submersible. The size is width, height and length; the
    /// origin is at the middle of the hull.
    Submersible,
    /// A dog on its four legs. The size is width, height to the top of
    /// the head and length nose to tail; the origin is on the ground
    /// under its middle and -Z is nose first.
    Dog,
    /// A person standing on a surfboard. The size is the board's width,
    /// the height of board and person, and the board's length; the
    /// origin is under the middle of the board and -Z is nose first.
    Surfer,
    /// A traffic light on its post. The size is the head's width, the
    /// height of it all and the head's depth; -Z faces the drivers it is
    /// for. The colour is that of the lamp that is lit, and which lamp
    /// that is follows from it: red at the top, green at the bottom. A
    /// dark colour is a light with no power.
    TrafficLight,
    /// The trunk of a person whose limbs are drawn apart from it, as when
    /// they lie where they fell. The size is width, height and depth; the
    /// origin is at its middle, Y is towards the head and -Z is the chest.
    Torso,
    /// A person's head on its own, with a face on the -Z side. The size is
    /// width, height and depth; the origin is at its middle.
    Head,
    /// A deer on its four legs. The size is width, height to the top of
    /// the head and length; the origin is on the ground under its middle
    /// and -Z is nose first.
    Deer,
    /// A coyote, measured as a deer is.
    Coyote,
    /// A standing person with an arm out in a blow, measured as a person is.
    Striking,
    /// A standing person with their arms up before their face.
    Guarding,
    /// A city bus with its doors on the right. The size and the origin are as
    /// for a car.
    Bus,
    /// A rabbit sitting on the ground, measured as a deer is.
    Rabbit,
    /// A person sitting as on a bench, measured as they are standing. The
    /// origin is on the ground under their hips.
    Sitting,
    /// Half of a tram's car, with the driver's end at -Z and the end that
    /// joins the other half at +Z. The size is width, height and length; the
    /// origin is on the rails under its middle.
    Tram,
    /// A helicopter without its main rotor. The size is the rotor's width,
    /// the height from the skids to the rotor and the length; the origin is
    /// at the balance point, with the skids reaching `ground_drop` below it.
    /// The client adds the rotor, standing still.
    Helicopter,
    /// A helicopter whose rotor turns, measured as one that stands still is.
    HelicopterRunning,
    /// A sailing dinghy without its mast and sail, measured as a boat is. The
    /// client adds them, turned by the wind there is.
    Dinghy,
    /// A person sitting with both hands ahead of them, on a wheel or bars,
    /// measured as one who sits is.
    Riding,
    /// A jet ski, measured as a boat is.
    JetSki,
    /// A person in the water, measured as one who stands there would be: the
    /// origin is where their feet would hang. Under way they lie along it.
    Swimming,
    /// The hips of someone lying limp, in the clothes of the nearest trunk as
    /// the parts after it are. The size is that of the solid it is to the
    /// physics; the origin is its middle.
    Hips,
    /// An arm of someone lying limp, from the shoulder at the top of the
    /// size to the elbow at the bottom.
    UpperArm,
    /// An arm from the elbow down. The hand is past the size's bottom.
    Forearm,
    /// A leg from the hip to the knee.
    Thigh,
    /// A leg from the knee down, with the foot.
    Shin,
    /// A breaking wave that comes toward -Z. The size is how long, how high
    /// and how thick it is, and the origin its middle; the colour is that of
    /// its water, and the client adds the foam.
    Breaker,
    /// A person standing with a guitar, playing it, measured as a person is.
    Strumming,
    /// A market stall: a tent open towards -Z, with crates of goods where its
    /// table stands. The size is width, height and depth; the origin is on the
    /// ground under its middle.
    Stall,
    /// A stage for a band: a deck under a roof on posts, open towards -Z, with
    /// loudspeakers. The size is width, height and depth; the origin is on the
    /// ground under its middle.
    Stage,
    /// Someone who moves to music where they stand.
    Dancing,
    /// A stone broken out of a bank, as large as it is said; the origin is its
    /// middle.
    Stone,
    /// Someone who climbs up an edge by their hands.
    Climbing,
    /// Someone who goes over something low with a hand on it.
    Vaulting,
    /// A traffic cone; the origin is its middle.
    Cone,
    /// A striped barrier across a closed lane, with lamps on it, that faces
    /// -Z.
    Barrier,
    /// An orange sign on legs that warns of works, which faces -Z.
    WorksSign,
    /// Earth that has come down in a heap, highest towards +Z. The size is
    /// width, height and depth; the origin is under its middle. One as wide as it is
    /// deep is a round pile, highest in the middle.
    Heap,
    /// A whale, measured as a dolphin is, across its flippers.
    Whale,
    /// A sea lion in the water, measured as a dolphin is.
    SeaLion,
    /// A shark, measured as a dolphin is.
    Shark,
    /// An ambulance, standing or on its way without its siren. It faces -Z.
    Ambulance,
    /// An ambulance with its siren and its lights going.
    AmbulanceHurrying,
    /// An ambulance that stands with its lights going and its siren off.
    AmbulanceThere,
    /// A police car, driving as others do. It faces -Z.
    PoliceCar,
    /// A police car with its siren and its lights going.
    PoliceCarHurrying,
    /// A police car that stands with its lights going and its siren off.
    PoliceCarThere,
    /// A person on one knee, bent over something on the ground.
    Kneeling,
    /// A person on a ladder, facing it, measured as they are standing.
    OnLadder,
    /// Someone in the water who can no longer swim and waves for help, measured as
    /// one who swims is.
    Struggling,
    /// Someone in the water on their back, head towards +Z, measured as one who
    /// swims is.
    Floating,
    /// A fire engine, driving as others do. It faces -Z.
    FireEngine,
    /// A fire engine with its siren and its lights going.
    FireEngineHurrying,
    /// A fire engine that stands with its lights going and its siren off.
    FireEngineThere,
    /// A person who holds a fire hose before them, with water coming out of it
    /// toward -Z.
    Hosing,
    /// A snake stretched out over the ground, its head towards -Z.
    Snake,
    /// A rattlesnake coiled up, with its head raised and its tail going.
    SnakeRattling,
    /// The stub of a hydrant that has been knocked off, with water shooting up out of
    /// it. Its height is that of the water.
    BrokenHydrant,
    /// What a film crew has set up in a street, open towards -Z: a painted wall, a
    /// camera on rails, lamps and a screen. The size is width, height and depth; the
    /// origin is on the ground under its middle.
    FilmSet,
    /// The arch at the start and finish of a race, over a path along Z. The size is width,
    /// height and depth; the origin is on the ground under its middle.
    RaceArch,
    /// Someone who holds a phone up before their face to film what they look at.
    Filming,
    /// A crack in the road that gas comes out of. Its height is what the flame's would
    /// be.
    GasLeak,
    /// The same with the gas burning.
    GasFlame,
    /// A raccoon, measured as a deer is.
    Raccoon,
    /// A bobcat, measured as a deer is.
    Bobcat,
    /// A horse with a saddle on, measured as a deer is.
    Horse,
    /// A bucket on a line under a helicopter. The origin is at its bottom.
    Bucket,
    /// Water that falls out of one. The origin is where it comes down, and its height is
    /// how far it falls.
    FallingWater,
    /// A mountain lion, measured as a deer is, with its tail in its length.
    MountainLion,
    /// Someone who flies in a wingsuit with their arms and legs spread, measured as a flier
    /// is.
    Wingsuit,
    /// The open hood of a car, with what is under it, measured and placed as that car is.
    OpenHood,
    /// A paddleboard with nobody on it, measured as a boat is.
    Paddleboard,
    /// A person standing with a paddle in both hands, measured as one who
    /// stands is. The client has them make strokes as they go.
    Paddling,
    /// A food truck with its window open on its right side. It faces -Z; the origin is on
    /// the ground under its middle.
    FoodTruck,
    /// A garbage truck. It faces -Z and lifts bins on its right side.
    GarbageTruck,
    /// One with its arm out and a bin in its grip on the ground.
    GarbageTruckReaching,
    /// One with the bin tipped out over its top.
    GarbageTruckTipping,
    /// The ropes that a window cleaners' platform hangs from, and the beams on the roof. The
    /// wall is on its -Z side.
    CleaningRopes,
    /// The platform window cleaners stand on, with the wall on its -Z side.
    CleaningPlatform,
    /// A mail truck that stands at the kerb. It faces -Z; the origin is on the ground under its
    /// middle.
    MailTruck,
    /// A street sweeper at work. It faces -Z.
    Sweeper,
    /// An ice cream truck on its way, with its tune on. It faces -Z.
    IceCreamTruck,
    /// One that stands with the window on its right side open.
    IceCreamTruckSelling,
    /// A yard sale: a table of odds and ends, a blanket with more, a rail of clothes and a
    /// sign. Those who come to it stand towards -Z; the origin is on the ground under its
    /// middle.
    YardSale,
    /// A coin telescope on its post, which looks towards -Z.
    Telescope,
    /// A windsurfing board with nobody on it and its sail lying on the water,
    /// measured as a boat is.
    WindBoard,
    /// The same with its sail held up. The client turns the sail to the wind,
    /// as it does that of a dinghy.
    WindBoardSailed,
    /// A person who stands leaning back with both hands on a boom, measured as
    /// one who stands is.
    Windsurfing,
    /// A part that has come off a car, and lies by itself. The size, the colour and the
    /// ground drop are the car's; [`Dents::part`] says which part it is, and the origin is in
    /// the middle of that.
    CarPart,
    /// A part that has come off a motorcycle, given as one of a car is.
    BikePart,
    /// A part that has come off an open boat, given as one of a car is.
    BoatPart,
    /// A part that has come off an aeroplane, given as one of a car is.
    PlanePart,
    /// A part that has come off an aeroplane on floats, given as one of a car is.
    SeaplanePart,
    /// A part that has come off a helicopter, given as one of a car is.
    HelicopterPart,
    /// A stone table with a chessboard on top and a stool to each side of it, before and
    /// behind.
    ChessTable,
    /// The posts and the beam a row of rings hangs from, along -Z.
    RingFrame,
    /// A ring on its chain, from the hand that holds it up to the beam.
    HandRing,
    /// Somebody who hangs from a ring by the right hand and reaches ahead with the left.
    /// Their right hand is over the middle of the figure.
    OnRings,
    /// A striped skunk with its tail up, measured as a deer is.
    Skunk,
    /// An opossum, measured as a deer is, with its tail in its length.
    Opossum,
    /// A person bent low on their feet, measured as they are standing. The client
    /// has them step as they go.
    Crouching,
    /// A person sliding along the ground feet first, measured as they are
    /// standing.
    Sliding,
    /// A person rolling over forwards on the ground, measured as they are
    /// standing. The client turns them over.
    Rolling,
    /// A person who hangs by their hands from an edge before them, measured as
    /// they are standing.
    Hanging,
    /// A person with a drum on a strap before them who beats it as they walk, measured as one
    /// who stands is.
    Drumming,
    /// A person who bears a flag on a pole, measured in the same way: the pole goes higher.
    BearingFlag,
    /// A person in a white gown with a veil, measured in the same way.
    Gowned,
    /// A person under a sheet with holes for the eyes, measured in the same way.
    Ghost,
    /// A person in a pointed hat and a cloak, measured in the same way: the hat goes higher.
    Witch,
    /// A float of a parade, which faces -Z. One whose colour is more red than blue carries a
    /// tall hat, and another a cake.
    Float,
    /// The tent of those who clean a beach, with its open side towards -Z.
    CleanUpTent,
    /// A piece of litter. One whose colour is more red than blue is a cup, and another a
    /// bottle.
    Litter,
    /// A wallet somebody has dropped.
    Wallet,
    /// What is put out for a wedding: rows of chairs with a way between them, and an arch
    /// towards -Z.
    Wedding,
    /// Mud that has run out over the ground, thin at its edge. The size is width, height in
    /// the middle and depth; the origin is under its middle.
    Mud,
    /// A kayak with nobody in it, measured as a boat is.
    Kayak,
    /// A person who sits low with their legs ahead of them and a paddle with two blades in
    /// their hands, measured as they are standing. The client has them make strokes as they
    /// go.
    Kayaking,
    /// A person who squats with their back to what they hide behind, measured as they are
    /// standing. The client has them step sideways as they go along it.
    InCover,
    /// A person crouched before the left end of something who leans out past it to their
    /// left, measured in the same way.
    LookingLeft,
    /// The same before its right end, to their right.
    LookingRight,
    /// A person who looks over something low before them, bent, with their hands on it.
    LookingOver,
    /// A person in the air on the way from one edge to another, hands ahead.
    Leaping,
    /// A locomotive for passenger trains, its cab at -Z. The size is width, height above the
    /// rails and length; the origin is on the rails under its middle, as for every car of a
    /// train.
    Locomotive,
    /// A car with two decks for people.
    PassengerCar,
    /// One with a cab at -Z, to drive the train from.
    CabCar,
    /// A locomotive for freight trains, its cab at -Z.
    FreightLocomotive,
    /// A closed car for goods.
    BoxCar,
    /// A car with a tank on it.
    TankCar,
    /// A car for grain or gravel, open below.
    HopperCar,
    /// A low car with two containers on it, one on the other.
    ContainerCar,
    /// The post of a level crossing with its two lights, which are towards +Z, where the cars
    /// wait. The origin is at its foot. The colour says which light is lit: red the left one,
    /// green the right one, black neither.
    CrossingSignal,
    /// The arm of a level crossing. The size is its length, height and thickness; the origin is
    /// where it turns, and it reaches out towards -X.
    CrossingArm,
    /// A harbour seal in the water or on the sand, measured as a sea lion is.
    HarbourSeal,
    /// A person who holds a sign on a stick up, for something they want: the colour of their
    /// shirt says for what.
    Placard,
    /// A wide cloth between two poles that people carry ahead of a march. The colour says
    /// what it is for.
    Banner,
    /// A person in the hat and the veil of somebody who keeps bees.
    Beekeeper,
    /// A cluster of bees, as large as its size; the origin is in its middle. The client has
    /// some fly about it.
    Bees,
    /// The same with more of them in the air, because somebody is too close.
    BeesRestless,
    /// The same when all of them are after somebody.
    BeesRoused,
    /// A light aeroplane whose engine has quit, measured as other aeroplanes are. The client
    /// has it smoke.
    TroubledPlane,
    /// A part of a road that sags and cracks. The size is how far across it is, how deep and
    /// how far across again; the origin is on the road in the middle.
    Sagging,
    /// A hole where a road has fallen in, measured in the same way. The client opens the road
    /// over it.
    Sinkhole,
    /// A piece of the deck of a bridge that has come down, with the road on it and a low wall
    /// along each side. The size is how wide, how thick and how long it is; the origin is on
    /// the road in the middle, and the road runs along Z.
    BridgePiece,
    /// The same of a bridge for people on foot.
    FootbridgePiece,
    /// A person on the seat of a swing with their legs out ahead of them and their hands on its
    /// chains, measured as they are standing.
    SwingingOut,
    /// The same with their legs folded under the seat, as they come back.
    SwingingBack,
    /// A person who sits with their legs straight ahead of them, leaning back, as they go down
    /// a slide, measured in the same way.
    GoingDown,
    /// A string of lanterns and flags between two poles over a path along Z, in the colours of
    /// the festival whose colour it has. The size is width, height and depth; the origin is on
    /// the ground under its middle.
    Garland,
    /// A gate over such a path with the name of that festival on it, measured in the same way.
    FestivalGate,
    /// A storm drain from one chamber to the next, seen from within: how wide, how high and how
    /// long it is from the middle of the one to that of the other. The origin is on its floor
    /// at the near end and it runs along -Z; its far end is as much lower as the ground drop.
    Drain,
    /// The chamber under an iron cover, seen from within: how wide it is, and how high from its
    /// floor up to the cover. The origin is on its floor in the middle, and the rungs are on the
    /// side toward -Z. The first three numbers of its colour say where drains go off: each how
    /// far to the left of the rungs, as a share of a full turn, or 0 for none.
    DrainChamber,
    /// The hole in a road whose iron cover lies beside it, measured across the hole. The origin
    /// is on the road in the middle.
    OpenManhole,
    /// A small tent somebody has pitched, as wide, high and long as its size, with its way in
    /// toward -Z. The origin is on the ground in the middle.
    Tent,
    /// A light jet with two engines at its tail. [`Dents::rigged`] says how its flaps and its
    /// wheels are.
    Jet,
    /// A part that has come off a jet, given as one of a car is.
    JetPart,
    /// A heavy helicopter on wheels, its rotor still.
    HeavyHelicopter,
    /// The same with its rotor turning.
    HeavyHelicopterRunning,
    /// A part that has come off a heavy helicopter, given as one of a car is.
    HeavyHelicopterPart,
    /// A car that burns, seen where its engine is: the height is that of the flames, and there
    /// is only smoke while that is less than a metre. The origin is on the ground.
    CarFire,
    /// Fuel that has run out on the road, as wide as it is long.
    FuelPool,
    /// Tape with stripes between two posts, along X, that closes a place off. The size is its
    /// length, the height of the posts and how wide their feet are; the origin is on the
    /// ground under its middle.
    Tape,
    /// Somebody who directs traffic, with their arms out to both sides.
    Directing,
    /// A balloon that lifts what it hangs on, as wide, high and deep as its size. The origin is
    /// its neck, where its line begins, and it stands up from there along +Y.
    LiftBalloon,
    /// A thruster clamped onto something, as wide, high and long as its size. It pushes towards
    /// -Z, its nozzle looks towards +Z, and the origin is the middle of its clamp.
    GasThruster,
    /// The gas that a thruster blows out, which begins at the origin and goes along +Z as far
    /// as its size is long.
    GasPlume,
    /// Another soil that shows lower down in a hole somebody has dug, drawn over a
    /// [`StandIn::Hole`]: as wide as the hole, as high as its rim, and as far across itself as
    /// its size is deep. The origin is that of the hole.
    LowerSoil,
    /// Rock that shows at the bottom of such a hole, given in the same way.
    RockFloor,
    /// A sewer main, seen from within: laid and sized as a [`StandIn::Drain`] is.
    Sewer,
    /// The chamber under a cover that sewers go off from, as a [`StandIn::DrainChamber`] is.
    SewerChamber,
    /// A rat.
    Rat,
    /// What has set hard in a sewer and blocks it: fat and rags, as wide and high as it.
    Blockage,
    /// Somebody on a mat with both arms up, as in yoga.
    YogaReaching,
    /// Somebody on one leg with the other foot against it and the arms up.
    YogaTree,
    /// Somebody in a long step with the arms out.
    YogaWarrior,
    /// Somebody on hands and feet with the hips up.
    YogaDownDog,
    /// Somebody seated on a mat with the legs crossed.
    YogaSeated,
    /// Somebody who jumps with arms and legs out and in.
    StarJumping,
    /// Somebody who goes down with bent knees and up again.
    Squatting,
    /// Somebody who lets themselves down on their hands and pushes up again.
    PushingUp,
    /// Somebody who bends to one side and to the other.
    SideBending,
    /// A section of the ladder on a fire engine, as wide and high as its size and as long as
    /// that is deep. The origin is the middle of its lower end, between its rails, and it goes
    /// off along -Z.
    RaisedLadder,
}

impl StandIn {
    /// Every figure, in the order of their codes on the wire.
    pub const ALL: &'static [Self] = &[
        Self::Person,
        Self::Car,
        Self::Plane,
        Self::Boat,
        Self::Bike,
        Self::Flier,
        Self::Parachutist,
        Self::Jetpacker,
        Self::Bird,
        Self::Dolphin,
        Self::Submersible,
        Self::Dog,
        Self::Surfer,
        Self::TrafficLight,
        Self::Torso,
        Self::Head,
        Self::Deer,
        Self::Coyote,
        Self::Striking,
        Self::Guarding,
        Self::Bus,
        Self::Rabbit,
        Self::Sitting,
        Self::Tram,
        Self::Helicopter,
        Self::HelicopterRunning,
        Self::Dinghy,
        Self::Riding,
        Self::JetSki,
        Self::Swimming,
        Self::Hips,
        Self::UpperArm,
        Self::Forearm,
        Self::Thigh,
        Self::Shin,
        Self::Breaker,
        Self::Strumming,
        Self::Stall,
        Self::Stage,
        Self::Dancing,
        Self::Stone,
        Self::Climbing,
        Self::Vaulting,
        Self::Cone,
        Self::Barrier,
        Self::WorksSign,
        Self::Heap,
        Self::Whale,
        Self::SeaLion,
        Self::Shark,
        Self::Ambulance,
        Self::AmbulanceHurrying,
        Self::AmbulanceThere,
        Self::PoliceCar,
        Self::PoliceCarHurrying,
        Self::PoliceCarThere,
        Self::Kneeling,
        Self::OnLadder,
        Self::Struggling,
        Self::Floating,
        Self::FireEngine,
        Self::FireEngineHurrying,
        Self::FireEngineThere,
        Self::Hosing,
        Self::Snake,
        Self::SnakeRattling,
        Self::BrokenHydrant,
        Self::FilmSet,
        Self::GasLeak,
        Self::GasFlame,
        Self::Seaplane,
        Self::Hole,
        Self::Raccoon,
        Self::Bobcat,
        Self::Horse,
        Self::Bucket,
        Self::FallingWater,
        Self::MountainLion,
        Self::Wingsuit,
        Self::OpenHood,
        Self::RaceArch,
        Self::Filming,
        Self::Paddleboard,
        Self::Paddling,
        Self::FoodTruck,
        Self::GarbageTruck,
        Self::GarbageTruckReaching,
        Self::GarbageTruckTipping,
        Self::CleaningRopes,
        Self::CleaningPlatform,
        Self::MailTruck,
        Self::Sweeper,
        Self::IceCreamTruck,
        Self::IceCreamTruckSelling,
        Self::YardSale,
        Self::Telescope,
        Self::WindBoard,
        Self::WindBoardSailed,
        Self::Windsurfing,
        Self::CarPart,
        Self::BikePart,
        Self::BoatPart,
        Self::PlanePart,
        Self::SeaplanePart,
        Self::HelicopterPart,
        Self::ChessTable,
        Self::RingFrame,
        Self::HandRing,
        Self::OnRings,
        Self::Skunk,
        Self::Opossum,
        Self::Crouching,
        Self::Sliding,
        Self::Rolling,
        Self::Hanging,
        Self::Drumming,
        Self::BearingFlag,
        Self::Gowned,
        Self::Ghost,
        Self::Witch,
        Self::Float,
        Self::CleanUpTent,
        Self::Litter,
        Self::Wallet,
        Self::Wedding,
        Self::Mud,
        Self::Kayak,
        Self::Kayaking,
        Self::InCover,
        Self::LookingLeft,
        Self::LookingRight,
        Self::LookingOver,
        Self::Leaping,
        Self::Locomotive,
        Self::PassengerCar,
        Self::CabCar,
        Self::FreightLocomotive,
        Self::BoxCar,
        Self::TankCar,
        Self::HopperCar,
        Self::ContainerCar,
        Self::CrossingSignal,
        Self::CrossingArm,
        Self::HarbourSeal,
        Self::Placard,
        Self::Banner,
        Self::Beekeeper,
        Self::Bees,
        Self::BeesRestless,
        Self::BeesRoused,
        Self::TroubledPlane,
        Self::Sagging,
        Self::Sinkhole,
        Self::BridgePiece,
        Self::FootbridgePiece,
        Self::SwingingOut,
        Self::SwingingBack,
        Self::GoingDown,
        Self::Garland,
        Self::FestivalGate,
        Self::Drain,
        Self::DrainChamber,
        Self::OpenManhole,
        Self::Tent,
        Self::Jet,
        Self::JetPart,
        Self::HeavyHelicopter,
        Self::HeavyHelicopterRunning,
        Self::HeavyHelicopterPart,
        Self::CarFire,
        Self::FuelPool,
        Self::Tape,
        Self::Directing,
        Self::LiftBalloon,
        Self::GasThruster,
        Self::GasPlume,
        Self::LowerSoil,
        Self::RockFloor,
        Self::Sewer,
        Self::SewerChamber,
        Self::Rat,
        Self::Blockage,
        Self::YogaReaching,
        Self::YogaTree,
        Self::YogaWarrior,
        Self::YogaDownDog,
        Self::YogaSeated,
        Self::StarJumping,
        Self::Squatting,
        Self::PushingUp,
        Self::SideBending,
        Self::RaisedLadder,
    ];

    /// Whether it is a locomotive or a car of a train on a main line.
    pub fn is_of_train(self) -> bool {
        matches!(
            self,
            Self::Locomotive
                | Self::PassengerCar
                | Self::CabCar
                | Self::FreightLocomotive
                | Self::BoxCar
                | Self::TankCar
                | Self::HopperCar
                | Self::ContainerCar
        )
    }

    /// Whether it is a whole person, who has looks of their own.
    pub fn is_person(self) -> bool {
        matches!(
            self,
            Self::Person
                | Self::Striking
                | Self::Guarding
                | Self::Sitting
                | Self::Riding
                | Self::Paddling
                | Self::Windsurfing
                | Self::Kayaking
                | Self::Drumming
                | Self::BearingFlag
                | Self::Gowned
                | Self::Ghost
                | Self::Witch
                | Self::Strumming
                | Self::Dancing
                | Self::Filming
                | Self::Climbing
                | Self::Vaulting
                | Self::Crouching
                | Self::Sliding
                | Self::Rolling
                | Self::Hanging
                | Self::InCover
                | Self::LookingLeft
                | Self::LookingRight
                | Self::LookingOver
                | Self::Leaping
                | Self::Placard
                | Self::Beekeeper
                | Self::OnLadder
                | Self::OnRings
                | Self::SwingingOut
                | Self::SwingingBack
                | Self::GoingDown
                | Self::Struggling
                | Self::Floating
                | Self::Kneeling
                | Self::Hosing
                | Self::Swimming
                | Self::Surfer
                | Self::Flier
                | Self::Wingsuit
                | Self::Parachutist
                | Self::Jetpacker
        )
    }

    /// Whether it is somebody who looks out from behind something.
    pub fn looks_out(self) -> bool {
        matches!(
            self,
            Self::LookingLeft | Self::LookingRight | Self::LookingOver
        )
    }

    /// What this figure is put together from, if parts can come off it.
    pub fn build(self) -> Option<Build> {
        Some(match self {
            Self::Car | Self::PoliceCar | Self::PoliceCarHurrying | Self::PoliceCarThere => {
                Build::Car
            }
            Self::Bike => Build::Motorcycle,
            Self::Boat => Build::Boat,
            Self::Plane => Build::Aeroplane,
            Self::Seaplane => Build::Seaplane,
            Self::Helicopter | Self::HelicopterRunning => Build::Helicopter,
            Self::Jet => Build::Jet,
            Self::HeavyHelicopter | Self::HeavyHelicopterRunning => Build::HeavyHelicopter,
            _ => return None,
        })
    }

    /// The figure of a part that has come off such a vehicle.
    pub fn part_of(build: Build) -> Self {
        match build {
            Build::Car => Self::CarPart,
            Build::Motorcycle => Self::BikePart,
            Build::Boat => Self::BoatPart,
            Build::Aeroplane => Self::PlanePart,
            Build::Seaplane => Self::SeaplanePart,
            Build::Helicopter => Self::HelicopterPart,
            Build::Jet => Self::JetPart,
            Build::HeavyHelicopter => Self::HeavyHelicopterPart,
        }
    }

    /// What this figure came off, if it is a part that lies by itself.
    pub fn came_off(self) -> Option<Build> {
        Some(match self {
            Self::CarPart => Build::Car,
            Self::BikePart => Build::Motorcycle,
            Self::BoatPart => Build::Boat,
            Self::PlanePart => Build::Aeroplane,
            Self::SeaplanePart => Build::Seaplane,
            Self::HelicopterPart => Build::Helicopter,
            Self::JetPart => Build::Jet,
            Self::HeavyHelicopterPart => Build::HeavyHelicopter,
            _ => return None,
        })
    }
}

/// Where on a person something that goes with them is drawn. The client
/// works out the place itself from how it draws the person, so that a thing
/// stays in the hand however the hand moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CarriedAt {
    /// In the right hand.
    Hand,
    /// On the head.
    Head,
    /// Round the shins, below the knees.
    Legs,
    /// Round all of them, as a net is.
    Around,
    /// In the right hand, which is held up before the shoulder.
    Raised,
    /// In the right hand, with its far end on the ground ahead.
    Down,
    /// Fast on a vehicle, at a place on its outside.
    Hull(OnHull),
}

/// A place on the outside of a vehicle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OnHull {
    /// How far to the right, up and back from the middle of its figure it is, in millimetres.
    at_mm: [i16; 3],
    /// The direction out of the surface there, each part in 127ths.
    out: [i8; 3],
}

impl OnHull {
    /// The place at so many metres to the right, up and back of the middle of a figure, where
    /// `out` points away from the surface. It is kept to the millimetre, no farther than 32
    /// metres off.
    pub fn new(at_m: Vec3, out: Vec3) -> Self {
        let out = out.normalize_or(Vec3::Y);
        Self {
            at_mm: at_m
                .to_array()
                .map(|metres| (metres * 1_000.0).round() as i16),
            out: out.to_array().map(|part| (part * 127.0).round() as i8),
        }
    }

    /// How far to the right, up and back it is, in metres.
    pub fn at_m(self) -> Vec3 {
        Vec3::from_array(self.at_mm.map(|part| f32::from(part) / 1_000.0))
    }

    /// The direction away from the surface.
    pub fn out(self) -> Vec3 {
        Vec3::from_array(self.out.map(f32::from)).normalize_or(Vec3::Y)
    }

    fn write(self, w: &mut ByteWriter) {
        for part in self.at_mm {
            for byte in part.to_le_bytes() {
                w.u8(byte);
            }
        }
        for part in self.out {
            w.u8(part.to_le_bytes()[0]);
        }
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let mut at_mm = [0; 3];
        for part in &mut at_mm {
            *part = i16::from_le_bytes([r.u8()?, r.u8()?]);
        }
        let mut out = [0; 3];
        for part in &mut out {
            *part = i8::from_le_bytes([r.u8()?]);
        }
        Ok(Self { at_mm, out })
    }
}

impl CarriedAt {
    /// The code of a place on a vehicle on the wire.
    const HULL: u8 = 6;
    /// Every place on somebody, in the order of their codes on the wire.
    pub const ALL: [Self; 6] = [
        Self::Hand,
        Self::Head,
        Self::Legs,
        Self::Around,
        Self::Raised,
        Self::Down,
    ];

    fn write(self, w: &mut ByteWriter) {
        match self {
            Self::Hand => w.u8(0),
            Self::Head => w.u8(1),
            Self::Legs => w.u8(2),
            Self::Around => w.u8(3),
            Self::Raised => w.u8(4),
            Self::Down => w.u8(5),
            Self::Hull(place) => {
                w.u8(Self::HULL);
                place.write(w);
            }
        }
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let code = r.u8()?;
        if code == Self::HULL {
            return Ok(Self::Hull(OnHull::read(r)?));
        }
        let known = Self::ALL.get(usize::from(code)).copied();
        known.ok_or(WireError::UnknownTag(code))
    }
}

/// How the levers of an aeroplane are set, for it to be drawn and heard by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Rigged {
    /// The notch its flaps are in: 0 for in, 1 for taking off, 2 for landing.
    pub flaps: u8,
    /// Whether its wheels are folded away, or on their way there.
    pub wheels_up: bool,
    /// Whether its engines run.
    pub runs: bool,
}

impl Rigged {
    /// As one byte.
    pub fn to_byte(self) -> u8 {
        self.flaps.min(2) | u8::from(self.wheels_up) << 2 | u8::from(self.runs) << 3
    }

    /// What such a byte says. What it cannot say is taken for the nearest it can.
    pub fn from_byte(byte: u8) -> Self {
        Self {
            flaps: (byte & 3).min(2),
            wheels_up: byte & 4 != 0,
            runs: byte & 8 != 0,
        }
    }
}

/// How knocked in the four sides of a car are, each 0 for whole to 3 for crushed, or how an
/// aeroplane is rigged, and which parts of a vehicle hang loose or are gone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Dents {
    /// Two bits for each side of a car, or the byte of a [`Rigged`].
    sides: u8,
    parts: Parts,
}

impl Dents {
    /// Nothing is dented.
    pub const NONE: Self = Self {
        sides: 0,
        parts: Parts::WHOLE,
    };
    /// The worst a side can be.
    pub const WORST: u8 = 3;
    /// The shares of a car's strength, 0 to 1, that have gone when the side that took
    /// the blows is dented, bent and crushed.
    const FROM: [f64; 3] = [0.03, 0.3, 0.7];

    /// The dents of a car that has lost a share `gone` of its strength, 0 to 1, to
    /// `blows` on its front, back, left and right, which are weighed against each other.
    /// Without any blow known, it is the front that took it.
    pub fn of(gone: f64, blows: [f64; 4]) -> Self {
        let most = blows.iter().copied().fold(0.0, f64::max);
        let mut dents = 0;
        for (side, blow) in blows.iter().enumerate() {
            let took = if most > 0.0 {
                blow / most
            } else if side == 0 {
                1.0
            } else {
                0.0
            };
            let level = Self::FROM.iter().filter(|from| gone * took >= **from);
            dents |= (level.count() as u8) << (side * 2);
        }
        Self {
            sides: dents,
            parts: Parts::WHOLE,
        }
    }

    /// The same on a vehicle whose parts are like this.
    pub fn with_parts(self, parts: Parts) -> Self {
        Self { parts, ..self }
    }

    /// The same on an aeroplane that is rigged so. It has no sides that are dented.
    pub fn with_rigged(self, rigged: Rigged) -> Self {
        Self {
            sides: rigged.to_byte(),
            ..self
        }
    }

    /// How an aeroplane is rigged. Of anything else it means nothing.
    pub fn rigged(self) -> Rigged {
        Rigged::from_byte(self.sides)
    }

    /// Which parts hang loose or are gone.
    pub fn parts(self) -> Parts {
        self.parts
    }

    /// The same dents on one part that lies by itself.
    pub fn of_part(self, number: usize) -> Self {
        self.with_parts(Parts::WHOLE.with(number, Held::Off))
    }

    /// Which part it is that lies by itself.
    pub fn part(self) -> Option<usize> {
        self.parts.that_are(Held::Off).next()
    }

    /// How dented the front, the back, the left and the right are, 0 to 3.
    pub fn sides(self) -> [u8; 4] {
        [0, 2, 4, 6].map(|by| (self.sides >> by) & 3)
    }
}

/// What to draw for an entity.
#[derive(Debug, Clone, PartialEq)]
pub enum Appearance {
    /// Nothing is drawn.
    Hidden,
    /// A simple coloured solid.
    Primitive {
        /// The solid to draw.
        shape: PrimitiveShape,
        /// Its size in metres along each local axis.
        size: Vec3,
        /// Its colour as linear red, green, blue and alpha, each 0 to 1.
        color: [f32; 4],
    },
    /// A figure built from a few solids.
    Figure {
        /// Which figure.
        kind: StandIn,
        /// Its overall size in metres along each local axis.
        size: Vec3,
        /// Its main colour as linear red, green, blue and alpha, each 0 to 1.
        color: [f32; 4],
        /// How far below the origin the figure reaches, in metres.
        ground_drop: f32,
        /// How knocked in a car is; what is no car has none.
        dents: Dents,
    },
    /// A solid that goes with a person: held, worn or wrapped round them.
    /// It is drawn where it belongs on the figure of whoever has it, and
    /// not at all while they are not drawn standing. The entity's own place
    /// only says roughly where it is.
    Carried {
        /// Whoever has it.
        by: NetId,
        /// Where on them it is.
        at: CarriedAt,
        /// The solid to draw.
        shape: PrimitiveShape,
        /// Its size in metres: width, height and length forwards.
        size: Vec3,
        /// Its colour as linear red, green, blue and alpha, each 0 to 1.
        color: [f32; 4],
        /// How far it lights the way ahead, in metres; 0 when it does not.
        lights_m: f32,
    },
    /// The pieces on a chess table whose foot is at the entity's place, seen from the side
    /// of white, who looks towards -Z.
    Chessmen {
        /// What stands on the 64 squares, two in each byte with the first in its low half:
        /// 0 for nothing, 1 to 6 for white's pawn, knight, bishop, rook, queen and king and
        /// 7 to 12 for black's. The squares go along the row nearest to white from its left,
        /// and then row by row.
        squares: [u8; 32],
        /// The squares the last move was from and to, 0 to 63; the same twice before any.
        last: [u8; 2],
    },
    /// What the screen of a game shows, on a flat that looks towards +Z and gives light of
    /// its own. It has 20 cells across and 14 down, row by row from the upper left; the origin is its middle.
    Screen {
        /// How wide and how high it is, in metres.
        size: [f32; 2],
        /// The numbers of the colours, two cells to a byte, the first of them in its lower
        /// half.
        cells: [u8; SCREEN_BYTES],
    },
    /// A working machine, whose parts are where its joints put them. The origin is on the
    /// ground under its middle.
    Machine {
        /// Which machine.
        kind: MachineKind,
        /// Its main colour as linear red, green, blue and alpha, each 0 to 1.
        color: [f32; 4],
        /// How its joints stand.
        joints: ToldJoints,
    },
    /// A model from a content package, named by its asset path.
    Model {
        /// The asset path inside the package, for example `props/bench.glb`.
        asset: String,
    },
}

impl PrimitiveShape {
    /// Whether something that looks so holds up whoever walks into it as a box of its size
    /// does. A ball rolls away, and leaves and water give way.
    pub fn is_like_a_box(self) -> bool {
        match self {
            Self::Cuboid => true,
            Self::Prop(prop) => prop.is_like_a_box(),
            Self::Broken(broken) => !matches!(broken, Broken::Leaves | Broken::Fronds),
            _ => false,
        }
    }

    /// Every plain solid, in the order of their codes on the wire.
    const ALL: [Self; 8] = [
        Self::Cuboid,
        Self::Sphere,
        Self::Plane,
        Self::Spade,
        Self::Racket,
        Self::IceCream,
        Self::Club,
        Self::Detector,
    ];

    /// Where the codes of the library's models begin, and those of broken pieces.
    const PROPS_FROM: u8 = 64;
    const BROKEN_FROM: u8 = 192;
    /// Stands before the number of a model for which no code is left.
    const PROP_FOLLOWS: u8 = u8::MAX;

    /// Models keep the one byte they had while there is one for them, so that what was
    /// recorded before there were more of them still reads.
    fn write(self, w: &mut ByteWriter) {
        match self {
            Self::Prop(prop) => {
                let left = Self::BROKEN_FROM - Self::PROPS_FROM;
                match u8::try_from(prop.number()) {
                    Ok(number) if number < left => w.u8(Self::PROPS_FROM + number),
                    _ => {
                        w.u8(Self::PROP_FOLLOWS);
                        w.varint(u64::from(prop.number()));
                    }
                }
            }
            Self::Broken(broken) => w.u8(Self::BROKEN_FROM + broken.number()),
            _ => w.u8(Self::ALL.iter().position(|one| *one == self).unwrap_or(0) as u8),
        }
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let code = r.u8()?;
        let found = if code == Self::PROP_FOLLOWS {
            let number = u16::try_from(r.varint()?).ok();
            number.and_then(Prop::from_number).map(Self::Prop)
        } else if let Some(number) = code.checked_sub(Self::BROKEN_FROM) {
            Broken::from_number(number).map(Self::Broken)
        } else if let Some(number) = code.checked_sub(Self::PROPS_FROM) {
            Prop::from_number(u16::from(number)).map(Self::Prop)
        } else {
            Self::ALL.get(usize::from(code)).copied()
        };
        found.ok_or(WireError::UnknownTag(code))
    }
}

impl Appearance {
    /// An undented figure of this size in metres, standing with its middle where it is put.
    pub fn figure(kind: StandIn, size: Vec3, color: [f32; 4]) -> Self {
        Self::Figure {
            kind,
            size,
            color,
            ground_drop: 0.0,
            dents: Dents::NONE,
        }
    }

    pub(crate) fn write(&self, w: &mut ByteWriter) {
        match self {
            Self::Hidden => w.u8(0),
            Self::Primitive { shape, size, color } => {
                w.u8(1);
                shape.write(w);
                for v in size.to_array().into_iter().chain(*color) {
                    w.f32(v);
                }
            }
            Self::Model { asset } => {
                w.u8(2);
                w.string(asset);
            }
            Self::Figure {
                kind,
                size,
                color,
                ground_drop,
                dents,
            } => {
                w.u8(3);
                w.u8(StandIn::ALL
                    .iter()
                    .position(|figure| figure == kind)
                    .unwrap_or(0) as u8);
                for v in size.to_array().into_iter().chain(*color) {
                    w.f32(v);
                }
                w.f32(*ground_drop);
                w.u8(dents.sides);
                write_parts(w, dents.parts);
            }
            Self::Carried {
                by,
                at,
                shape,
                size,
                color,
                lights_m,
            } => {
                w.u8(4);
                w.varint(by.0);
                at.write(w);
                shape.write(w);
                for v in size.to_array().into_iter().chain(*color) {
                    w.f32(v);
                }
                w.f32(*lights_m);
            }
            Self::Chessmen { squares, last } => {
                w.u8(5);
                for byte in squares.iter().chain(last) {
                    w.u8(*byte);
                }
            }
            Self::Screen { size, cells } => {
                w.u8(6);
                w.f32(size[0]);
                w.f32(size[1]);
                for byte in cells {
                    w.u8(*byte);
                }
            }
            Self::Machine {
                kind,
                color,
                joints,
            } => {
                w.u8(7);
                w.u8(kind.number());
                for v in color {
                    w.f32(*v);
                }
                for joint in joints.0 {
                    for byte in joint.to_le_bytes() {
                        w.u8(byte);
                    }
                }
            }
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        match r.u8()? {
            0 => Ok(Self::Hidden),
            1 => {
                let shape = PrimitiveShape::read(r)?;
                let size = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
                let color = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
                Ok(Self::Primitive { shape, size, color })
            }
            2 => Ok(Self::Model {
                asset: r.string()?.to_owned(),
            }),
            3 => {
                let code = r.u8()?;
                let kind = *StandIn::ALL
                    .get(usize::from(code))
                    .ok_or(WireError::UnknownTag(code))?;
                let size = Vec3::new(r.f32()?, r.f32()?, r.f32()?);
                let color = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
                Ok(Self::Figure {
                    kind,
                    size,
                    color,
                    ground_drop: r.f32()?,
                    dents: Dents {
                        sides: r.u8()?,
                        // What cannot be is drawn whole.
                        parts: read_parts(r)?.unwrap_or_default(),
                    },
                })
            }
            4 => {
                let by = NetId(r.varint()?);
                let at = CarriedAt::read(r)?;
                Ok(Self::Carried {
                    by,
                    at,
                    shape: PrimitiveShape::read(r)?,
                    size: Vec3::new(r.f32()?, r.f32()?, r.f32()?),
                    color: [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
                    lights_m: r.f32()?,
                })
            }
            5 => {
                let mut squares = [0; 32];
                for byte in &mut squares {
                    *byte = r.u8()?;
                }
                Ok(Self::Chessmen {
                    squares,
                    last: [r.u8()?, r.u8()?],
                })
            }
            6 => {
                let size = [r.f32()?, r.f32()?];
                let mut cells = [0; SCREEN_BYTES];
                for byte in &mut cells {
                    *byte = r.u8()?;
                }
                Ok(Self::Screen { size, cells })
            }
            7 => {
                let code = r.u8()?;
                let kind = MachineKind::from_number(code).ok_or(WireError::UnknownTag(code))?;
                let color = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
                let mut joints = ToldJoints::default();
                for joint in &mut joints.0 {
                    *joint = i16::from_le_bytes([r.u8()?, r.u8()?]);
                }
                Ok(Self::Machine {
                    kind,
                    color,
                    joints,
                })
            }
            other => Err(WireError::UnknownTag(other)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dents_are_worst_where_the_blows_were_and_round_trip() {
        assert_eq!(Dents::of(0.0, [1.0; 4]), Dents::NONE);
        assert_eq!(Dents::of(1.0, [0.0; 4]).sides(), [3, 0, 0, 0]);
        let dents = Dents::of(0.8, [0.1, 0.0, 0.5, 0.25]);
        assert_eq!(dents.sides(), [1, 0, 3, 2]);
        let parts = Parts::WHOLE
            .with(0, Held::Off)
            .with(4, Held::Loose)
            .with(11, Held::Off);
        let dents = dents.with_parts(parts);
        assert_eq!((dents.part(), dents.of_part(4).part()), (Some(0), Some(4)));
        let car = Appearance::Figure {
            kind: StandIn::Car,
            size: Vec3::new(1.8, 1.45, 4.4),
            color: [0.5, 0.1, 0.1, 1.0],
            ground_drop: 0.5,
            dents,
        };
        let mut w = ByteWriter::new();
        car.write(&mut w);
        let bytes = w.into_bytes();
        assert_eq!(Appearance::read(&mut ByteReader::new(&bytes)), Ok(car));
    }

    #[test]
    fn how_an_aeroplane_is_rigged_goes_beside_its_parts() {
        for byte in 0..16 {
            let rigged = Rigged::from_byte(byte);
            let parts = Parts::WHOLE.with(3, Held::Off);
            let dents = Dents::NONE.with_parts(parts).with_rigged(rigged);
            assert_eq!((dents.rigged(), dents.parts()), (rigged, parts));
            assert!(rigged.flaps <= 2);
        }
    }

    #[test]
    fn every_vehicle_that_comes_apart_has_a_figure_for_its_parts() {
        let mut seen = 0;
        for kind in StandIn::ALL.iter().copied() {
            if let Some(build) = kind.build() {
                assert_eq!(StandIn::part_of(build).came_off(), Some(build));
                assert_eq!(kind.came_off(), None);
                seen += 1;
            }
        }
        assert_eq!(seen, 13);
    }

    #[test]
    fn chessmen_round_trip() {
        let mut squares = [0; 32];
        squares[0] = 0x24;
        squares[31] = 0xa8;
        let men = Appearance::Chessmen {
            squares,
            last: [12, 28],
        };
        let mut w = ByteWriter::new();
        men.write(&mut w);
        let bytes = w.into_bytes();
        assert_eq!(Appearance::read(&mut ByteReader::new(&bytes)), Ok(men));
        assert!(Appearance::read(&mut ByteReader::new(&bytes[..34])).is_err());
    }

    #[test]
    fn a_machine_round_trips_with_its_joints() {
        for kind in MachineKind::ALL {
            let mut machine = ow_vehicles::Machine::at_rest(kind, 0.0, 30.0);
            machine.joints[0] = -2.0;
            let look = Appearance::Machine {
                kind,
                color: [0.9, 0.6, 0.0, 1.0],
                joints: machine.told(true),
            };
            let mut w = ByteWriter::new();
            look.write(&mut w);
            let bytes = w.into_bytes();
            assert_eq!(Appearance::read(&mut ByteReader::new(&bytes)), Ok(look));
        }
        let unknown = [7, 99, 0, 0];
        assert!(Appearance::read(&mut ByteReader::new(&unknown)).is_err());
    }

    #[test]
    fn a_screen_round_trips() {
        let mut cells = [0; SCREEN_BYTES];
        cells[0] = 0x71;
        cells[139] = 0x07;
        let screen = Appearance::Screen {
            size: [0.56, 0.392],
            cells,
        };
        let mut w = ByteWriter::new();
        screen.write(&mut w);
        let bytes = w.into_bytes();
        assert_eq!(Appearance::read(&mut ByteReader::new(&bytes)), Ok(screen));
        assert!(Appearance::read(&mut ByteReader::new(&bytes[..60])).is_err());
    }

    #[test]
    fn what_is_carried_round_trips_wherever_it_is() {
        let hole = OnHull::new(Vec3::new(-0.9, 0.25, 1.5), Vec3::new(-1.0, 0.1, 0.0));
        assert!(hole.at_m().distance(Vec3::new(-0.9, 0.25, 1.5)) < 0.001);
        assert!(hole.out().x < -0.98);
        for at in CarriedAt::ALL.into_iter().chain([CarriedAt::Hull(hole)]) {
            let models = Prop::ALL.iter().map(|prop| PrimitiveShape::Prop(*prop));
            let pieces = Broken::ALL
                .iter()
                .map(|broken| PrimitiveShape::Broken(*broken));
            for shape in PrimitiveShape::ALL.into_iter().chain(models).chain(pieces) {
                let carried = Appearance::Carried {
                    by: NetId(700),
                    at,
                    shape,
                    size: Vec3::new(0.05, 0.06, 0.8),
                    color: [0.6, 0.4, 0.2, 1.0],
                    lights_m: 40.0,
                };
                let mut w = ByteWriter::new();
                carried.write(&mut w);
                let bytes = w.into_bytes();
                let mut r = ByteReader::new(&bytes);
                assert_eq!(Appearance::read(&mut r), Ok(carried));
                assert!(r.is_finished());
                assert!(Appearance::read(&mut ByteReader::new(&bytes[..9])).is_err());
            }
        }
    }
}
