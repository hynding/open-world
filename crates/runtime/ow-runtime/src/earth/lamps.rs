//! The light of the street lamps nearest the eye.
//!
//! Every lamp of the streets is drawn lit after dark, with the ground
//! under it, as part of its tile. The few nearest the eye are given real
//! lights as well, so that people, cars and walls that pass under them are
//! lit. So are the rooms of the nearest shops,
//! houses with open doors and landmarks, tunnels, and the stages of bands.

use crate::ClientPorts;
use crate::earth::built::BuiltLayer;
use crate::earth::drains::DrainLayer;
use crate::earth::landmarks::LandmarkLayer;
use crate::earth::terrain::TerrainLayer;
use ow_geo::Geodetic;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{LightDesc, LightHandle, LightKind, RenderPort};
use ow_session::SupplyNews;
use ow_sky::SkyLight;

/// The lamps are lit when the sun is lower than this, in radians: a
/// little before it sets.
const LIT_BELOW_RAD: f64 = 0.03;
/// How many lamps have a real light at one time.
const LIGHTS: usize = 6;
/// How far from the eye a lamp may be to have a real light, in metres.
const WITHIN_M: f64 = 90.0;
/// How many rooms of shops have a real light at one time, and how far from
/// the eye they may be, in metres.
const ROOM_LIGHTS: usize = 4;
const ROOMS_WITHIN_M: f64 = 30.0;
/// How many shops shine through their windows on the pavement at night with a real light, how
/// far from the eye they may be, in metres, how strong that is, in lumens, and how far it
/// reaches, in metres.
const WINDOW_LIGHTS: usize = 4;
const WINDOWS_WITHIN_M: f64 = 60.0;
const WINDOW_LUMENS: f32 = 3_600.0;
const WINDOW_REACH_M: f32 = 9.0;
/// The same for the rooms of landmarks, which are larger.
const HALL_LIGHTS: usize = 3;
const HALLS_WITHIN_M: f64 = 60.0;
/// The same for the lamps players and mods put down, and how strong and wide the light of one
/// is, in lumens and in metres.
const PLACED_LIGHTS: usize = 4;
const PLACED_WITHIN_M: f64 = 40.0;
const PLACED_LUMENS: f32 = 1_500.0;
const PLACED_REACH_M: f32 = 9.0;
/// The lamps of tunnels, which burn day and night: how many have a real light at one time,
/// how far from the eye they may be, in metres, how strong the light of one is at night,
/// in lumens, how many times that it is under a bright sky, so that nobody drives out of
/// the day into the dark, how far it reaches, in metres, and its colour.
const TUNNEL_LIGHTS: usize = 5;
const TUNNELS_WITHIN_M: f64 = 70.0;
const TUNNEL_LUMENS: f32 = 9_000.0;
const TUNNEL_DAY_TIMES: f32 = 45.0;
const TUNNEL_REACH_M: f32 = 24.0;
/// The same of the lamps under the covers in the streets.
const DRAINS_WITHIN_M: f64 = 150.0;
const DRAIN_LIGHTS: usize = 5;
const DRAIN_LUMENS: f32 = 2_200.0;
/// How many times as much they give by day, to an eye that is used to daylight.
const DRAIN_DAY_TIMES: f32 = 400.0;
const DRAIN_REACH_M: f32 = 22.0;
/// What whoever is down there carries to see by between the lamps: its light as a share of
/// that of a lamp, and how far it reaches, in metres.
const CARRIED_SHARE: f32 = 1.2;
const CARRIED_REACH_M: f32 = 16.0;
const TUNNEL_COLOR: [f32; 3] = [1.0, 0.88, 0.7];
/// How far under a lamp of a tunnel its light starts, in metres.
const UNDER_CEILING_M: f64 = 0.5;
/// Rooms have windows and open doors, tall ones in landmarks. What comes in
/// through them under a bright sky is this many times the light of their
/// lamps, in this colour, with the power on or off.
const DAYLIGHT_TIMES: f32 = 100.0;
const DAYLIGHT_COLOR: [f32; 3] = [1.0, 0.97, 0.92];
/// The light of a bright sky, in lux.
const BRIGHT_SKY_LUX: f32 = 20_000.0;
/// How far an eye in such a room opens under a bright sky, in stops, for a
/// room by day is far darker than the street; and how long it takes most
/// of the way, in seconds.
const EYE_OPENS_STOPS: f32 = 2.2;
const EYE_OPENS_S: f32 = 0.6;
/// The same in the shadow of a building, where only the sky gives light: less,
/// and slower, or driving past houses would flicker.
const EYE_OPENS_IN_SHADE_STOPS: f32 = 1.8;
const EYE_OPENS_IN_SHADE_S: f32 = 2.0;
/// The sunlight whose shade is as dark as that, in lux.
const BRIGHT_SUN_LUX: f32 = 60_000.0;
/// How strong the light of a room is, in lumens, how far it reaches, in
/// metres, and its colour, as linear red, green and blue.
const ROOM_LUMENS: f32 = 2_500.0;
const ROOM_REACH_M: f32 = 11.0;
const ROOM_COLOR: [f32; 3] = [1.0, 0.86, 0.66];
/// The colour of the light in a bar, in the same, and how many times as strong as that of
/// another room it is.
const BAR_COLOR: [f32; 3] = [1.0, 0.56, 0.26];
const BAR_TIMES: f32 = 0.85;
/// The lights of a stage: where each is from the ground under its middle, in
/// metres with the open side towards -Z, and its colour. They hang from the
/// front of the roof and light the band and the crowd.
const STAGE_LIGHTS: [(Vec3, [f32; 3]); 2] = [
    (Vec3::new(-2.0, 4.3, -2.6), [1.0, 0.42, 0.2]),
    (Vec3::new(2.0, 4.3, -2.6), [0.5, 0.42, 1.0]),
];
/// How strong each is, in lumens, and how far it reaches, in metres.
const STAGE_LUMENS: f32 = 9_000.0;
const STAGE_REACH_M: f32 = 18.0;
/// How far the eye moves before the nearest lamps are looked for again,
/// in metres.
const LOOK_AGAIN_M: f64 = 2.0;
/// How far around the eye the lamps are counted that light the sky, in metres, and how
/// many there are in the middle of a town.
const LIGHT_SKY_WITHIN_M: f64 = 900.0;
const TOWN_LAMPS: usize = 160;
/// How long the eye takes to see most of a change of them in the sky, in seconds.
const SKY_DARKENS_S: f64 = 4.0;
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
    supply: SupplyNews,
    /// How many lamps of the streets burn around the eye, as a share of what there are
    /// in the middle of a town, and the same as the sky shows it.
    burning: f64,
    town: f64,
    /// How far the eye has opened indoors, in stops, once it has looked.
    opened: Option<f32>,
    /// How long it takes most of the way there and back, in seconds.
    opens_s: f32,
}

