//! What a player sends to the server and what the server tells that player.

use crate::{AttemptStatus, Guise, NetId, Offered, read_horizon, write_horizon};
use ow_assembly::{PartyChange, WheelParties, WheelState};
use ow_ecology::Growth;
use ow_math::{Quat, Vec3};
use ow_terrain::Ground;
use ow_weather::{LandWind, LowCloud, MOST_SPOUTS, Spout, Weather, WeatherKind};
use ow_wire::{ByteReader, ByteWriter, WireError};

const INPUT_MAGIC: [u8; 4] = *b"OWPI";
const STATUS_MAGIC: [u8; 4] = *b"OWPS";
const SNAPSHOT_MAGIC: [u8; 4] = *b"OWSN";
/// Which of a weather's numbers are 0 on most days: the rain, how wet the
/// ground is, the lightning, the low cloud off the sea and what the land does to the wind.
const MOSTLY_ZERO_IN_WEATHER: [usize; 10] = [1, 8, 9, 11, 12, 13, 14, 15, 16, 17];
/// The version written after the magic of both messages.
pub const PLAY_FORMAT_VERSION: u32 = 130;
/// The longest text a status carries, in bytes; longer text is refused.
const MAX_TEXT_BYTES: usize = 512;
/// How many steps the share of the houses that are dressed up is sent in.
const DRESSED_STEPS: f32 = 63.0;
/// The line of a player's phone that leads to its camera. The camera and its pictures are the
/// client's own, which opens them when this line is chosen.
pub const PHONE_CAMERA_LINE: &str = "9 Camera, pictures and films";
/// The most lines a status's panel carries; more are refused.
pub const MAX_PANEL_LINES: usize = 12;
/// The most big wheels a status tells of.
pub const MAX_WHEELS: usize = 8;
/// In how many steps a second it is told how long ago a car of a wheel stopped for townspeople.
const CHANGE_STEPS_A_S: f32 = 20.0;

/// The most turn signals a status tells of.
pub const MAX_SIGNALS: usize = 16;

/// What is in a player's hand to be thrown or fired, as it goes off.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Throws {
    /// How fast it goes off, in metres per second.
    pub speed_m_s: f32,
    /// How strongly the air holds it back: half its drag coefficient times its area over
    /// its mass, in square metres per kilogram.
    pub holds_m2_kg: f32,
    /// How far above the player's feet it goes off, in metres.
    pub from_m: f32,
}

/// A view from near at hand that the camera has while the player plays at a stall or a machine.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CloseUp {
    /// From the player's feet to the eye, along the Earth-centred axes, in metres.
    pub to_eye_m: Vec3,
    /// The compass direction it looks, in radians.
    pub heading_rad: f32,
    /// How far up it looks, in radians.
    pub pitch_rad: f32,
    /// Whether the player looks about from there and takes aim by it. The directions are then
    /// only where they begin.
    pub aims: bool,
}

/// The panel that a player with lumber in the hand is about to put up, or to take down.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Planned {
    /// From the player's feet to its middle, along the Earth-centred axes, in metres.
    pub to_middle_m: Vec3,
    /// How it is turned in those axes.
    pub turned: Quat,
    /// How large it is before it is turned, in metres.
    pub size_m: Vec3,
    /// What the strike control would do.
    pub would: PlannedAs,
}

/// What comes of a panel that somebody plans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlannedAs {
    /// Nothing: it does not go there.
    #[default]
    Refused,
    /// It goes up.
    PutUp,
    /// It stands there, and comes down.
    TakenDown,
}

impl PlannedAs {
    /// Each of them, in the order of their numbers.
    const ALL: [Self; 3] = [Self::Refused, Self::PutUp, Self::TakenDown];
}

impl Planned {
    fn write(&self, w: &mut ByteWriter) {
        let turned = self.turned;
        let numbers = self.to_middle_m.to_array().into_iter();
        let numbers = numbers.chain([turned.x, turned.y, turned.z, turned.w]);
        for number in numbers.chain(self.size_m.to_array()) {
            w.f32(number);
        }
        w.u8(self.would as u8);
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let mut numbers = [0.0_f32; 10];
        for number in &mut numbers {
            *number = r.f32()?;
        }
        let [x, y, z, a, b, c, d, wide, high, long] = numbers;
        Ok(Self {
            to_middle_m: Vec3::new(x, y, z),
            turned: Quat::from_xyzw(a, b, c, d),
            size_m: Vec3::new(wide, high, long),
            would: PlannedAs::ALL
                .get(usize::from(r.u8()?))
                .copied()
                .unwrap_or_default(),
        })
    }
}

/// A vehicle that signals that it is about to turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Signal {
    /// The vehicle.
    pub id: NetId,
    /// Whether it turns right, and not left.
    pub to_right: bool,
}

/// The kinds of message that cross between a client and the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MessageKind {
    /// A [`crate::Snapshot`] of the world.
    Snapshot,
    /// A [`PlayerInput`].
    Input,
    /// A [`PlayerStatus`].
    Status,
    /// An [`ow_destruction::DamageBook`]: everything that is not as built.
    Damage,
    /// An [`ow_destruction::DamageChanges`]: what of it has changed since.
    DamageChanges,
    /// An [`crate::Update`]: what one client is told of the world.
    Update,
    /// A [`crate::Hello`].
    Hello,
    /// A [`crate::Welcome`].
    Welcome,
    /// A [`crate::Refusal`].
    Refusal,
    /// A [`crate::Chat`].
    Chat,
    /// A [`crate::Roster`].
    Roster,
    /// A [`crate::Handover`], from one server to another.
    Handover,
    /// A [`crate::MoveTo`].
    MoveTo,
    /// A [`crate::Across`], from one server to another.
    Across,
    /// A [`crate::Ask`].
    Ask,
    /// A [`crate::About`].
    About,
    /// A [`crate::Speech`].
    Speech,
    /// A [`crate::SpeechAcross`], from one server to another.
    SpeechAcross,
    /// An [`ow_sound::Noises`]: what was heard just now.
    Noises,
    /// A [`crate::GroupNews`].
    Group,
    /// A [`crate::GroupAsk`].
    GroupAsk,
    /// A [`crate::ChallengeAsk`].
    ChallengeAsk,
    /// A [`crate::ChallengeNews`].
    ChallengeNews,
    /// A [`crate::Modded`]: the mods of the server's world.
    Modded,
    /// A [`crate::ModAsk`].
    ModAsk,
    /// A [`crate::PlaceAsk`].
    PlaceAsk,
    /// A [`crate::GuiseAsk`].
    GuiseAsk,
    /// A [`crate::WorldLaws`]: rules asked for or told of while playing.
    Laws,
    /// A [`crate::ShopLets`]: who has the shops today.
    Lets,
    /// A [`crate::BridgesDown`]: which parts of bridges are down.
    Bridges,
    /// A [`crate::SupplyNews`]: which quarters are without power or water.
    Supply,
    /// A [`crate::LineReport`]: what a client has heard of late.
    LineReport,
    /// A [`crate::Growing`]: which trees are young, and which the map does not have.
    Growing,
    /// A [`crate::Inspection`]: looking at things, and the lines of the console.
    Inspect,
}

