//! Places where nobody can be harmed, as moderators set them while the game runs.

use super::door::Door;
use super::{Lobby, MODERATORS_ONLY};
use crate::Eyes;
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_session::{SAFE_WITHIN_M, SafePlace, SafePlaces};

/// What `/safe` needs.
const HOW: &str = "Say /safe, how many metres it reaches and a NAME, where its middle shall be.";

/// Where nobody can be harmed, as a resource of the server's world. The host puts in what it has
/// kept from before, and keeps what it finds changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SafeHere(pub SafePlaces);

impl Lobby {
    /// Does what a line about safe places asks for, and returns the answer. Nothing when it is
    /// not about them.
    pub(super) fn hear_of_safe_places(
        &mut self,
        door: &mut Door<'_>,
        from: PeerId,
        line: &str,
    ) -> Option<String> {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let (word, rest) = (word.to_lowercase(), rest.trim());
        if word != "safe" && word != "unsafe" {
            return None;
        }
        if word == "safe" && rest.is_empty() {
            return Some(door.safe_places());
        }
        let token = door.members.of(from).map_or(0, |member| member.token);
        if !door.moderators.holds(token) {
            return Some(MODERATORS_ONLY.to_owned());
        }
        if word == "unsafe" {
            return Some(door.make_unsafe(rest));
        }
        let eyes = door.world.resource::<Eyes>();
        let Some(at) = eyes.and_then(|eyes| eyes.of(from)) else {
            return Some(HOW.to_owned());
        };
        let at = Geodetic::from_ecef(at);
        Some(door.make_safe(&format!(
            "{} {} {rest}",
            at.latitude_deg(),
            at.longitude_deg()
        )))
    }
}

impl Door<'_> {
    fn safe_places(&self) -> String {
        let names: Vec<&str> = self.safe.iter().map(|place| place.name.as_str()).collect();
        if names.is_empty() {
            "No place here is safe from harm.".to_owned()
        } else {
            format!("Nobody can be harmed at: {}.", names.join(", "))
        }
    }

    /// Makes a place safe that is given as a line of the list, and says so.
    pub(super) fn make_safe(&mut self, line: &str) -> String {
        let Some(place) = SafePlace::parse(line) else {
            let (least_m, most_m) = SAFE_WITHIN_M;
            return format!("{HOW} It reaches {least_m} to {most_m} metres.");
        };
        let name = place.name.clone();
        if self.safe.add(place) {
            format!("Nobody can be harmed at {name} from now on.")
        } else {
            "There are as many safe places as there can be.".to_owned()
        }
    }

    /// Makes the place of this name as any other, and says so.
    pub(super) fn make_unsafe(&mut self, name: &str) -> String {
        if self.safe.remove(name) {
            format!("{} is a place like any other again.", name.trim())
        } else {
            format!("No safe place is called {}.", name.trim())
        }
    }
}
