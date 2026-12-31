//! What mods put in the world, as the rest of the runtime knows it.

use crate::{LandmarkModel, PlacedLandmark};
use ow_assembly::{Assembly, Connection, Part};
use ow_geo::Geodetic;
use ow_math::Vec3;
use ow_mods::Does;
use ow_mods::{Model, Things};
use ow_session::{Guise, StandIn};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A model of a mod where it stands in the world.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Added {
    /// It as a landmark, whose foot is at no height until the ground under
    /// it is known.
    pub placed: PlacedLandmark,
    /// How far over the ground its foot is, in metres.
    pub raised_m: f64,
}

pub(crate) fn landmark_of(model: &Model) -> LandmarkModel {
    LandmarkModel {
        // One part on nothing cannot be out of order.
        assembly: Assembly::new(vec![Part {
            name: String::new(),
            on: None,
            at: Vec3::ZERO,
            connection: Connection::Fixed,
            pieces: model.pieces.clone(),
        }])
        .unwrap_or_default(),
        made_of: model.made_of,
        unseen: model.unseen.clone(),
        ..LandmarkModel::default()
    }
}

/// Sets the numbers that the looks of people of mods follow from apart from those that the
/// looks of others do.
const LOOKS_SALT: u64 = 0x3d0c_77a1_95be_4b13;

/// How somebody of a mod looks, by the number their looks follow from.
pub(crate) fn guise_of(looks: u32) -> Guise {
    let looks = u64::from(looks);
    Guise::invented(looks ^ LOOKS_SALT).in_some_color(looks)
}

/// The figure of somebody who does something.
pub(crate) fn pose_of(does: Does) -> StandIn {
    match does {
        Does::Stands => StandIn::Person,
        Does::Sits => StandIn::Sitting,
        Does::Dances => StandIn::Dancing,
        Does::Plays => StandIn::Strumming,
    }
}

/// What a mod called `title` puts in the world, in the order of its places.
/// What is alike shares one model.
pub(crate) fn added_by(title: &str, things: &Things) -> Vec<Added> {
    let models: BTreeMap<&str, Arc<LandmarkModel>> = things
        .models
        .iter()
        .map(|(name, model)| (name.as_str(), Arc::new(landmark_of(model))))
        .collect();
    things
        .places
        .iter()
        .map(|place| Added {
            placed: PlacedLandmark {
                name: format!("{} of {title}", place.name),
                foot: Geodetic::from_degrees(place.at_deg.0, place.at_deg.1, 0.0),
                facing_rad: place.facing_deg.to_radians(),
                // A mod is refused when a place names a model it has not.
                model: models
                    .get(place.model.as_str())
                    .map(Arc::clone)
                    .unwrap_or_default(),
                cleared: Vec::new(),
            },
            raised_m: place.raised_m,
        })
        .collect()
}
