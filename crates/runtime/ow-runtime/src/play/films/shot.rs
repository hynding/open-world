//! One shot of a film: a piece of a moment, and the camera it is seen with.

use super::take::Seen;
use crate::play::film::Film;
use crate::play::{CameraRoom, PlayControls};
use ow_character::CameraKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Vec3, wrap_angle};
use ow_port_platform::InputEvent;
use ow_port_render::Focus;
use ow_session::Appearance;

/// How fast the camera goes round, in radians per second of the film.
const ROUND_RAD_S: f64 = 0.21;
/// How long the camera takes to turn most of the way with whoever it goes along with, in
/// seconds of the film.
const TURNS_WITH_S: f64 = 0.6;
/// The shortest a shot is, in seconds of the moment.
pub(crate) const SHORTEST_SHOT_S: f64 = 0.5;
/// How far over the feet or the wheels the camera looks, in metres.
const LOOKS_AT_M: f64 = 1.1;

/// Where the camera of a shot is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Angle {
    /// It goes along and turns with them.
    #[default]
    Along,
    /// It goes along and round them.
    Round,
    /// It stands beside the way and moves on when they have gone by.
    Beside,
    /// It sees what they see.
    Eyes,
    /// It stands where it is and turns to them.
    Stands,
}

/// How fast a moment goes by in a shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Pace {
    #[default]
    Usual,
    Half,
    Quarter,
    Twice,
}

/// How much what is not in focus is blurred.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Blur {
    #[default]
    None,
    Soft,
    Strong,
}

/// How much the camera sees at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Lens {
    #[default]
    Usual,
    Wide,
    Long,
}

/// From what length on something can hide whoever is filmed, and how much room the line to
/// them has beside it, in metres.
const LARGE_M: f32 = 2.2;
const CLEAR_OF_M: f32 = 0.25;
/// Up to how far off something may be for what is behind it to blur the most, in metres.
const WIDEST_WITHIN_M: f64 = 4.0;

macro_rules! choices {
    ($kind:ident { $($one:ident = $name:literal, $words:literal;)* }) => {
        impl $kind {
            pub(crate) const ALL: &'static [Self] = &[$(Self::$one),*];

            /// What it is called in a file.
            pub(super) fn name(self) -> &'static str {
                match self { $(Self::$one => $name),* }
            }

            /// What it is called in a list.
            pub(crate) fn words(self) -> &'static str {
                match self { $(Self::$one => $words),* }
            }

            /// The one after it, and after the last the first.
            pub(crate) fn next(self) -> Self {
                let all = Self::ALL;
                let here = all.iter().position(|one| *one == self).unwrap_or(0);
                all[(here + 1) % all.len()]
            }

            pub(super) fn named(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|one| one.name() == name)
            }
        }
    };
}

choices!(Angle {
    Along = "along", "goes along";
    Round = "round", "goes round";
    Beside = "beside", "beside the way";
    Eyes = "eyes", "through their eyes";
    Stands = "stands", "stands still";
});
choices!(Pace {
    Usual = "usual", "as it was";
    Half = "half", "half as fast";
    Quarter = "quarter", "a quarter as fast";
    Twice = "twice", "twice as fast";
});
choices!(Blur {
    None = "none", "none";
    Soft = "soft", "a little";
    Strong = "strong", "much";
});
choices!(Lens {
    Usual = "usual", "as the eye";
    Wide = "wide", "wide";
    Long = "long", "long";
});

impl Pace {
    /// How many seconds of the moment go by in a second.
    pub(crate) fn share(self) -> f64 {
        match self {
            Self::Usual => 1.0,
            Self::Half => 0.5,
            Self::Quarter => 0.25,
            Self::Twice => 2.0,
        }
    }
}

impl Blur {
    /// What is sharp when this far off is looked at, in metres, if not everything is.
    ///
    /// A lens opens only so far: whoever looks at something near has all that is behind it
    /// blurred, and whoever looks down a street has only what is right before them blurred.
    pub(crate) fn focus(self, at_m: f64) -> Option<Focus> {
        // How wide a point far off becomes, as a share of the picture's height.
        let widest = match self {
            Self::None => return None,
            Self::Soft => 0.012,
            Self::Strong => 0.035,
        };
        let at_m = at_m.max(0.1);
        Some(Focus {
            at_m: at_m as f32,
            spot: (widest * (WIDEST_WITHIN_M / at_m).min(1.0)) as f32,
        })
    }
}

