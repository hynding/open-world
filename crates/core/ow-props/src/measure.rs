//! How large the models come out, worked out once for each.

use crate::{Color, Prop, Solid};
use ow_math::Vec3;
use std::sync::OnceLock;

/// A colour to make a model in when only its shape matters.
const ANY: Color = [0.5, 0.5, 0.5, 1.0];

/// What a model takes up, and what it takes to draw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measure {
    /// The lowest corner of the box round it, from its own origin, in metres.
    pub low: Vec3,
    /// The highest.
    pub high: Vec3,
    /// How many triangles it has.
    pub triangles: usize,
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
            }
        };
        let kept = MEASURES.get(usize::from(self.number()));
        kept.map_or_else(made, |kept| *kept.get_or_init(made))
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
