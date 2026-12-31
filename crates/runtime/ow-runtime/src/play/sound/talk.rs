//! People who say something: those who stand together and talk, and whoever speaks to a player.
//!
//! No word of it can be made out. What is said to a player is on the screen; the voice only
//! tells that somebody speaks, who and where.

use super::mixer::{Mixer, Sounding};
use super::scene::SoundScene;
use ow_math::{DVec3, SeededRng};
use ow_session::{Appearance, NetId, StandIn};
use ow_sound::Recipe;

/// Two people who stand or sit no farther apart than this talk with each other, in metres.
const TOGETHER_WITHIN_M: f64 = 1.7;
/// How near the player they have to be for their voices to be told apart, in metres. From
/// farther off they are part of the murmur.
const HEARD_WITHIN_M: f64 = 14.0;
/// How many pairs are heard at once, the nearest of them.
const MOST_PAIRS: usize = 3;
/// How long one of them speaks before it is somebody's turn again, in seconds, and how likely
/// it is that anything is said and that it is a question.
const TURN_S: f64 = 2.3;
const SPEAKS: f64 = 0.72;
const ASKS: f64 = 0.3;
/// How much more quietly people talk with each other than to a player, in decibels.
const BETWEEN_THEM_DB: f32 = -3.0;
/// Whoever is nearer than this to where something was said said it, in metres.
const SAID_BY_WITHIN_M: f64 = 2.5;
/// How high the voices of people are, of those the sound was made for: low ones and high
/// ones.
const LOW: (f64, f64) = (0.7, 0.9);
const HIGH: (f64, f64) = (1.12, 1.38);
/// Mixed into who somebody is to say what their voice is like, and into whose turn it is.
const VOICE_SALT: u64 = 0x766f_6963;
const TURN_SALT: u64 = 0x7475_726e;

/// How high somebody's voice is: the same whenever they speak, and for everyone near.
pub(super) fn voice_of(id: NetId) -> f32 {
    let mut rng = SeededRng::new(VOICE_SALT).fork(id.0);
    let (least, most) = if rng.next_f64() < 0.5 { LOW } else { HIGH };
    rng.range(least, most) as f32
}

/// How high the voice of whoever is at a place is.
pub(super) fn voice_at(scene: &SoundScene<'_>, place: DVec3) -> f32 {
    let people = scene.snapshot.entities.iter().filter(|entity| {
        let is_person = matches!(
            entity.appearance,
            Appearance::Figure {
                kind: StandIn::Person | StandIn::Sitting | StandIn::Climbing,
                ..
            }
        );
        is_person && entity.id != scene.own
    });
    people
        .map(|entity| (entity.transform.translation.distance(place), entity.id))
        .filter(|(away_m, _)| *away_m < SAID_BY_WITHIN_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(1.0, |(_, id)| voice_of(id))
}

/// Everybody who stands with one other of `standing`, each with the one nearest to them.
fn pairs(standing: &[(NetId, DVec3)], ear: DVec3) -> Vec<[(NetId, DVec3); 2]> {
    let mut near: Vec<(f64, NetId, DVec3)> = standing
        .iter()
        .map(|(id, at)| (at.distance(ear), *id, *at))
        .filter(|(away_m, ..)| *away_m < HEARD_WITHIN_M)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut found: Vec<[(NetId, DVec3); 2]> = Vec::new();
    for (index, (_, id, at)) in near.iter().enumerate() {
        let is_taken = |id: &NetId| found.iter().flatten().any(|(taken, _)| taken == id);
        if found.len() == MOST_PAIRS || is_taken(id) {
            continue;
        }
        let other = near[index + 1..]
            .iter()
            .filter(|(_, other, _)| !is_taken(other))
            .map(|(_, other, place)| (place.distance(*at), *other, *place))
            .filter(|(apart_m, ..)| *apart_m < TOGETHER_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, other, place)) = other {
            let mut pair = [(*id, *at), (other, place)];
            pair.sort_by_key(|(id, _)| *id);
            found.push(pair);
        }
    }
    found
}

/// Sounds the people who stand together. Whose turn it is follows from who they are and the
/// time everyone shares.
pub(super) fn sound(scene: &SoundScene<'_>, standing: &[(NetId, DVec3)], mixer: &mut Mixer) {
    let turn = (scene.seconds / TURN_S).floor();
    let before = ((scene.seconds - scene.elapsed_s) / TURN_S).floor();
    if turn <= before {
        return;
    }
    for pair in pairs(standing, scene.ear.translation) {
        let mut rng = SeededRng::new(TURN_SALT)
            .fork(pair[0].0.0)
            .fork(turn.max(0.0) as u64);
        if rng.next_f64() > SPEAKS {
            continue;
        }
        let (id, at) = pair[usize::from(rng.next_f64() < 0.5)];
        let recipe = if rng.next_f64() < ASKS {
            Recipe::Ask
        } else {
            Recipe::Talk
        };
        mixer.once(
            Sounding::at(recipe, at)
                .louder(BETWEEN_THEM_DB)
                .pitched(voice_of(id)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_who_stand_together_are_paired_with_the_nearest() {
        let at = |east: f64| DVec3::new(east, 0.0, 0.0);
        let standing = [
            (NetId(4), at(2.0)),
            (NetId(2), at(3.1)),
            (NetId(3), at(4.6)),
            (NetId(9), at(9.0)),
            (NetId(5), at(30.0)),
            (NetId(6), at(31.0)),
        ];
        let pairs = pairs(&standing, DVec3::ZERO);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].map(|(id, _)| id.0), [2, 4]);
    }

    #[test]
    fn a_voice_stays_the_same_and_people_differ() {
        assert_eq!(voice_of(NetId(7)), voice_of(NetId(7)));
        let voices: Vec<f32> = (0..40).map(|id| voice_of(NetId(id))).collect();
        assert!(voices.iter().all(|it| (0.7..1.4).contains(it)));
        assert!(voices.iter().filter(|it| **it < 1.0).count() > 8);
        assert!(voices.iter().filter(|it| **it > 1.0).count() > 8);
    }
}
