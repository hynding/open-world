//! What a listener hears of a sound that has a place.
//!
//! An engine that places sounds by itself needs none of this. One that only mixes them
//! works out with [`Hearing`] how loud each is, on which side and how high, so that the
//! world sounds the same through every such engine.

use crate::{AudioBus, Outlet, PlayDesc};
use ow_math::{DVec3, Transform, Vec3};

/// How far to one side a sound directly beside the listener is placed, from
/// 0 for the middle to 1 for one speaker only.
const WIDEST_PAN: f32 = 0.8;
/// The slowest and fastest a sound may be played, as a multiple of its
/// recorded speed.
const PITCH_RANGE: (f32, f32) = (0.05, 8.0);
/// How fast sound goes, in metres per second.
const SOUND_M_S: f64 = 343.0;
/// How far a sound that comes nearer or goes away can be raised or lowered,
/// as a multiple of its pitch.
const DOPPLER_RANGE: (f64, f64) = (0.5, 2.0);

/// The listener, and how loud each mixing group is for them.
#[derive(Debug, Clone, PartialEq)]
pub struct Hearing {
    listener: Transform,
    /// How fast the listener moves, in metres per second.
    listener_velocity: Vec3,
    outlet: Outlet,
    bus_gains: [f32; 5],
}

impl Default for Hearing {
    fn default() -> Self {
        Self {
            listener: Transform::default(),
            listener_velocity: Vec3::ZERO,
            outlet: Outlet::default(),
            bus_gains: [1.0; 5],
        }
    }
}

fn bus_index(bus: AudioBus) -> usize {
    match bus {
        AudioBus::Effects => 0,
        AudioBus::Ambience => 1,
        AudioBus::Music => 2,
        AudioBus::Voice => 3,
        AudioBus::Interface => 4,
    }
}

/// A gain that can be: what is no number, or less than nothing, is silence.
fn sound_gain(gain: f32) -> f32 {
    if gain.is_finite() { gain.max(0.0) } else { 0.0 }
}

impl Hearing {
    /// The listener is there, faces that way and goes so fast.
    pub fn set_listener(&mut self, transform: Transform, velocity: Vec3) {
        self.listener = transform;
        self.listener_velocity = velocity;
    }

    /// What they listen with. Says whether that is anything new.
    pub fn set_outlet(&mut self, outlet: Outlet) -> bool {
        std::mem::replace(&mut self.outlet, outlet) != outlet
    }

    /// How loud a mixing group is, as a linear gain.
    pub fn set_bus_gain(&mut self, bus: AudioBus, gain: f32) {
        self.bus_gains[bus_index(bus)] = sound_gain(gain);
    }

    /// Where a sound is beside the head of a listener with headphones: so many
    /// metres to the right of it, above it and behind it. `None` for what has
    /// no place, and with loudspeakers.
    pub fn beside_head(&self, desc: &PlayDesc) -> Option<Vec3> {
        let place = desc
            .position
            .filter(|_| self.outlet == Outlet::Headphones)?;
        let offset = (place - self.listener.translation).as_vec3();
        Some(self.listener.rotation.inverse().rotate(offset))
    }

    /// The gain and the side (-1 left to 1 right) a sound is heard at. With headphones it
    /// is on no side, for each ear is given its own share by where it is.
    pub fn heard(&self, desc: &PlayDesc) -> (f32, f32) {
        let base = sound_gain(desc.gain) * self.bus_gains[bus_index(desc.bus)];
        let Some(position) = desc.position else {
            return (base, 0.0);
        };
        let offset: DVec3 = position - self.listener.translation;
        let distance = offset.length() as f32;
        if !distance.is_finite() {
            return (0.0, 0.0);
        }
        let reference = desc.reference_distance_m.max(0.01);
        let farthest = desc.max_distance_m.max(reference);
        if distance >= farthest {
            return (0.0, 0.0);
        }
        // Inverse distance, faded to nothing over the last fifth of the
        // range so a sound does not cut out at its edge.
        let inverse = reference / distance.max(reference);
        let edge = ((farthest - distance) / (farthest * 0.2)).clamp(0.0, 1.0);
        let side = if self.outlet == Outlet::Speakers && distance > 0.05 {
            let right = self.listener.rotation.rotate(Vec3::X).as_dvec3();
            (offset.dot(right) as f32 / distance).clamp(-1.0, 1.0) * WIDEST_PAN
        } else {
            0.0
        };
        (base * inverse * edge, side)
    }

