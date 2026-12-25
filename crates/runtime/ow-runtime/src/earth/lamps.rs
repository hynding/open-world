//! The light of the street lamps nearest the eye.
//!
//! Every lamp of the streets is drawn lit after dark, with the ground
//! under it, as part of its tile. The few nearest the eye are given real
//! lights as well, so that people, cars and walls that pass under them are
//! lit. So are the rooms of the nearest shops.

use crate::ClientPorts;
use crate::earth::built::BuiltLayer;
use ow_math::{DVec3, Transform};
use ow_port_render::{LightDesc, LightHandle, LightKind, RenderPort};

/// The lamps are lit when the sun is lower than this, in radians: a
/// little before it sets.
const LIT_BELOW_RAD: f64 = 0.03;
/// How many lamps have a real light at one time.
const LIGHTS: usize = 6;
/// How far from the eye a lamp may be to have a real light, in metres.
const WITHIN_M: f64 = 90.0;
/// How many rooms of shops have a real light at one time, and how far from
/// the eye they may be, in metres.
const ROOM_LIGHTS: usize = 2;
const ROOMS_WITHIN_M: f64 = 30.0;
/// How strong the light of a room is, in lumens, how far it reaches, in
/// metres, and its colour, as linear red, green and blue.
const ROOM_LUMENS: f32 = 2_500.0;
const ROOM_REACH_M: f32 = 11.0;
const ROOM_COLOR: [f32; 3] = [1.0, 0.86, 0.66];
/// How far the eye moves before the nearest lamps are looked for again,
/// in metres.
const LOOK_AGAIN_M: f64 = 2.0;
/// How often they are looked for when the eye stays, in frames: tiles
/// arrive and lamps come down meanwhile.
const LOOK_EVERY_FRAMES: u32 = 30;
/// How strong the light of one is, in lumens.
const POWER_LUMENS: f32 = 6_000.0;
/// How far the light of one reaches, in metres.
const REACH_M: f32 = 26.0;
/// How far under the lamp its light starts, in metres, to be clear of it.
const UNDER_LAMP_M: f64 = 0.25;
/// The colour of the light, as linear red, green and blue: a warm white.
const COLOR: [f32; 3] = [1.0, 0.72, 0.38];

/// The real lights of the street lamps near the eye.
#[derive(Debug, Default)]
pub(crate) struct StreetLamps {
    lights: Vec<LightHandle>,
    looked_from: Option<DVec3>,
    frames: u32,
    on: bool,
}

fn room_light_at(lamp: DVec3) -> LightDesc {
    LightDesc {
        kind: LightKind::Point {
            power_lumens: ROOM_LUMENS,
            range_m: ROOM_REACH_M,
        },
        color: ROOM_COLOR,
        transform: Transform::from_translation(lamp),
        casts_shadows: false,
    }
}

fn light_at(lamp: DVec3) -> LightDesc {
    let down = lamp.normalize_or(DVec3::Y) * -UNDER_LAMP_M;
    LightDesc {
        kind: LightKind::Point {
            power_lumens: POWER_LUMENS,
            range_m: REACH_M,
        },
        color: COLOR,
        transform: Transform::from_translation(lamp + down),
        casts_shadows: false,
    }
}

impl StreetLamps {
    /// Lights the streets of `built` for an eye at `eye`, in Earth-centred
    /// metres, with the sun `sun_rad` radians above the horizon there and
    /// the power on or not.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        built: Option<&mut BuiltLayer>,
        eye: DVec3,
        sun_rad: f64,
        power: bool,
    ) {
        let render = ports.render.as_mut();
        let on = power && sun_rad < LIT_BELOW_RAD;
        let Some(built) = built else {
            return self.place(render, &[]);
        };
        built.light_streets(render, on);
        self.frames += 1;
        let moved = self
            .looked_from
            .is_none_or(|from| from.distance(eye) > LOOK_AGAIN_M);
        if on == self.on && !moved && self.frames < LOOK_EVERY_FRAMES {
            return;
        }
        (self.on, self.looked_from, self.frames) = (on, Some(eye), 0);
        // The rooms come first, so that one whose light the renderer has no
        // room for is that of a street lamp.
        let rooms = built.rooms_near(eye, ROOMS_WITHIN_M, ROOM_LIGHTS);
        let lamps = built.lamps_near(eye, WITHIN_M, LIGHTS);
        let lights: Vec<LightDesc> = rooms
            .into_iter()
            .map(room_light_at)
            .chain(lamps.into_iter().map(light_at))
            .collect();
        self.place(render, &lights);
    }

    /// Has the lights of `lamps` and no others.
    fn place(&mut self, render: &mut dyn RenderPort, lamps: &[LightDesc]) {
        for (index, lamp) in lamps.iter().enumerate() {
            match self.lights.get(index) {
                Some(light) => {
                    let _ = render.update_light(*light, *lamp);
                }
                None => {
                    // A renderer that has no room for another light goes
                    // on with those it has.
                    let Ok(light) = render.spawn_light(*lamp) else {
                        return;
                    };
                    self.lights.push(light);
                }
            }
        }
        for light in self.lights.drain(lamps.len().min(self.lights.len())..) {
            let _ = render.despawn_light(light);
        }
    }
}
