//! How large the models come out, worked out once for each.

use crate::{Color, Prop, Solid};
use ow_math::Vec3;
use std::sync::OnceLock;

/// A colour to make a model in when only its shape matters.
const ANY: Color = [0.13, 0.27, 0.61, 1.0];

/// What a model takes up, and what it takes to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measure {
    /// The lowest corner of the box round it, from its own origin, in metres.
    pub low: Vec3,
    /// The highest.
    pub high: Vec3,
    /// How many triangles it has.
    pub triangles: usize,
    /// The middle of what shines on it while it is lit, from its own origin, in metres. `None`
    /// for what has no lamp.
    pub glow: Option<Vec3>,
}

impl Prop {
    /// How large the model is as it is made.
    pub fn measure(self) -> Measure {
        static MEASURES: [OnceLock<Measure>; Prop::ALL.len()] =
            [const { OnceLock::new() }; Prop::ALL.len()];
        let made = || {
            let solid = self.solid(ANY);
            let (low, high) = solid.bounds();
            Measure {
                low,
                high,
                triangles: solid.triangle_count(),
                glow: self.glow_of(&solid),
            }
        };
        let kept = MEASURES.get(usize::from(self.number()));
        kept.map_or_else(made, |kept| *kept.get_or_init(made))
    }

    /// The middle of the box round what shines of it, made in [`ANY`].
    fn glow_of(self, solid: &Solid) -> Option<Vec3> {
        let corners = solid.positions.iter().zip(&solid.colors);
        let shining = corners.filter(|(_, color)| self.shines(**color, ANY));
        let bounds = shining.map(|(at, _)| (Vec3::from_array(*at), Vec3::from_array(*at)));
        let (low, high) = bounds.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
        Some((low + high) * 0.5)
    }

    /// The model in a colour that does not matter, kept from the first time on: for what looks
    /// at its shape again and again.
    pub fn shape(self) -> &'static Solid {
        static SHAPES: [OnceLock<Solid>; Prop::ALL.len()] =
            [const { OnceLock::new() }; Prop::ALL.len()];
        static NONE: Solid = Solid {
            positions: Vec::new(),
            normals: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        };
        let kept = SHAPES.get(usize::from(self.number()));
        kept.map_or(&NONE, |kept| kept.get_or_init(|| self.solid(ANY)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_shines_of_a_lamp_is_within_it() {
        for prop in Prop::ALL {
            let it = prop.measure();
            assert_eq!(it.glow.is_some(), prop.has_lamp(), "{}", prop.word());
            if let Some(glow) = it.glow {
                assert!(glow.min(it.high).max(it.low) == glow, "{}", prop.word());
            }
        }
        let floor_lamp = Prop::FloorLamp.measure();
        assert!(floor_lamp.glow.unwrap().y > floor_lamp.high.y * 0.7);
    }
}