/// Tells which kind of message some bytes hold from how they begin.
pub fn message_kind(bytes: &[u8]) -> Option<MessageKind> {
    match bytes.get(..4)? {
        magic if magic == SNAPSHOT_MAGIC => Some(MessageKind::Snapshot),
        magic if magic == INPUT_MAGIC => Some(MessageKind::Input),
        magic if magic == STATUS_MAGIC => Some(MessageKind::Status),
        magic if magic == ow_destruction::DAMAGE_MAGIC => Some(MessageKind::Damage),
        magic if magic == ow_destruction::DAMAGE_CHANGES_MAGIC => Some(MessageKind::DamageChanges),
        magic if magic == crate::UPDATE_MAGIC => Some(MessageKind::Update),
        magic if magic == crate::HELLO_MAGIC => Some(MessageKind::Hello),
        magic if magic == crate::WELCOME_MAGIC => Some(MessageKind::Welcome),
        magic if magic == crate::REFUSAL_MAGIC => Some(MessageKind::Refusal),
        magic if magic == crate::CHAT_MAGIC => Some(MessageKind::Chat),
        magic if magic == crate::ROSTER_MAGIC => Some(MessageKind::Roster),
        magic if magic == crate::HANDOVER_MAGIC => Some(MessageKind::Handover),
        magic if magic == crate::MOVE_TO_MAGIC => Some(MessageKind::MoveTo),
        magic if magic == crate::ACROSS_MAGIC => Some(MessageKind::Across),
        magic if magic == crate::ASK_MAGIC => Some(MessageKind::Ask),
        magic if magic == crate::ABOUT_MAGIC => Some(MessageKind::About),
        magic if magic == crate::SPEECH_MAGIC => Some(MessageKind::Speech),
        magic if magic == crate::SPEECH_ACROSS_MAGIC => Some(MessageKind::SpeechAcross),
        magic if magic == ow_sound::NOISES_MAGIC => Some(MessageKind::Noises),
        magic if magic == crate::GROUP_MAGIC => Some(MessageKind::Group),
        magic if magic == crate::GROUP_ASK_MAGIC => Some(MessageKind::GroupAsk),
        magic if magic == crate::CHALLENGE_ASK_MAGIC => Some(MessageKind::ChallengeAsk),
        magic if magic == crate::CHALLENGE_NEWS_MAGIC => Some(MessageKind::ChallengeNews),
        magic if magic == crate::MODDED_MAGIC => Some(MessageKind::Modded),
        magic if magic == crate::MOD_ASK_MAGIC => Some(MessageKind::ModAsk),
        magic if magic == crate::PLACE_ASK_MAGIC => Some(MessageKind::PlaceAsk),
        magic if magic == crate::GUISE_ASK_MAGIC => Some(MessageKind::GuiseAsk),
        magic if magic == crate::LAWS_MAGIC => Some(MessageKind::Laws),
        magic if magic == crate::LETS_MAGIC => Some(MessageKind::Lets),
        magic if magic == crate::BRIDGES_MAGIC => Some(MessageKind::Bridges),
        magic if magic == crate::SUPPLY_MAGIC => Some(MessageKind::Supply),
        magic if magic == crate::LINE_REPORT_MAGIC => Some(MessageKind::LineReport),
        magic if magic == crate::GROWING_MAGIC => Some(MessageKind::Growing),
        magic if magic == crate::INSPECT_MAGIC => Some(MessageKind::Inspect),
        _ => None,
    }
}

/// What a player's controls ask for, sent every frame.
///
/// The same message serves on foot and in every vehicle: forward and back
/// become the accelerator and brake, right and left the steering, jump the
/// handbrake. In the air, jump and crouch pull the nose up and push it down.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlayerInput {
    /// Counts up with every message, so the server can drop late ones.
    pub sequence: u32,
    /// Forward (positive) or back, -1 to 1.
    pub forward: f32,
    /// Right (positive) or left, -1 to 1.
    pub right: f32,
    /// The compass direction the camera looks, in radians clockwise from north.
    pub heading_rad: f32,
    /// How far the camera has turned since the last message, in radians.
    pub looked_rad: f32,
    /// Sprint.
    pub sprint: bool,
    /// Jump, or the handbrake in a vehicle, or up in water and in the air.
    pub jump: bool,
    /// Crouch: down in water and in the air.
    pub crouch: bool,
    /// How far the camera looks above the horizon, in radians.
    pub pitch_rad: f32,
    /// How many times the use control has been pressed since the session
    /// began. The server acts when the count goes up.
    pub use_presses: u32,
    /// How many times the gear control has been pressed: it opens the
    /// wingsuit, then the parachute, and starts and stops the jetpack.
    pub gear_presses: u32,
    /// How many times the grappling hook has been fired or let go.
    pub grapple_presses: u32,
    /// The line last chosen from the panel the status shows, 1 to 9, or 0
    /// to close it.
    pub choice: u8,
    /// How many times a line has been chosen. The server acts on `choice`
    /// when the count goes up.
    pub choice_presses: u32,
    /// How many times the belongings control has been pressed: it opens
    /// and closes the list of what the player carries.
    pub bag_presses: u32,
    /// How many times the wheel of what can be held has been opened or put away since the
    /// session began.
    pub wheel_presses: u32,
    /// How many times the push control has been pressed: on foot, it
    /// pushes whoever stands just in front.
    pub push_presses: u32,
    /// How many times the phone has been taken out or put away since the session
    /// began.
    pub phone_presses: u32,
    /// How many times the strike control has been pressed: on foot, each
    /// strikes whoever stands just in front; at the legs when crouching.
    pub strike_presses: u32,
    /// How many pictures the player has taken with their phone of what is before them.
    pub picture_presses: u32,
    /// How much such a picture shows from top to bottom, in radians: a long lens shows less.
    pub lens_rad: f32,
    /// Hold a guard up against blows.
    pub guard: bool,
    /// Fly an aeroplane with the stick alone, without the steady hand that keeps it in trim.
    pub flies_by_hand: bool,
    /// The server's tick that the player was shown the others at when
    /// this was sent, so that the server can judge by what they saw. 0
    /// when nothing has been shown, or nothing is held back.
    pub seen_tick: u64,
}

impl PlayerInput {
    /// These controls let go of: nothing is held, and whoever or whatever they move
    /// comes to rest by itself. What was pressed stays counted.
    pub fn let_go(self) -> Self {
        Self {
            forward: 0.0,
            right: 0.0,
            looked_rad: 0.0,
            sprint: false,
            jump: false,
            ..self
        }
    }

