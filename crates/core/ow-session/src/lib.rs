//! What the server tells clients about the world.
//!
//! The simulation always runs as a server half and a client half, even in single
//! player. The server builds a [`Snapshot`] each tick, encodes it to bytes, and
//! sends it through the network port; the client decodes it and draws it. This
//! crate holds that shared vocabulary and its wire format.

mod about;
mod agreement;
mod appearance;
mod arrivals;
mod attempt;
mod bans;
mod bridges;
mod challenge;
mod company;
mod craft;
mod errand;
mod fit;
mod group;
mod growing;
mod guise;
mod handover;
mod home;
mod inspect;
mod keepsake;
mod lasting;
mod laws;
mod lets;
mod line;
mod lobby;
mod look;
mod mission;
mod modded;
mod moderators;
mod offered;
mod opinion;
mod places;
mod play;
mod replication;
mod reports;
mod safe_places;
mod save;
mod snapshot;
mod stow;
mod structure;
mod supply;
mod taken;
mod trade;
mod view;
mod voice;

pub use about::{ABOUT_MAGIC, ASK_MAGIC, About, Ask, parse_servers};
pub use agreement::{Agreement, CHECKS_TOLD, Check, Checks, PartSum};
pub use appearance::{Appearance, CarriedAt, Dents, PrimitiveShape, Rigged, SCREEN_BYTES, StandIn};
pub use arrivals::Arrivals;
pub use attempt::{AttemptStatus, Finish};
pub use bans::{Ban, BanError, BanList};
pub use bridges::{BRIDGES_FORMAT_VERSION, BRIDGES_MAGIC, BridgesDown, KeptPart, MAX_PARTS_DOWN};
pub use challenge::{
    CHALLENGE_ASK_MAGIC, CHALLENGE_NEWS_MAGIC, ChallengeAsk, ChallengeList, ChallengeListError,
    ChallengeNews, MAX_SHARED, MAX_SHARED_EACH, SharedChallenge,
};
pub use company::KeptCompanion;
pub use craft::{KeptCraft, MAX_KEPT_CRAFTS};
pub use errand::KeptErrand;
pub use fit::CarFit;
pub use group::{
    GROUP_ASK_MAGIC, GROUP_MAGIC, GroupAsk, GroupMark, GroupMember, GroupNews, GroupPlace,
    INVITATION_LETTERS, MAX_GROUP, clean_invitation, invitation_of,
};
pub use growing::{
    GROWING_FORMAT_VERSION, GROWING_MAGIC, Growing, KeptBed, KeptGarden, MAX_KEPT_BEDS,
};
pub use guise::{
    Age, Bag, Beard, Bottom, Feature, Footwear, Frame, GUISE_ASK_MAGIC, Glasses, Guise, GuiseAsk,
    Hair, Hat, Neckwear, Print, Top, Wristwear,
};
pub use handover::{
    ACROSS_MAGIC, Across, HANDOVER_MAGIC, HandedCar, HandedGroup, HandedRide, Handover,
    HandoverError, MOVE_TO_MAGIC, MoveTo, Neighbour, RideKind, ServerArea, Unheard,
};
pub use home::KeptHome;
pub use inspect::{INSPECT_FORMAT_VERSION, INSPECT_MAGIC, Inspection, MOST_SAID_LINES, Shown};
pub use keepsake::{
    read_horizon, read_look, read_weather, write_horizon, write_look, write_weather,
};
pub use lasting::{
    KEPT_STUNTS, KeptBearing, KeptMark, KeptPet, KeptPlayer, KeptStunts, MAX_KEPT_MARKS,
    MAX_KEPT_PETS, MAX_KEPT_PLAYERS,
};
pub use laws::{LAWS_FORMAT_VERSION, LAWS_MAGIC, MOST_ASKED_BYTES, Wanted, WorldLaws};
pub use lets::{LETS_FORMAT_VERSION, LETS_MAGIC, ShopLets};
pub use line::{LINE_REPORT_MAGIC, LinePace, LineReport, REPORTS_EVERY_S};
pub use lobby::{
    CHAT_MAGIC, Chat, HELLO_MAGIC, Hello, LOBBY_FORMAT_VERSION, MAX_CHAT_CHARS, MAX_NAME_CHARS,
    REFUSAL_MAGIC, ROSTER_MAGIC, Refusal, RefusalReason, Roster, StartPlace, WELCOME_MAGIC,
    Welcome, clean_chat, clean_name,
};
pub use look::CarLook;
pub use mission::{KeptDone, KeptMember, KeptMission, KeptMissions, KeptPlace, KeptPose};
pub use modded::{
    FILE_PART_BYTES, FileShown, MOD_ASK_FORMAT_VERSION, MOD_ASK_MAGIC, MODDED_FORMAT_VERSION,
    MODDED_MAGIC, MOST_WORLD_FILES, ModAsk, ModShown, Modded, ModdedError, PutUp,
};
pub use moderators::{ModeratorError, ModeratorList};
pub use offered::{Offered, OfferedPlace};
pub use opinion::KeptMeeting;
pub use places::{
    MOST_PUT_BYTES, MOST_PUT_UP, PLACE_ASK_MAGIC, PlaceAsk, PlaceList, PlaceListError,
    StandingPlace, place_from,
};
pub use play::{
    CloseUp, FlownRigging, HeldLine, MAX_PANEL_LINES, MAX_SIGNALS, MAX_WHEELS, MessageKind,
    PHONE_CAMERA_LINE, PLAY_FORMAT_VERSION, Planned, PlannedAs, PlayerActivity, PlayerInput,
    PlayerStatus, Police, Signal, Throws, message_kind,
};
pub use replication::{NetId, NetIdAllocator, Replicated, build_snapshot};
pub use reports::{Named, Report, ReportError, ReportList, WORDS_KEPT};
pub use safe_places::{SAFE_WITHIN_M, SafePlace, SafePlaceError, SafePlaces};
pub use save::{MAX_OTHER_CARS, SAVE_FORMAT_VERSION, SaveError, SaveGame, SavedCar};
pub use snapshot::{ReplicatedEntity, SNAPSHOT_FORMAT_VERSION, Snapshot};
pub use stow::KeptThing;
pub use structure::KeptStructure;
pub use supply::{KeptFault, MAX_QUARTERS_OUT, SUPPLY_FORMAT_VERSION, SUPPLY_MAGIC, SupplyNews};
pub use taken::{KeptTaken, MAX_KEPT_TAKEN, TakenFrom, TakenPlace};
pub use trade::{KeptOrder, KeptRound, KeptShop, KeptWork};
pub use view::{
    ClientView, Entry, PeerView, UPDATE_FORMAT_VERSION, UPDATE_MAGIC, Update, ViewRules,
};
pub use voice::{
    MAX_BLOCKED_ACROSS, MAX_SPEECH_BYTES, SPEECH_ACROSS_MAGIC, SPEECH_AGAIN, SPEECH_MAGIC, Speech,
    SpeechAcross,
};