impl Lens {
    /// How much is seen from top to bottom, in radians.
    pub(crate) fn sees_rad(self) -> f64 {
        match self {
            Self::Usual => 0.96,
            Self::Wide => 1.45,
            Self::Long => 0.42,
        }
    }
}

/// A piece of a moment as it is seen in a film.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Shot {
    /// The number of the moment in the player's album.
    pub(crate) moment: u32,
    /// From when to when in the moment, in seconds.
    pub(crate) from_s: f64,
    pub(crate) until_s: f64,
    pub(crate) angle: Angle,
    pub(crate) pace: Pace,
    pub(crate) blur: Blur,
    pub(crate) lens: Lens,
    /// Which way the camera looks: from where they face, to the right, and up, in radians.
    pub(crate) turn_rad: f64,
    pub(crate) pitch_rad: f64,
    /// How far from them it goes along, in metres.
    pub(crate) away_m: f64,
    /// Where it stands, in Earth-centred metres, if it does.
    pub(crate) stand: Option<DVec3>,
}

impl Shot {
    /// The whole of a moment so many seconds long, seen as the player sees it.
    pub(crate) fn whole(moment: u32, seconds: f64) -> Self {
        Self {
            moment,
            from_s: 0.0,
            until_s: seconds,
            angle: Angle::default(),
            pace: Pace::default(),
            blur: Blur::default(),
            lens: Lens::default(),
            turn_rad: 0.0,
            pitch_rad: -0.18,
            away_m: 4.5,
            stand: None,
        }
    }

    /// How long it is in the film, in seconds.
    pub(crate) fn seconds(&self) -> f64 {
        (self.until_s - self.from_s).max(0.0) / self.pace.share()
    }

    /// The time in the moment so many seconds after the shot's beginning.
    pub(crate) fn moment_s(&self, into_s: f64) -> f64 {
        (self.from_s + into_s.max(0.0) * self.pace.share()).min(self.until_s)
    }
}

/// Where a camera is and what it sees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sight {
    pub(crate) at: Geodetic,
    pub(crate) heading_rad: f64,
    pub(crate) pitch_rad: f64,
    /// How far off whoever is filmed is, in metres.
    pub(crate) focus_m: f64,
}

/// Whoever holds the camera of a shot.
#[derive(Debug, Clone)]
pub(crate) struct Operator {
    controls: PlayControls,
    film: Film,
    /// Which way whoever is filmed faces, taken in little by little, as a compass heading.
    faces_rad: Option<f64>,
    /// How far it has gone round.
    round_rad: f64,
}

impl Default for Operator {
    fn default() -> Self {
        Self {
            controls: PlayControls::new(0.0),
            film: Film::default(),
            faces_rad: None,
            round_rad: 0.0,
        }
    }
}

/// Which way something faces, as a compass heading.
fn faces(rotation: ow_math::Quat, frame: LocalFrame) -> f64 {
    let ahead = frame.direction_to_local((rotation * -Vec3::Z).as_dvec3());
    ahead.x.atan2(-ahead.z)
}

/// How far along the line from one place to another the first car, or something else as large,
/// is that is not filmed itself, in metres, if there is one.
pub(super) fn large_thing_between(seen: &Seen, from: Geodetic, to: Geodetic) -> Option<f64> {
    let (from, to) = (from.to_ecef(), to.to_ecef());
    let way = to - from;
    let hits = seen.entities.iter().filter_map(|thing| {
        let (Appearance::Figure { size, .. } | Appearance::Primitive { size, .. }) =
            &thing.appearance
        else {
            return None;
        };
        if thing.id == seen.own || size.x.max(size.z) < LARGE_M {
            return None;
        }
        // The line goes through a box if it is between all three pairs of its sides at once.
        let turned = thing.transform.rotation.inverse();
        let start = turned * (from - thing.transform.translation).as_vec3();
        let along = turned * way.as_vec3();
        let half = *size * 0.5 + Vec3::splat(CLEAR_OF_M);
        let (mut enters, mut leaves) = (0.0_f32, 1.0_f32);
        for ((start, along), half) in
            (start.to_array().into_iter().zip(along.to_array())).zip(half.to_array())
        {
            let along = if along.abs() < 1e-6 { 1e-6 } else { along };
            let (one, other) = ((-half - start) / along, (half - start) / along);
            enters = enters.max(one.min(other));
            leaves = leaves.min(one.max(other));
        }
        (enters <= leaves).then(|| f64::from(enters) * way.length())
    });
    hits.min_by(f64::total_cmp)
}

