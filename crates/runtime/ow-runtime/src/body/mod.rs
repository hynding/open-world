//! People as they are drawn: a body of rounded parts, how its joints bend as
//! it walks, runs, sits or strikes, and the ones near enough to be drawn
//! limb by limb.

mod adorned;
mod carried;
mod coarse;
mod dress;
mod exercise;
mod figure;
mod form;
mod gestures;
mod hair;
mod hand;
mod head;
mod headwear;
mod looks;
mod manner;
mod mesh;
mod people;
mod pose;
mod shoes;
mod worn;

pub(crate) use coarse::Fineness;
pub(crate) use figure::Figure;
#[cfg(test)]
pub(crate) use figure::tests::somebody;
pub(crate) use hand::Hand;
pub(crate) use looks::{Cloth, Looks};
pub(crate) use mesh::{Part, body_mesh, head_mesh, limb_mesh, torso_mesh};
pub(crate) use people::{Body, People, Stuff};
pub(crate) use pose::{
    Joint, KAYAKS_M, Mount, PADDLES_M, Pose, STROKES_M, hand_of, raised_hand_of, sits_lower_m,
    sleeve_ends,
};
pub(crate) use worn::Costume;
