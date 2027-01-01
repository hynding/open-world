//! How each model is put together, by what it is for.

pub(crate) mod attire;
pub(crate) mod backyard;
pub(crate) mod balls;
pub(crate) mod beach_service;
pub(crate) mod bits;
pub(crate) mod building_site;
pub(crate) mod burrows;
pub(crate) mod children;
pub(crate) mod civic;
pub(crate) mod decor;
pub(crate) mod dockside;
pub(crate) mod dress;
pub(crate) mod dwelling;
pub(crate) mod exercise;
pub(crate) mod feast;
pub(crate) mod fixtures;
pub(crate) mod food;
pub(crate) mod food_carts;
pub(crate) mod fountains;
pub(crate) mod gadgets;
pub(crate) mod gates;
pub(crate) mod gear;
pub(crate) mod harbor;
pub(crate) mod home;
pub(crate) mod house;
pub(crate) mod kerb;
pub(crate) mod larder;
pub(crate) mod leisure;
pub(crate) mod living;
pub(crate) mod lounging;
pub(crate) mod machines;
pub(crate) mod monuments;
pub(crate) mod music;
pub(crate) mod outdoors;
pub(crate) mod pantry;
pub(crate) mod parkland;
pub(crate) mod pastimes;
pub(crate) mod patio;
pub(crate) mod pavement;
pub(crate) mod pier;
pub(crate) mod play;
pub(crate) mod porch;
pub(crate) mod public;
pub(crate) mod quayside;
pub(crate) mod roadworks;
pub(crate) mod rooms;
pub(crate) mod rooms_bath;
pub(crate) mod rooms_play;
pub(crate) mod rooms_show;
pub(crate) mod rooms_work;
pub(crate) mod sand;
pub(crate) mod sand_play;
pub(crate) mod sculptures;
pub(crate) mod serving;
pub(crate) mod shed;
pub(crate) mod shelf;
pub(crate) mod shiphouse;
pub(crate) mod shore_finds;
pub(crate) mod sidewalk;
pub(crate) mod site_kit;
pub(crate) mod smallcraft;
pub(crate) mod statues_beasts;
pub(crate) mod statues_people;
pub(crate) mod strand;
pub(crate) mod street;
pub(crate) mod street_posts;
pub(crate) mod street_pots;
pub(crate) mod street_seats;
pub(crate) mod sweets_and_drinks;
pub(crate) mod tools;
pub(crate) mod trade;
pub(crate) mod trade_carts;
pub(crate) mod wear;
pub(crate) mod wilds;
pub(crate) mod workshop;
pub(crate) mod workshop_kit;
pub(crate) mod worktop;
pub(crate) mod world_food;
pub(crate) mod yard;

use crate::solid::{Color, Rim, Solid};
use ow_math::Vec3;

/// Black rubber, as on grips and wheels.
pub(crate) const RUBBER: Color = [0.02, 0.02, 0.024, 1.0];
/// Bare steel.
pub(crate) const STEEL: Color = [0.42, 0.43, 0.45, 1.0];
/// Dark iron.
pub(crate) const IRON: Color = [0.07, 0.075, 0.085, 1.0];
/// Pale wood.
pub(crate) const WOOD: Color = [0.52, 0.34, 0.17, 1.0];
/// White plastic and paper.
pub(crate) const WHITE: Color = [0.82, 0.82, 0.8, 1.0];

/// A place in metres: to the right, up and toward the hand.
pub(crate) fn at(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Adds a shape turned about an upright axis through the origin.
pub(crate) fn lathe(it: &mut Solid, rims: &[Rim], sides: u32, color: Color) {
    it.turned((Vec3::ZERO, Vec3::Y), rims, sides, color);
}

/// Adds a shape turned about an axis that goes from a place away from the hand.
pub(crate) fn lying(it: &mut Solid, from: Vec3, rims: &[Rim], sides: u32, color: Color) {
    it.turned((from, -Vec3::Z), rims, sides, color);
}