impl Operator {
    /// Begins a shot: nothing of the one before is left.
    pub(crate) fn begin(&mut self) {
        *self = Self::default();
    }

    /// Whether a pointer button is held to look around.
    pub(crate) fn is_looking(&self) -> bool {
        self.controls.is_looking()
    }

    /// Turns the camera of a shot as the player asks.
    pub(crate) fn turn(
        &mut self,
        shot: &mut Shot,
        looks: &[InputEvent],
        steering: crate::Steering,
        elapsed_s: f64,
    ) {
        self.controls.aim_at(0.0, shot.pitch_rad, shot.away_m);
        self.controls.steer(crate::Steering {
            turn_rad: steering.turn_rad,
            tilt_rad: steering.tilt_rad,
            ..Default::default()
        });
        self.controls.handle(looks, elapsed_s);
        let rig = self.controls.rig();
        shot.turn_rad = wrap_angle(shot.turn_rad + rig.heading_rad);
        shot.pitch_rad = rig.pitch_rad;
        shot.away_m = rig.distance_m;
    }

    /// Where the camera is for what there is to see, `film_s` seconds of the film after it
    /// was last asked.
    pub(crate) fn sight(
        &mut self,
        shot: &Shot,
        seen: &Seen,
        film_s: f64,
        room: &CameraRoom<'_>,
    ) -> Option<Sight> {
        let followed = seen.followed()?;
        let feet = Geodetic::from_ecef(followed.transform.translation);
        let frame = LocalFrame::at(feet);
        let now_rad = faces(followed.transform.rotation, frame);
        let held_rad = *self.faces_rad.get_or_insert(now_rad);
        let share = 1.0 - (-film_s.max(0.0) / TURNS_WITH_S).exp();
        let faces_rad = wrap_angle(held_rad + wrap_angle(now_rad - held_rad) * share);
        self.faces_rad = Some(faces_rad);
        let mut middle = feet;
        middle.height_m += LOOKS_AT_M;
        let middle_m = middle.to_ecef();
        let looking_from = |(at, heading_rad, pitch_rad): (Geodetic, f64, f64)| Sight {
            at,
            heading_rad,
            pitch_rad,
            focus_m: at.to_ecef().distance(middle_m),
        };
        match shot.angle {
            Angle::Stands if shot.stand.is_some() => {
                let at = Geodetic::from_ecef(shot.stand?);
                let to = LocalFrame::at(at).to_local(middle_m);
                let (heading_rad, pitch_rad) = (to.x.atan2(-to.z), to.y.atan2(to.x.hypot(to.z)));
                return Some(looking_from((at, heading_rad, pitch_rad)));
            }
            Angle::Beside => {
                let ahead = (followed.transform.rotation * -Vec3::Z).as_dvec3();
                // Whoever films stands clear of parked cars as well as of walls.
                let wall_m = |from, to| {
                    (room.wall_m)(from, to).or_else(|| large_thing_between(seen, from, to))
                };
                let room = CameraRoom {
                    wall_m: &wall_m,
                    ..*room
                };
                if let Some(sight) = self.film.view(middle, ahead, &room) {
                    return Some(looking_from(sight));
                }
            }
            Angle::Round => self.round_rad += ROUND_RAD_S * film_s.max(0.0),
            _ => {}
        }
        let (kind, heading_rad) = match shot.angle {
            // What they see turns as fast as they do.
            Angle::Eyes => (CameraKind::FirstPerson, now_rad),
            _ => (CameraKind::ThirdPerson, faces_rad + self.round_rad),
        };
        let heading_rad = wrap_angle(heading_rad + shot.turn_rad);
        (self.controls).aim_at(heading_rad, shot.pitch_rad, shot.away_m);
        self.controls.sit(kind);
        let view = self.controls.view(&followed.transform, seen.activity, room);
        Some(looking_from(view))
    }
}