    /// Encodes the input to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in INPUT_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(PLAY_FORMAT_VERSION));
        w.varint(u64::from(self.sequence));
        w.f32(self.forward);
        w.f32(self.right);
        w.f32(self.heading_rad);
        w.f32(self.looked_rad);
        w.u8(u8::from(self.sprint)
            | u8::from(self.jump) << 1
            | u8::from(self.crouch) << 2
            | u8::from(self.guard) << 3
            | u8::from(self.flies_by_hand) << 4);
        w.f32(self.pitch_rad);
        w.varint(u64::from(self.use_presses));
        w.varint(u64::from(self.gear_presses));
        w.varint(u64::from(self.grapple_presses));
        w.u8(self.choice);
        w.varint(u64::from(self.choice_presses));
        w.varint(u64::from(self.bag_presses));
        w.varint(u64::from(self.wheel_presses));
        w.varint(u64::from(self.push_presses));
        w.varint(u64::from(self.phone_presses));
        w.varint(u64::from(self.strike_presses));
        w.varint(u64::from(self.picture_presses));
        w.f32(self.lens_rad);
        w.varint(self.seen_tick);
        w.into_bytes()
    }

    /// Decodes an input. Values out of range are pulled into range and
    /// anything that is not a number becomes zero, since the sender is not
    /// trusted.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        read_header(&mut r, INPUT_MAGIC)?;
        let sequence = r.varint()?.min(u64::from(u32::MAX)) as u32;
        let axis = |v: f32| {
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let angle = |v: f32| if v.is_finite() { v } else { 0.0 };
        let forward = axis(r.f32()?);
        let right = axis(r.f32()?);
        let heading_rad = angle(r.f32()?);
        let looked_rad = angle(r.f32()?);
        let flags = r.u8()?;
        let pitch_rad = angle(r.f32()?).clamp(-1.57, 1.57);
        let mut presses =
            || -> Result<u32, WireError> { Ok(r.varint()?.min(u64::from(u32::MAX)) as u32) };
        let use_presses = presses()?;
        let gear_presses = presses()?;
        let grapple_presses = presses()?;
        let choice = r.u8()?.min(9);
        let mut presses =
            || -> Result<u32, WireError> { Ok(r.varint()?.min(u64::from(u32::MAX)) as u32) };
        let choice_presses = presses()?;
        let bag_presses = presses()?;
        let wheel_presses = presses()?;
        let push_presses = presses()?;
        let phone_presses = presses()?;
        let strike_presses = presses()?;
        let picture_presses = presses()?;
        let lens_rad = angle(r.f32()?).clamp(0.0, std::f32::consts::PI);
        Ok(Self {
            sequence,
            forward,
            right,
            heading_rad,
            looked_rad,
            sprint: flags & 1 != 0,
            jump: flags & 2 != 0,
            crouch: flags & 4 != 0,
            pitch_rad,
            use_presses,
            gear_presses,
            grapple_presses,
            choice,
            choice_presses,
            bag_presses,
            wheel_presses,
            push_presses,
            phone_presses,
            strike_presses,
            picture_presses,
            lens_rad,
            guard: flags & 8 != 0,
            flies_by_hand: flags & 16 != 0,
            seen_tick: r.varint()?,
        })
    }
}

/// What a player is doing, as the server sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlayerActivity {
    /// Waiting for the world under the player to arrive.
    #[default]
    Waiting,
    /// On foot.
    OnFoot,
    /// In the air.
    Falling,
    /// Afloat.
    Swimming,
    /// At the controls of a car.
    Driving,
    /// Under water.
    Diving,
    /// Falling far enough to steer the fall.
    Freefall,
    /// Gliding in a wingsuit.
    Wingsuit,
    /// Under an open parachute.
    Parachute,
    /// Flying a jetpack.
    Jetpack,
    /// Hanging on a grappling line.
    Swinging,
    /// At the controls of an aeroplane.
    Flying,
    /// At the helm of a boat.
    Boating,
    /// Riding a motorcycle.
    Riding,
    /// Knocked down, and lying or getting up.
    Down,
    /// At the controls of a submersible.
    Submerged,
    /// Riding a breaking wave on a board.
    Surfing,
    /// Riding in a car of a big wheel.
    OnWheel,
    /// Riding a bus.
    OnBus,
    /// Riding a train of a roller coaster.
    OnTrain,
    /// Riding a horse of a carousel.
    OnCarousel,
    /// Flying a helicopter.
    Helicopter,
    /// Sailing a dinghy.
    Sailing,
    /// Riding a jet ski.
    JetSkiing,
    /// Climbing up an edge, or going over something low.
    Climbing,
    /// Riding a lift.
    OnLift,
    /// Standing on a paddleboard.
    Paddling,
    /// Standing on a windsurfing board.
    Windsurfing,
    /// Swinging along a row of rings by hand.
    OnRings,
    /// Riding along in what another player drives, steers or flies.
    Passenger,
    /// Sitting in a kayak.
    Kayaking,
    /// With a rescue crew: on its line, in its boat or in tow.
    Rescued,
    /// Asleep in a bed.
    Sleeping,
    /// In the cab of a train or a tram, driving it.
    DrivingTrain,
    /// Playing a game at a stall or a machine.
    AtGame,
    /// On the seat of a swing.
    OnSwing,
    /// On the way down a slide.
    OnSlide,
    /// On one end of a seesaw.
    OnSeesaw,
    /// Sitting on a branch in the crown of a tree.
    InTree,
    /// In a storm drain under a street, or on the rungs down to it.
    InDrain,
    /// In a sewer under a street, or on the rungs down to it.
    InSewer,
    /// On a mat among others who exercise or do yoga.
    Exercising,
    /// Hand over hand along the bars of a playground.
    OnBars,
    /// On top of the climbing dome of a playground.
    OnDome,
    /// At the controls of a working machine: a forklift, a digger or a crane.
    Operating,
    /// On a diving board, or in the air before it.
    OnBoard,
}

impl PlayerActivity {
    /// Every activity, in the order of their codes on the wire.
    pub const ALL: &'static [Self] = &[
        Self::Waiting,
        Self::OnFoot,
        Self::Falling,
        Self::Swimming,
        Self::Driving,
        Self::Diving,
        Self::Freefall,
        Self::Wingsuit,
        Self::Parachute,
        Self::Jetpack,
        Self::Swinging,
        Self::Flying,
        Self::Boating,
        Self::Riding,
        Self::Down,
        Self::Submerged,
        Self::Surfing,
        Self::OnWheel,
        Self::OnBus,
        Self::OnTrain,
        Self::OnCarousel,
        Self::Helicopter,
        Self::Sailing,
        Self::JetSkiing,
        Self::Climbing,
        Self::OnLift,
        Self::Paddling,
        Self::Windsurfing,
        Self::OnRings,
        Self::Passenger,
        Self::Kayaking,
        Self::Rescued,
        Self::Sleeping,
        Self::DrivingTrain,
        Self::AtGame,
        Self::OnSwing,
        Self::OnSlide,
        Self::OnSeesaw,
        Self::InTree,
        Self::InDrain,
        Self::InSewer,
        Self::Exercising,
        Self::OnBars,
        Self::OnDome,
        Self::Operating,
        Self::OnBoard,
    ];

    /// The activity's code on the wire.
    pub fn number(self) -> u8 {
        Self::ALL
            .iter()
            .position(|activity| *activity == self)
            .unwrap_or(0) as u8
    }

    /// The activity with a code, if there is one.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// A few plain words for the activity, such as "on foot".
    pub fn words(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Climbing => "climbing",
            Self::OnFoot => "on foot",
            Self::Falling => "falling",
            Self::Swimming => "swimming",
            Self::Driving => "driving",
            Self::Diving => "diving",
            Self::Freefall => "in freefall",
            Self::Wingsuit => "gliding",
            Self::Parachute => "under a parachute",
            Self::Jetpack => "on a jetpack",
            Self::Swinging => "swinging",
            Self::Flying => "flying",
            Self::Boating => "boating",
            Self::Riding => "riding",
            Self::Down => "knocked down",
            Self::Submerged => "in a submersible",
            Self::Surfing => "surfing",
            Self::OnWheel => "riding the big wheel",
            Self::OnBus => "riding a bus",
            Self::OnTrain => "on a fairground ride",
            Self::OnCarousel => "riding the carousel",
            Self::Helicopter => "flying a helicopter",
            Self::Sailing => "sailing",
            Self::JetSkiing => "on a jet ski",
            Self::OnLift => "riding a lift",
            Self::Paddling => "on a paddleboard",
            Self::Windsurfing => "windsurfing",
            Self::OnRings => "on the rings",
            Self::Passenger => "riding along",
            Self::Kayaking => "in a kayak",
            Self::Rescued => "being rescued",
            Self::Sleeping => "asleep",
            Self::DrivingTrain => "driving a train",
            Self::AtGame => "playing a game",
            Self::OnSwing => "on a swing",
            Self::OnSlide => "on a slide",
            Self::OnSeesaw => "on a seesaw",
            Self::InTree => "up a tree",
            Self::InDrain => "in a storm drain",
            Self::InSewer => "in a sewer",
            Self::Exercising => "exercising",
            Self::OnBars => "on the bars",
            Self::OnDome => "on the climbing dome",
            Self::Operating => "working a machine",
            Self::OnBoard => "on a diving board",
        }
    }

    /// True in a vehicle of any kind.
    pub fn in_vehicle(self) -> bool {
        matches!(
            self,
            Self::Driving
                | Self::Flying
                | Self::Helicopter
                | Self::Sailing
                | Self::JetSkiing
                | Self::Paddling
                | Self::Windsurfing
                | Self::Kayaking
                | Self::Boating
                | Self::Riding
                | Self::Operating
                | Self::Submerged
                | Self::OnBus
                | Self::DrivingTrain
                | Self::OnLift
                | Self::OnTrain
                | Self::OnCarousel
                | Self::Passenger
                | Self::Rescued
        )
    }

    /// Whether the player is under a street, in a storm drain or a sewer.
    pub fn is_under_street(self) -> bool {
        matches!(self, Self::InDrain | Self::InSewer)
    }

    /// True when the player is off the ground and out of the water by more
    /// than a jump.
    pub fn airborne(self) -> bool {
        matches!(
            self,
            Self::Freefall | Self::Wingsuit | Self::Parachute | Self::Jetpack | Self::Swinging
        )
    }
}