/// What is over an eye.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Overhead {
    /// The open sky, with whatever sun there is.
    Sky,
    /// The sky, with a building before the sun.
    Shade,
    /// The ceiling of a room.
    Room,
}

/// What has lamps.
pub(crate) struct Lit<'a> {
    /// The streets, shops and houses, if there are any.
    pub(crate) built: Option<&'a mut BuiltLayer>,
    /// The ground, with the tunnels under it, if there is any.
    pub(crate) tunnels: Option<&'a TerrainLayer>,
    /// The landmarks.
    pub(crate) landmarks: &'a LandmarkLayer,
    /// The stages of bands, wherever they are.
    pub(crate) stages: &'a [Transform],
    /// The lights of the garlands of a festival that are near.
    pub(crate) garlands: Vec<LightDesc>,
    /// The storm drains that somebody is in.
    pub(crate) drains: &'a DrainLayer,
}

/// The lights of the stages near an eye.
fn stage_lights(stages: &[Transform], eye: DVec3) -> impl Iterator<Item = LightDesc> {
    let near = stages
        .iter()
        .filter(move |stage| stage.translation.distance(eye) < WITHIN_M);
    near.flat_map(|stage| {
        STAGE_LIGHTS.map(|(from, color)| LightDesc {
            kind: LightKind::Point {
                power_lumens: STAGE_LUMENS,
                range_m: STAGE_REACH_M,
            },
            color,
            transform: Transform::from_translation(stage.transform_point(from)),
            shadows_to_m: 0.0,
            mask: None,
        })
    })
}

