//! Models that are put down in a room, or hung in one: to be seen, and as what they stop.

use crate::goods::take_off;
use crate::home::{Placed, add_box};
use crate::interior::{Standing, touch};
use crate::mesh::{BuiltMesh, Site, linear};
use ow_math::DVec3;
use ow_math::polygon::holds_point;
use ow_props::Prop;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// A model and its main colour, as sRGB.
pub(crate) type Look = (Prop, [u8; 3]);

/// A model in its place in a room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Put {
    /// What it is.
    pub(crate) look: Look,
    /// The middle of its foot, and the way its front looks, one metre long.
    pub(crate) at: Plan,
    pub(crate) front: Plan,
    /// How high its foot is over the building's base, in metres.
    pub(crate) foot_m: f64,
}

impl Put {
    /// How wide, how high and how deep it is, in metres.
    pub(crate) fn size_m(&self) -> (f64, f64, f64) {
        let size = self.look.0.size_m();
        (f64::from(size.x), f64::from(size.y), f64::from(size.z))
    }

    /// The place so far to its right, seen from behind it, and so far to its front.
    fn beside(&self, right_m: f64, ahead_m: f64) -> Plan {
        (
            self.at.0 + self.front.1 * right_m + self.front.0 * ahead_m,
            self.at.1 - self.front.0 * right_m + self.front.1 * ahead_m,
        )
    }

    /// The corners of the floor it takes, or of a place so much wider on every side.
    pub(crate) fn ring(&self, more_m: f64) -> Standing {
        let (wide_m, _, deep_m) = self.size_m();
        let half = (wide_m * 0.5 + more_m, deep_m * 0.5 + more_m);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(right, ahead): Plan| self.beside(right * half.0, ahead * half.1))
    }

    /// Whether all of it is in a room with these corners and on nothing that is `taken`.
    pub(crate) fn fits(&self, outline: &[Plan], taken: &[Standing], more_m: f64) -> bool {
        let ring = self.ring(more_m);
        ring.iter().all(|corner| holds_point(outline, *corner))
            && !taken.iter().any(|taken| touch(taken, &ring))
    }

    /// Adds its model without what is `gone` of what comes off it, one bit each.
    pub(crate) fn add_seen(&self, mesh: &mut BuiltMesh, site: &Site, gone: u32) {
        let (prop, color) = self.look;
        let mut solid = prop.solid(linear(color, 1.0));
        take_off(&mut solid, gone);
        mesh.model(&solid, &|at| self.world(site, at));
    }

    /// Where a place of its model is, in Earth-centred metres.
    pub(crate) fn world(&self, site: &Site, [right, up, back]: [f32; 3]) -> DVec3 {
        let at = self.beside(f64::from(right), -f64::from(back));
        site.world(at.0, at.1, self.foot_m + f64::from(up))
    }

    /// Adds a box as large as it is: what it stops, and what is seen of it from afar.
    pub(crate) fn add_boxed(&self, mesh: &mut BuiltMesh, site: &Site) {
        let (wide_m, high_m, deep_m) = self.size_m();
        let placed = Placed {
            foot: self.at,
            along: (self.front.1, -self.front.0),
            into: self.front,
        };
        let sizes = (
            (-wide_m * 0.5, wide_m * 0.5),
            (-deep_m * 0.5, deep_m * 0.5),
            (self.foot_m, self.foot_m + high_m),
        );
        add_box(mesh, site, &placed, sizes, linear(self.look.1, 1.0));
    }
}