/// What the police make of a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Police {
    /// Nothing.
    #[default]
    Calm,
    /// Somebody has called them: more of the same and they come.
    Warned,
    /// They look for the player.
    Sought {
        /// How many officers are wanted for it, 1 to 3.
        wanted: u8,
        /// Whether one of them, or their helicopter, sees the player.
        is_seen: bool,
    },
}

impl Police {
    /// The most officers wanted for one player.
    pub const MOST_WANTED: u8 = 3;

    fn to_byte(self) -> u8 {
        match self {
            Self::Calm => 0,
            Self::Warned => 1,
            Self::Sought { wanted, is_seen } => {
                wanted.clamp(1, Self::MOST_WANTED) << 1 | u8::from(is_seen)
            }
        }
    }

    fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Calm),
            1 => Some(Self::Warned),
            2..=7 => Some(Self::Sought {
                wanted: byte >> 1,
                is_seen: byte & 1 != 0,
            }),
            _ => None,
        }
    }
}

/// What the server tells one player about themselves, every tick.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlayerStatus {
    /// The server tick this describes.
    pub tick: u64,
    /// The entity the player's camera follows: their body, or their vehicle.
    pub follow: Option<NetId>,
    /// What the player is doing.
    pub activity: PlayerActivity,
    /// Speed over the ground in metres per second.
    pub speed_m_s: f32,
    /// Health left, 0 to 1.
    pub health: f32,
    /// Stamina left, 0 to 1.
    pub stamina: f32,
    /// The gear engaged when driving: -1 reverse, otherwise 1 upward.
    pub gear: i8,
    /// Engine speed when driving, in turns per minute.
    pub engine_rpm: f32,
    /// Height above the ground or the sea under the player, in metres.
    pub above_m: f32,
    /// Speed upward in metres per second; negative going down.
    pub climb_m_s: f32,
    /// Fuel left in whatever is being flown or driven, 0 to 1; negative when there
    /// is nothing with a tank.
    pub fuel: f32,
    /// How much of its strength the car being driven has lost to
    /// crashes, 0 for none to 1 for a wreck.
    pub vehicle_damage: f32,
    /// What is under the wheels of the car being driven; paved for whoever drives
    /// none.
    pub ground: Ground,
    /// Breath left, 0 to 1.
    pub air: f32,
    /// How far the body is from too cold, at -1 and below, to overheated, at 1
    /// and above; 0 at ease.
    pub warmth: f32,
    /// Footsteps since the session began, for sound.
    pub footsteps: u32,
    /// Landings since the session began, for sound.
    pub landings: u32,
    /// Splashes since the session began, for sound.
    pub splashes: u32,
    /// Something the player can do right now, such as "Press E to drive".
    pub prompt: String,
    /// The name of the scenario being played.
    pub scenario_title: String,
    /// What the scenario asks for now; empty in free play or when done.
    pub scenario_text: String,
    /// How far through the scenario's current step the player is, 0 to 1.
    pub scenario_progress: f32,
    /// The step in progress counted from 1, and the number of steps; both 0
    /// in free play.
    pub scenario_step: (u16, u16),
    /// The money the player has, in cents.
    pub money_cents: i64,
    /// A list the player can choose from by number, such as a shop's
    /// shelves or what someone is saying: a heading, then the lines. Empty
    /// when nothing is open.
    pub panel: Vec<String>,
    /// The moment in the world, as seconds since 1 January 1970 at 00:00
    /// UTC. The sun, the shops' hours and the weather all follow it.
    pub world_seconds: f64,
    /// How fast the ground is moving in an earthquake, in metres per
    /// second; zero when it is still.
    pub shaking_m_s: f32,
    /// The weather where the player is. It travels as 32-bit numbers.
    pub weather: Weather,
    /// The sequence number of the newest controls from this player that
    /// the server had acted on when it said this, so the client knows
    /// which of its controls are still to be answered.
    pub input_sequence: u32,
    /// Where each of the world's big wheels is in its turn at `tick`, in
    /// the order the world lists them. They travel as 32-bit numbers.
    pub wheels: Vec<WheelState>,
    /// The height of the sea's waves at `tick`, trough to crest, in metres.
    pub wave_height_m: f32,
    /// How high the sea stands without its waves, in metres over the zero of
    /// the ground's heights: where the tide has it, and a storm surge or a
    /// tsunami.
    pub sea_level_m: f32,
    /// How many grunion are on the sand at the water's edge, 0 for none to 1 for
    /// a good run.
    pub grunion: f32,
    /// How brightly the sea glows where it is stirred, 0 for not at all to 1.
    pub sea_glow: f32,
    /// Whether the power is on where the player is.
    pub power_on: bool,
    /// Which rounds of the garbage trucks have their bins at the kerb, one bit for each of
    /// the five, the first round the lowest.
    pub bins_out: u8,
    /// The number of the holiday that houses are dressed up for now, 1 to 3, or 0 for none.
    pub holiday: u8,
    /// The share of the houses that are, 0 to 1.
    pub dressed_share: f32,
    /// Whether fireworks are let off now.
    pub has_fireworks: bool,
    /// Whose fireworks they are: the number of a festival, or 0 for those of a holiday. From 0
    /// to 7.
    pub fireworks_of: u8,
    /// Whether aeroplanes show figures over the sea now.
    pub has_air_show: bool,
    /// The waterspouts that are there, at most [`MOST_SPOUTS`]. They go by the seconds of play.
    pub spouts: Vec<Spout>,
    /// Whether the player looks through a telescope.
    pub looks_through: bool,
    /// The grappling line the player hangs on, if they do.
    pub line: Option<HeldLine>,
    /// How sore the player's head, chest, arms and legs are, each from 0
    /// for sound to 255.
    pub injuries: [u8; 4],
    /// What the police make of the player.
    pub police: Police,
    /// The share of their usual speed on foot that sore legs or a raised
    /// guard cost the player, 0 to 1.
    pub slowed: f32,
    /// How far the engine, the brakes and the tyres of the car they drive
    /// have been made better, in stages from 0 for as it was made.
    pub stages: [u8; 3],
    /// How the land stands, for what grows on it.
    pub growth: Growth,
    /// How many wild plants there are against what is usual, 0 to 1.
    pub plants: f32,
    /// The vehicles near the player that signal a turn, at most [`MAX_SIGNALS`].
    pub signals: Vec<Signal>,
    /// What the strike control would throw or fire now, if anything.
    pub throws: Option<Throws>,
    /// The panel that lumber in the hand would go up as, if there is any.
    pub planned: Option<Planned>,
    /// How their attempt stands, in a timed scenario.
    pub attempt: Option<AttemptStatus>,
    /// The view of the game they play, while they play one.
    pub close_up: Option<CloseUp>,
    /// How the aeroplane they fly is rigged, while they fly one.
    pub rigging: Option<FlownRigging>,
    /// The name of the player this is of, for somebody who only watches them. Empty for the
    /// player themselves.
    pub watches: String,
    /// What the use control would do something with, if the prompt is about one thing.
    pub offered: Option<Offered>,
    /// The number of the person whom the player goes on as since they died, or 0 for
    /// themselves.
    pub somebody: u64,
    /// What the player has on to see how it looks, in a shop or at a hairdresser's, and whether
    /// they have paid for it: then it is how they look from now on.
    pub fitting: Option<(Guise, bool)>,
}