    /// How fast a sound is played: as asked, and faster as it comes nearer.
    pub fn rate(&self, desc: &PlayDesc) -> f64 {
        let asked = f64::from(desc.pitch.clamp(PITCH_RANGE.0, PITCH_RANGE.1));
        let Some(position) = desc.position else {
            return asked;
        };
        let away = (position - self.listener.translation).normalize_or(DVec3::ZERO);
        let follows = self.listener_velocity.as_dvec3().dot(away);
        let leaves = desc.velocity.as_dvec3().dot(away);
        let ratio = (SOUND_M_S + follows) / (SOUND_M_S + leaves).max(1.0);
        if ratio.is_finite() {
            asked * ratio.clamp(DOPPLER_RANGE.0, DOPPLER_RANGE.1)
        } else {
            asked
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::Quat;

    #[test]
    fn a_placed_sound_is_quieter_with_distance_and_sits_on_its_side() {
        let mut hearing = Hearing::default();
        let here = DVec3::new(6.4e6, 0.0, 0.0);
        hearing.set_listener(Transform::from_translation(here), Vec3::ZERO);
        let at = |offset: DVec3| PlayDesc {
            position: Some(here + offset),
            reference_distance_m: 2.0,
            max_distance_m: 100.0,
            ..PlayDesc::default()
        };
        let (near, _) = hearing.heard(&at(DVec3::new(0.0, 0.0, -1.0)));
        assert_eq!(near, 1.0, "inside the reference distance");
        let (ahead, middle) = hearing.heard(&at(DVec3::new(0.0, 0.0, -10.0)));
        assert!((ahead - 0.2).abs() < 1e-6, "{ahead}");
        assert_eq!(middle, 0.0);
        let (_, right) = hearing.heard(&at(DVec3::new(10.0, 0.0, 0.0)));
        let (_, left) = hearing.heard(&at(DVec3::new(-10.0, 0.0, 0.0)));
        assert_eq!((right, left), (WIDEST_PAN, -WIDEST_PAN));
        let (far, _) = hearing.heard(&at(DVec3::new(0.0, 0.0, -100.0)));
        assert_eq!(far, 0.0);
        let (fading, _) = hearing.heard(&at(DVec3::new(0.0, 0.0, -90.0)));
        assert!(fading > 0.0 && fading < 2.0 / 90.0);

        // Turning the listener to face east puts what was ahead on the left.
        hearing.set_listener(
            Transform::from_translation(here)
                .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
            Vec3::ZERO,
        );
        let (_, side) = hearing.heard(&at(DVec3::new(0.0, 0.0, -10.0)));
        assert!((side + WIDEST_PAN).abs() < 1e-5, "{side}");

        // A sound with no position ignores all of that, but not its bus.
        hearing.set_bus_gain(AudioBus::Music, 0.5);
        let music = PlayDesc {
            bus: AudioBus::Music,
            gain: 0.8,
            ..PlayDesc::default()
        };
        assert_eq!(hearing.heard(&music), (0.4, 0.0));
    }

    #[test]
    fn what_is_no_number_is_silent_and_moves_nothing() {
        let mut hearing = Hearing::default();
        hearing.set_bus_gain(AudioBus::Effects, f32::NAN);
        assert_eq!(hearing.heard(&PlayDesc::default()), (0.0, 0.0));
        hearing.set_bus_gain(AudioBus::Effects, 1.0);
        let nowhere = PlayDesc {
            position: Some(DVec3::new(f64::NAN, 0.0, 0.0)),
            ..PlayDesc::default()
        };
        assert_eq!(hearing.heard(&nowhere), (0.0, 0.0));
        assert!(hearing.rate(&nowhere).is_finite());
        assert!(hearing.set_outlet(Outlet::Headphones));
        assert!(!hearing.set_outlet(Outlet::Headphones));
    }
}