/// How bright the sky is, from 0 to 1.
fn bright(sky: &SkyLight) -> f32 {
    (sky.ambient_lux / BRIGHT_SKY_LUX).clamp(0.0, 1.0)
}

fn room_light_at(lamp: DVec3) -> LightDesc {
    LightDesc {
        kind: LightKind::Point {
            power_lumens: ROOM_LUMENS,
            range_m: ROOM_REACH_M,
        },
        color: ROOM_COLOR,
        transform: Transform::from_translation(lamp),
        shadows_to_m: 0.0,
        mask: None,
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
        shadows_to_m: 0.0,
        mask: None,
    }
}

impl StreetLamps {
    /// Lights what is `lit` for an eye at `eye`, in Earth-centred
    /// metres, in the light of `sky` there and with the power on or not.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        lit: Lit<'_>,
        eye: DVec3,
        sky: &SkyLight,
        supply: &SupplyNews,
    ) {
        let render = ports.render.as_mut();
        let power = !supply.is_all_dark;
        let on = power && sky.sun_by_light_rad() < LIT_BELOW_RAD;
        let Lit {
            built,
            landmarks,
            tunnels,
            stages,
            garlands,
            drains,
        } = lit;
        let Some(built) = built else {
            return self.place(render, &[]);
        };
        built.light_streets(render, on, &supply.dark);
        self.frames += 1;
        let moved = self
            .looked_from
            .is_none_or(|from| from.distance(eye) > LOOK_AGAIN_M);
        let same = on == self.on && *supply == self.supply;
        if same && !moved && self.frames < LOOK_EVERY_FRAMES {
            return;
        }
        self.on = on;
        self.supply.clone_from(supply);
        (self.looked_from, self.frames) = (Some(eye), 0);
        // The lamps of a room and the daylight in it come from the same
        // places.
        let daylight = DAYLIGHT_TIMES * bright(sky);
        let is_lit = |at: DVec3| supply.has_power_at(Geodetic::from_ecef(at));
        // How many times as strong as its lamps a room is lit, and in what colour.
        let room_at = |at: DVec3, is_bar: bool| {
            let (of_lamp, color_of_lamp) = if is_bar {
                (BAR_TIMES, BAR_COLOR)
            } else {
                (1.0, ROOM_COLOR)
            };
            let lamp = if is_lit(at) { of_lamp } else { 0.0 };
            let times = lamp + daylight;
            let color = [0, 1, 2].map(|channel: usize| {
                let both = color_of_lamp[channel] * lamp + DAYLIGHT_COLOR[channel] * daylight;
                both / times.max(f32::MIN_POSITIVE)
            });
            (times, color)
        };
        let burning = if on {
            built.lamps_near(eye, LIGHT_SKY_WITHIN_M, TOWN_LAMPS).len()
        } else {
            0
        };
        self.burning = burning as f64 / TOWN_LAMPS as f64;
        let halls = landmarks
            .room_lights_near(eye, HALLS_WITHIN_M, HALL_LIGHTS)
            .into_iter()
            .map(|(at, light)| {
                let (times, color) = room_at(at, false);
                LightDesc {
                    kind: LightKind::Point {
                        power_lumens: light.lumens * times,
                        range_m: light.reach_m,
                    },
                    color,
                    ..room_light_at(at)
                }
            });
        let in_tunnels = tunnels
            .filter(|_| power)
            .map(|ground| ground.tunnel_lamps_near(eye, TUNNELS_WITHIN_M, TUNNEL_LIGHTS))
            .unwrap_or_default()
            .into_iter()
            .filter(|lamp| is_lit(*lamp))
            .map(|lamp| LightDesc {
                kind: LightKind::Point {
                    power_lumens: TUNNEL_LUMENS * (1.0 + (TUNNEL_DAY_TIMES - 1.0) * bright(sky)),
                    range_m: TUNNEL_REACH_M,
                },
                color: TUNNEL_COLOR,
                transform: Transform::from_translation(
                    lamp - lamp.normalize_or(DVec3::Y) * UNDER_CEILING_M,
                ),
                shadows_to_m: 0.0,
                mask: None,
            });
        // The lamps in the storm drains burn as weakly by day as by night, and the eye is used
        // to the one or the other.
        let lamps_below = drains.lamps_near(eye, DRAINS_WITHIN_M, DRAIN_LIGHTS);
        let carried = drains
            .holds(eye)
            .then_some((eye, CARRIED_SHARE, CARRIED_REACH_M));
        let in_drains = (lamps_below.into_iter().map(|at| (at, 1.0, DRAIN_REACH_M)))
            .chain(carried)
            .map(|(lamp, share, range_m)| LightDesc {
                kind: LightKind::Point {
                    power_lumens: share
                        * DRAIN_LUMENS
                        * (1.0 + (DRAIN_DAY_TIMES - 1.0) * bright(sky)),
                    range_m,
                },
                color: TUNNEL_COLOR,
                transform: Transform::from_translation(lamp),
                shadows_to_m: 0.0,
                mask: None,
            });
        // The lamps among what players and mods put down.
        let most = if on { PLACED_LIGHTS } else { 0 };
        let placed = landmarks
            .library_lamps_near(eye, PLACED_WITHIN_M, most)
            .into_iter()
            .map(|at| LightDesc {
                kind: LightKind::Point {
                    power_lumens: PLACED_LUMENS,
                    range_m: PLACED_REACH_M,
                },
                color: COLOR,
                ..room_light_at(at)
            });
        // The rooms come first, so that one whose light the renderer has no
        // room for is that of a street lamp.
        let rooms = built.rooms_near(eye, ROOMS_WITHIN_M, ROOM_LIGHTS);
        let most = if on { WINDOW_LIGHTS } else { 0 };
        let windows = built.shops_shine_near(eye, WINDOWS_WITHIN_M, most, &supply.dark);
        let lamps = built.lamps_near(eye, WITHIN_M, LIGHTS);
        let lights: Vec<LightDesc> = rooms
            .into_iter()
            .map(|(lamp, is_bar)| {
                let (times, color) = room_at(lamp, is_bar);
                LightDesc {
                    kind: LightKind::Point {
                        power_lumens: ROOM_LUMENS * times,
                        range_m: ROOM_REACH_M,
                    },
                    color,
                    ..room_light_at(lamp)
                }
            })
            .chain(halls)
            .chain(placed)
            .chain(in_tunnels)
            .chain(in_drains)
            .chain(stage_lights(if on { stages } else { &[] }, eye))
            .chain(garlands)
            .chain(lamps.into_iter().map(light_at))
            .chain(windows.into_iter().map(|at| LightDesc {
                kind: LightKind::Point {
                    power_lumens: WINDOW_LUMENS,
                    range_m: WINDOW_REACH_M,
                },
                ..room_light_at(at)
            }))
            .collect();
        self.place(render, &lights);
    }

    /// How much light the lamps of the streets give the sky, 0 to 1, `seconds` after the
    /// last time.
    pub(crate) fn lights_the_sky(&mut self, seconds: f64) -> f64 {
        let step = 1.0 - (-seconds.max(0.0) / SKY_DARKENS_S).exp();
        self.town += (self.burning - self.town) * step;
        self.town
    }

    /// How far an eye with that over it has opened after `seconds` more, in
    /// stops: some way in a room by day, less in the shade of a building and not
    /// at all under the sun, of which clouds leave the share `sun_left` where the eye is.
    pub(crate) fn eye_opens(
        &mut self,
        over: Overhead,
        (sky, sun_left): (&SkyLight, f32),
        seconds: f64,
    ) -> f32 {
        // Under cloud or a low sun the shade is hardly darker than the rest.
        let sunny = (sky.sun_lux * sun_left / BRIGHT_SUN_LUX).clamp(0.0, 1.0);
        let wanted = bright(sky)
            * match over {
                Overhead::Sky => 0.0,
                Overhead::Shade => EYE_OPENS_IN_SHADE_STOPS * sunny,
                Overhead::Room => EYE_OPENS_STOPS,
            };
        if over != Overhead::Sky {
            self.opens_s = match over {
                Overhead::Room => EYE_OPENS_S,
                _ => EYE_OPENS_IN_SHADE_S,
            };
        }
        let still = (-(seconds.max(0.0) as f32) / self.opens_s.max(EYE_OPENS_S)).exp();
        let opened = self
            .opened
            .map_or(wanted, |opened| wanted + (opened - wanted) * still);
        self.opened = Some(opened);
        opened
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