/// How the aeroplane a player flies is rigged. Shares travel in steps of a 255th.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlownRigging {
    /// The notch the lever of the flaps is in: 0 for in, 1 for taking off, 2 for landing.
    pub flaps: u8,
    /// Whether the lever of the wheels is down. Wheels that do not fold always are.
    pub wheels: bool,
    /// Whether the wheels fold at all.
    pub folds: bool,
    /// How far down the flaps are, 0 to 1.
    pub flaps_out: f32,
    /// How far down the wheels are, 0 to 1.
    pub wheels_out: f32,
    /// How hard the engines run, 0 to 1.
    pub runs: f32,
}

impl FlownRigging {
    fn write(&self, w: &mut ByteWriter) {
        w.u8(1 + (self.flaps.min(2) | u8::from(self.wheels) << 2 | u8::from(self.folds) << 3));
        for share in [self.flaps_out, self.wheels_out, self.runs] {
            w.u8((share.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Option<Self>, WireError> {
        let code = r.u8()?;
        let Some(levers) = code.checked_sub(1) else {
            return Ok(None);
        };
        if levers > 15 || levers & 3 == 3 {
            return Err(WireError::UnknownTag(code));
        }
        let mut share = || Ok::<_, WireError>(f32::from(r.u8()?) / 255.0);
        Ok(Some(Self {
            flaps: levers & 3,
            wheels: levers & 4 != 0,
            folds: levers & 8 != 0,
            flaps_out: share()?,
            wheels_out: share()?,
            runs: share()?,
        }))
    }
}

/// A taut or slack line from a player to where its hook holds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HeldLine {
    /// From the player's feet to the hook, along the Earth-centred axes,
    /// in metres.
    pub to_hook_m: Vec3,
    /// How much line is out, in metres.
    pub length_m: f32,
}

/// A weather's numbers in the order they travel in.
fn weather_numbers(weather: &Weather) -> [f64; 18] {
    [
        weather.cloud_cover,
        weather.rain_mm_h,
        weather.visibility_m,
        weather.wind_east_m_s,
        weather.wind_north_m_s,
        weather.gust_m_s,
        weather.temperature_c,
        weather.humidity,
        weather.wetness,
        weather.lightning_per_min,
        weather.sea_c,
        weather.low_cloud.reach_m,
        weather.low_cloud.base_m,
        weather.low_cloud.top_m,
        weather.land.rises,
        weather.land.faster,
        weather.land.sheltered,
        weather.land.shelter_m,
    ]
}

/// Writes what a waterspout is told by.
fn write_spout(w: &mut ByteWriter, spout: &Spout) {
    w.varint(u64::from(spout.number));
    w.f64(spout.begins.0);
    w.f64(spout.begins.1);
    w.f64(spout.began_s);
    let (east, north) = spout.goes_m_s;
    for number in [spout.lasts_s, east, north, spout.radius_m, spout.tall_m] {
        w.f32(number as f32);
    }
    // How long after it began it came ashore.
    let landed_s = spout.landed_s.map_or(-1.0, |at_s| at_s - spout.began_s);
    w.f32(landed_s as f32);
}

/// Reads what [`write_spout`] wrote.
fn read_spout(r: &mut ByteReader<'_>) -> Result<Spout, WireError> {
    let number = r.varint()?.min(u64::from(u32::MAX)) as u32;
    let mut exact = || match r.f64()? {
        number if number.is_finite() => Ok(number),
        _ => Err(WireError::WrongMagic),
    };
    let (latitude_rad, longitude_rad, began_s) = (exact()?, exact()?, exact()?);
    let mut next = || match r.f32()? {
        number if number.is_finite() => Ok(f64::from(number)),
        _ => Err(WireError::WrongMagic),
    };
    let lasts_s = next()?;
    let goes_m_s = (next()?, next()?);
    let (radius_m, tall_m, after_s) = (next()?, next()?, next()?);
    Ok(Spout {
        number,
        begins: (latitude_rad, longitude_rad),
        began_s,
        lasts_s,
        goes_m_s,
        radius_m: radius_m.clamp(1.0, 200.0),
        tall_m: tall_m.clamp(10.0, 3_000.0),
        landed_s: (after_s >= 0.0).then_some(began_s + after_s),
    })
}

fn read_header(r: &mut ByteReader<'_>, magic: [u8; 4]) -> Result<(), WireError> {
    for expected in magic {
        if r.u8()? != expected {
            return Err(WireError::WrongMagic);
        }
    }
    let version = r.varint()?;
    if version != u64::from(PLAY_FORMAT_VERSION) {
        return Err(WireError::UnsupportedVersion(
            version.min(u64::from(u32::MAX)) as u32,
        ));
    }
    Ok(())
}

fn text(r: &mut ByteReader<'_>) -> Result<String, WireError> {
    let text = r.string()?;
    if text.len() > MAX_TEXT_BYTES {
        return Err(WireError::BlockTooLarge(text.len() as u64));
    }
    Ok(text.to_owned())
}

impl PlayerStatus {
    /// Encodes the status to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in STATUS_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(PLAY_FORMAT_VERSION));
        w.varint(self.tick);
        w.varint(self.follow.map_or(0, |id| id.0.saturating_add(1)));
        w.u8(PlayerActivity::ALL
            .iter()
            .position(|activity| *activity == self.activity)
            .unwrap_or(0) as u8);
        w.f32(self.speed_m_s);
        w.short_f32(self.health);
        w.short_f32(self.stamina);
        w.signed_varint(i64::from(self.gear));
        w.short_f32(self.engine_rpm);
        w.short_f32(self.above_m);
        w.short_f32(self.climb_m_s);
        w.short_f32(self.fuel);
        w.short_f32(self.vehicle_damage);
        w.u8(self.ground.number());
        w.short_f32(self.air);
        w.short_f32(self.warmth);
        w.varint(u64::from(self.footsteps));
        w.varint(u64::from(self.landings));
        w.varint(u64::from(self.splashes));
        w.string(&self.prompt);
        w.string(&self.scenario_title);
        w.string(&self.scenario_text);
        w.short_f32(self.scenario_progress);
        w.varint(u64::from(self.scenario_step.0));
        w.varint(u64::from(self.scenario_step.1));
        w.signed_varint(self.money_cents);
        let lines = self.panel.len().min(MAX_PANEL_LINES);
        w.varint(lines as u64);
        for line in &self.panel[..lines] {
            w.string(line);
        }
        w.f64(self.world_seconds);
        w.short_f32(self.shaking_m_s);
        w.u8(self.weather.kind.number());
        for (index, value) in weather_numbers(&self.weather).into_iter().enumerate() {
            if MOSTLY_ZERO_IN_WEATHER.contains(&index) {
                w.short_f32(value as f32);
            } else {
                w.f32(value as f32);
            }
        }
        write_horizon(&mut w, &self.weather.horizon);
        w.varint(u64::from(self.input_sequence));
        let wheels = self.wheels.len().min(MAX_WHEELS);
        w.varint(wheels as u64);
        for wheel in &self.wheels[..wheels] {
            w.f32(wheel.angle_rad as f32);
            w.f32(wheel.rate_rad_s as f32);
            let change = wheel.parties.change;
            w.u8(u8::from(wheel.powered) | u8::from(change.is_some()) << 1);
            w.varint(wheel.parties.packed);
            if let Some(change) = change {
                w.u8(change.car);
                w.u8(change.off);
                w.u8((change.since_s * CHANGE_STEPS_A_S)
                    .round()
                    .clamp(0.0, 255.0) as u8);
            }
        }
        w.short_f32(self.wave_height_m);
        w.f32(self.sea_level_m);
        w.u8((self.grunion.clamp(0.0, 1.0) * 255.0).round() as u8);
        w.u8((self.sea_glow.clamp(0.0, 1.0) * 255.0).round() as u8);
        w.u8(u8::from(self.power_on)
            | u8::from(self.has_fireworks) << 1
            | (self.bins_out & 31) << 2
            | u8::from(self.looks_through) << 7);
        let dressed = (self.dressed_share.clamp(0.0, 1.0) * DRESSED_STEPS).round() as u8;
        w.u8(self.holiday & 3 | dressed << 2);
        w.u8(u8::from(self.line.is_some())
            | u8::from(self.has_air_show) << 1
            | (self.fireworks_of & 7) << 2
            | (self.spouts.len().min(MOST_SPOUTS) as u8) << 5);
        for spout in self.spouts.iter().take(MOST_SPOUTS) {
            write_spout(&mut w, spout);
        }
        if !self.spouts.is_empty() {
            let (east, up, north) = self.weather.swirl;
            for number in [east, up, north] {
                w.short_f32(number as f32);
            }
        }
        if let Some(line) = self.line {
            w.f32(line.to_hook_m.x);
            w.f32(line.to_hook_m.y);
            w.f32(line.to_hook_m.z);
            w.f32(line.length_m);
        }
        for sore in self.injuries {
            w.u8(sore);
        }
        w.u8(self.police.to_byte());
        w.short_f32(self.slowed);
        for stage in self.stages {
            w.u8(stage);
        }
        for share in self.growth.to_bytes() {
            w.u8(share);
        }
        w.short_f32(self.plants);
        let signals = self.signals.len().min(MAX_SIGNALS);
        w.varint(signals as u64);
        for signal in &self.signals[..signals] {
            w.varint(signal.id.0);
            w.u8(u8::from(signal.to_right));
        }
        w.u8(u8::from(self.throws.is_some()));
        if let Some(throws) = self.throws {
            w.f32(throws.speed_m_s);
            w.f32(throws.holds_m2_kg);
            w.f32(throws.from_m);
        }
        w.u8(u8::from(self.planned.is_some()));
        if let Some(planned) = &self.planned {
            planned.write(&mut w);
        }
        w.u8(u8::from(self.attempt.is_some()));
        if let Some(attempt) = &self.attempt {
            attempt.write(&mut w);
        }
        w.u8(self
            .close_up
            .map_or(0, |close_up| 1 + u8::from(close_up.aims)));
        if let Some(close_up) = self.close_up {
            let [x, y, z] = close_up.to_eye_m.to_array();
            for number in [x, y, z, close_up.heading_rad, close_up.pitch_rad] {
                w.f32(number);
            }
        }
        match &self.rigging {
            Some(rigging) => rigging.write(&mut w),
            None => w.u8(0),
        }
        w.string(&self.watches);
        Offered::write(self.offered, &mut w);
        w.varint(self.somebody);
        Guise::write(self.fitting.map(|(guise, _)| guise), &mut w);
        w.u8(u8::from(
            self.fitting.is_some_and(|(_, is_bought)| is_bought),
        ));
        w.into_bytes()
    }

    /// Decodes a status, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        read_header(&mut r, STATUS_MAGIC)?;
        let tick = r.varint()?;
        let follow = match r.varint()? {
            0 => None,
            id => Some(NetId(id - 1)),
        };
        let code = r.u8()?;
        let activity = *PlayerActivity::ALL
            .get(usize::from(code))
            .ok_or(WireError::UnknownTag(code))?;
        let small = |v: u64| v.min(u64::from(u32::MAX)) as u32;
        let mut status = Self {
            tick,
            follow,
            activity,
            speed_m_s: r.f32()?,
            health: r.short_f32()?,
            stamina: r.short_f32()?,
            gear: r.signed_varint()?.clamp(-1, 16) as i8,
            engine_rpm: r.short_f32()?,
            above_m: r.short_f32()?,
            climb_m_s: r.short_f32()?,
            fuel: r.short_f32()?,
            vehicle_damage: r.short_f32()?.clamp(0.0, 1.0),
            ground: {
                let code = r.u8()?;
                Ground::from_number(code).ok_or(WireError::UnknownTag(code))?
            },
            air: r.short_f32()?,
            warmth: r.short_f32()?,
            footsteps: small(r.varint()?),
            landings: small(r.varint()?),
            splashes: small(r.varint()?),
            prompt: text(&mut r)?,
            scenario_title: text(&mut r)?,
            scenario_text: text(&mut r)?,
            scenario_progress: r.short_f32()?,
            scenario_step: (
                r.varint()?.min(u64::from(u16::MAX)) as u16,
                r.varint()?.min(u64::from(u16::MAX)) as u16,
            ),
            money_cents: 0,
            panel: Vec::new(),
            world_seconds: 0.0,
            shaking_m_s: 0.0,
            weather: Weather::fair(),
            input_sequence: 0,
            wheels: Vec::new(),
            wave_height_m: 0.0,
            sea_level_m: 0.0,
            grunion: 0.0,
            sea_glow: 0.0,
            power_on: true,
            bins_out: 0,
            holiday: 0,
            dressed_share: 0.0,
            has_fireworks: false,
            fireworks_of: 0,
            has_air_show: false,
            spouts: Vec::new(),
            looks_through: false,
            line: None,
            injuries: [0; 4],
            police: Police::Calm,
            slowed: 0.0,
            stages: [0; 3],
            growth: Growth::SPRING,
            plants: 1.0,
            signals: Vec::new(),
            throws: None,
            planned: None,
            attempt: None,
            close_up: None,
            rigging: None,
            watches: String::new(),
            offered: None,
            somebody: 0,
            fitting: None,
        };
        status.money_cents = r.signed_varint()?;
        let lines = r.varint()?;
        if lines > MAX_PANEL_LINES as u64 {
            return Err(WireError::BlockTooLarge(lines));
        }
        for _ in 0..lines {
            status.panel.push(text(&mut r)?);
        }
        status.world_seconds = r.f64()?;
        let shaking = r.short_f32()?;
        status.shaking_m_s = if shaking.is_finite() {
            shaking.clamp(0.0, 100.0)
        } else {
            0.0
        };
        let code = r.u8()?;
        let kind = WeatherKind::from_number(code).ok_or(WireError::UnknownTag(code))?;
        let mut numbers = [0.0; 18];
        for (index, number) in numbers.iter_mut().enumerate() {
            *number = f64::from(if MOSTLY_ZERO_IN_WEATHER.contains(&index) {
                r.short_f32()?
            } else {
                r.f32()?
            });
        }
        let [
            cloud_cover,
            rain_mm_h,
            visibility_m,
            wind_east_m_s,
            wind_north_m_s,
            gust_m_s,
            temperature_c,
            humidity,
            wetness,
            lightning_per_min,
            sea_c,
            reach_m,
            base_m,
            top_m,
            rises,
            faster,
            sheltered,
            shelter_m,
        ] = numbers;
        status.weather = Weather {
            kind,
            cloud_cover,
            rain_mm_h,
            visibility_m,
            wind_east_m_s,
            wind_north_m_s,
            gust_m_s,
            temperature_c,
            humidity,
            wetness,
            lightning_per_min,
            sea_c,
            low_cloud: LowCloud {
                reach_m,
                base_m,
                top_m,
            },
            land: LandWind {
                rises,
                faster,
                sheltered,
                shelter_m,
            },
            horizon: read_horizon(&mut r)?,
            swirl: (0.0, 0.0, 0.0),
        };
        status.input_sequence = small(r.varint()?);
        let wheels = r.varint()?;
        if wheels > MAX_WHEELS as u64 {
            return Err(WireError::BlockTooLarge(wheels));
        }
        let finite = |v: f32| if v.is_finite() { f64::from(v) } else { 0.0 };
        for _ in 0..wheels {
            let (angle_rad, rate_rad_s) = (finite(r.f32()?), finite(r.f32()?));
            let flags = r.u8()?;
            let packed = r.varint()?;
            let change = if flags & 2 != 0 {
                Some(PartyChange {
                    car: r.u8()?,
                    off: r.u8()?,
                    since_s: f32::from(r.u8()?) / CHANGE_STEPS_A_S,
                })
            } else {
                None
            };
            status.wheels.push(WheelState {
                angle_rad,
                rate_rad_s,
                powered: flags & 1 != 0,
                parties: WheelParties { packed, change },
            });
        }
        let height_m = r.short_f32()?;
        if height_m.is_finite() {
            status.wave_height_m = height_m.max(0.0);
        }
        let level_m = r.f32()?;
        if level_m.is_finite() {
            status.sea_level_m = level_m;
        }
        status.grunion = f32::from(r.u8()?) / 255.0;
        status.sea_glow = f32::from(r.u8()?) / 255.0;
        let flags = r.u8()?;
        status.power_on = flags & 1 != 0;
        status.bins_out = flags >> 2 & 31;
        status.has_fireworks = flags & 2 != 0;
        status.looks_through = flags & 128 != 0;
        let dressed = r.u8()?;
        status.holiday = dressed & 3;
        status.dressed_share = f32::from(dressed >> 2) / DRESSED_STEPS;
        let flags = r.u8()?;
        status.has_air_show = flags & 2 != 0;
        status.fireworks_of = flags >> 2 & 7;
        for _ in 0..flags >> 5 & 3 {
            status.spouts.push(read_spout(&mut r)?);
        }
        if !status.spouts.is_empty() {
            let mut next = || r.short_f32().map(finite);
            status.weather.swirl = (next()?, next()?, next()?);
        }
        if flags & 1 != 0 {
            let line = HeldLine {
                to_hook_m: Vec3::new(r.f32()?, r.f32()?, r.f32()?),
                length_m: r.f32()?,
            };
            // A line that makes no sense is no line.
            status.line = (line.to_hook_m.is_finite() && line.length_m.is_finite()).then_some(line);
        }
        for sore in &mut status.injuries {
            *sore = r.u8()?;
        }
        let police = r.u8()?;
        status.police = Police::from_byte(police).ok_or(WireError::UnknownTag(police))?;
        let slowed = r.short_f32()?;
        if slowed.is_finite() {
            status.slowed = slowed.clamp(0.0, 1.0);
        }
        for stage in &mut status.stages {
            *stage = r.u8()?;
        }
        status.growth = Growth::from_bytes([r.u8()?, r.u8()?, r.u8()?, r.u8()?]);
        let plants = r.short_f32()?;
        if plants.is_finite() {
            status.plants = plants.clamp(0.0, 1.0);
        }
        let signals = r.varint()?;
        if signals > MAX_SIGNALS as u64 {
            return Err(WireError::BlockTooLarge(signals));
        }
        for _ in 0..signals {
            status.signals.push(Signal {
                id: NetId(r.varint()?),
                to_right: r.u8()? != 0,
            });
        }
        if r.u8()? != 0 {
            status.throws = Some(Throws {
                speed_m_s: r.f32()?,
                holds_m2_kg: r.f32()?,
                from_m: r.f32()?,
            });
        }
        if r.u8()? != 0 {
            status.planned = Some(Planned::read(&mut r)?);
        }
        if r.u8()? != 0 {
            status.attempt = Some(AttemptStatus::read(&mut r)?);
        }
        let near = r.u8()?;
        if near != 0 {
            status.close_up = Some(CloseUp {
                to_eye_m: Vec3::new(r.f32()?, r.f32()?, r.f32()?),
                heading_rad: r.f32()?,
                pitch_rad: r.f32()?,
                aims: near == 2,
            });
        }
        status.rigging = FlownRigging::read(&mut r)?;
        status.watches = r.string()?.to_owned();
        status.offered = Offered::read(&mut r)?;
        status.somebody = r.varint()?;
        let tried = Guise::read(&mut r)?;
        let is_bought = r.u8()? != 0;
        status.fitting = tried.map(|guise| (guise, is_bought));
        Ok(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Snapshot;
    use ow_weather::Horizon;

    #[test]
    fn input_round_trips_and_is_pulled_into_range() {
        let input = PlayerInput {
            sequence: 77,
            forward: 1.0,
            right: -0.5,
            heading_rad: 2.5,
            looked_rad: -0.01,
            sprint: true,
            jump: false,
            crouch: true,
            pitch_rad: 0.4,
            use_presses: 3,
            gear_presses: 2,
            grapple_presses: 1,
            choice: 4,
            choice_presses: 6,
            bag_presses: 1,
            wheel_presses: 3,
            push_presses: 5,
            flies_by_hand: true,
            phone_presses: 3,
            strike_presses: 7,
            picture_presses: 8,
            lens_rad: 0.5,
            guard: true,
            seen_tick: 7_200_123,
        };
        let bytes = input.encode();
        assert_eq!(message_kind(&bytes), Some(MessageKind::Input));
        assert_eq!(PlayerInput::decode(&bytes).unwrap(), input);

        let wild = PlayerInput {
            forward: 40.0,
            right: f32::NAN,
            heading_rad: f32::INFINITY,
            pitch_rad: 9.0,
            ..input
        };
        let tamed = PlayerInput::decode(&wild.encode()).unwrap();
        assert_eq!(tamed.forward, 1.0);
        assert_eq!(tamed.right, 0.0);
        assert_eq!(tamed.heading_rad, 0.0);
        assert_eq!(tamed.pitch_rad, 1.57);
    }

    #[test]
    fn every_activity_round_trips_and_has_words() {
        for activity in PlayerActivity::ALL.iter().copied() {
            let status = PlayerStatus {
                activity,
                ..PlayerStatus::default()
            };
            assert_eq!(
                PlayerStatus::decode(&status.encode()).unwrap().activity,
                activity
            );
            assert!(!activity.words().is_empty());
        }
        assert!(PlayerActivity::Flying.in_vehicle() && !PlayerActivity::Flying.airborne());
        assert!(PlayerActivity::Wingsuit.airborne() && !PlayerActivity::Wingsuit.in_vehicle());
    }

    #[test]
    fn status_round_trips() {
        let status = PlayerStatus {
            tick: 9_000,
            follow: Some(NetId(0)),
            activity: PlayerActivity::Driving,
            speed_m_s: 13.5,
            health: 0.8,
            stamina: 0.25,
            gear: -1,
            engine_rpm: 2_400.0,
            above_m: 310.5,
            climb_m_s: -4.5,
            fuel: 0.6,
            vehicle_damage: 0.35,
            ground: Ground::Sand,
            air: 1.0,
            warmth: -1.25,
            footsteps: 12,
            landings: 1,
            splashes: 2,
            prompt: "Press E to get out".to_owned(),
            scenario_title: "Controls: driving".to_owned(),
            scenario_text: "Reach 50 km/h.".to_owned(),
            scenario_progress: 0.4,
            scenario_step: (3, 5),
            money_cents: 24_680,
            panel: vec![
                "Blue Wave Cafe".to_owned(),
                "1 Cup of coffee $4.50".to_owned(),
            ],
            world_seconds: 1_734_552_000.25,
            input_sequence: 4_000_000_000,
            wave_height_m: 1.5,
            sea_level_m: -0.625,
            grunion: 0.4,
            bins_out: 0b10010,
            holiday: 2,
            dressed_share: 21.0 / 63.0,
            sea_glow: 0.6,
            power_on: false,
            has_fireworks: true,
            fireworks_of: 3,
            has_air_show: true,
            spouts: vec![Spout {
                number: 70,
                begins: (0.593_25, -2.068_5),
                began_s: 812.25,
                lasts_s: 300.0,
                goes_m_s: (2.5, 4.25),
                radius_m: 11.5,
                tall_m: 480.0,
                landed_s: Some(990.5),
            }],
            looks_through: true,
            line: Some(HeldLine {
                to_hook_m: Vec3::new(3.5, -12.0, 20.25),
                length_m: 24.5,
            }),
            injuries: [0, 128, 3, 255],
            police: Police::Sought {
                wanted: 2,
                is_seen: true,
            },
            slowed: 0.25,
            stages: [1, 0, 3],
            growth: Growth {
                topsoil: 0.2,
                subsoil: 0.4,
                grass: 0.0,
                scrub: 1.0,
            },
            plants: 0.5,
            signals: vec![Signal {
                id: NetId(70_000),
                to_right: true,
            }],
            throws: Some(Throws {
                speed_m_s: 17.0,
                holds_m2_kg: 0.015,
                from_m: 1.4,
            }),
            planned: Some(Planned {
                to_middle_m: Vec3::new(0.5, 1.25, -2.0),
                turned: Quat::from_rotation_y(0.5),
                size_m: Vec3::new(2.5, 0.125, 2.5),
                would: PlannedAs::TakenDown,
            }),
            attempt: Some(AttemptStatus {
                chosen: true,
                id: "pier-slalom".to_owned(),
                course: 0xdead_beef,
                clock_s: 62.5,
                finish: Some(crate::Finish {
                    seconds: 62.5,
                    medal: Some(ow_scenario::Medal::Silver),
                }),
            }),
            close_up: Some(CloseUp {
                to_eye_m: Vec3::new(0.25, 1.5, -0.5),
                heading_rad: 2.5,
                pitch_rad: -0.25,
                aims: true,
            }),
            rigging: Some(FlownRigging {
                flaps: 2,
                wheels: false,
                folds: true,
                flaps_out: 0.4,
                wheels_out: 1.0,
                runs: 0.2,
            }),
            watches: "Ada".to_owned(),
            offered: Some(Offered::Thing(NetId(77))),
            somebody: 90_001,
            fitting: Some((Guise::invented(7).with(crate::Feature::Hair, 3), true)),
            wheels: vec![WheelState {
                angle_rad: 1.25,
                rate_rad_s: 0.25,
                powered: true,
                parties: WheelParties {
                    packed: 0x7123_4567_0123_4567,
                    change: Some(PartyChange {
                        car: 3,
                        off: 2,
                        since_s: 1.5,
                    }),
                },
            }],
            shaking_m_s: 0.25,
            weather: Weather {
                swirl: (4.0, 2.0, -3.0),
                kind: WeatherKind::Rain,
                cloud_cover: 1.0,
                rain_mm_h: 4.5,
                visibility_m: 4_000.0,
                wind_east_m_s: -1.25,
                wind_north_m_s: 6.5,
                gust_m_s: 9.0,
                temperature_c: 13.5,
                humidity: 0.75,
                wetness: 1.0,
                lightning_per_min: 0.0,
                sea_c: 15.5,
                low_cloud: LowCloud {
                    reach_m: -2_500.0,
                    base_m: 150.0,
                    top_m: 325.5,
                },
                land: LandWind {
                    rises: 0.25,
                    faster: -0.125,
                    sheltered: 0.5,
                    shelter_m: 12.0,
                },
                horizon: {
                    let made = Horizon::along(5.0, |toward_m| (toward_m.max(0.0) / 5_000.0, 0.5));
                    let bytes = made.bytes().unwrap();
                    Horizon::from_bytes(5.0, &bytes)
                },
            },
        };
        let bytes = status.encode();
        assert_eq!(message_kind(&bytes), Some(MessageKind::Status));
        assert_eq!(PlayerStatus::decode(&bytes).unwrap(), status);
        let nobody = PlayerStatus::default();
        assert_eq!(PlayerStatus::decode(&nobody.encode()).unwrap(), nobody);
    }

    #[test]
    fn kinds_are_told_apart_and_rubbish_is_refused() {
        assert_eq!(
            message_kind(&Snapshot::default().encode()),
            Some(MessageKind::Snapshot)
        );
        assert_eq!(message_kind(b"OW"), None);
        assert_eq!(message_kind(b"JUNKJUNK"), None);
        assert!(PlayerInput::decode(&PlayerStatus::default().encode()).is_err());
        let mut bytes = PlayerStatus::default().encode();
        bytes.truncate(bytes.len() - 3);
        assert!(PlayerStatus::decode(&bytes).is_err());
        for cut in 0..PlayerInput::default().encode().len() {
            assert!(PlayerInput::decode(&PlayerInput::default().encode()[..cut]).is_err());
        }
    }
}
