//! The colours by which a client knows what a traffic light shows.

use ow_traffic::Lamp;

/// The colour of a light that shows nothing, for want of power.
const NO_LAMP: [f32; 4] = [0.05, 0.05, 0.05, 1.0];

/// What a traffic light shows the drivers and the people on foot by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(crate) struct Shows {
    /// The lamp for drivers, or nothing without power.
    pub(crate) lamp: Option<Lamp>,
    /// Whether people on foot may set off: with a red lamp across the road it stands on,
    /// with a green one across the road beside it.
    pub(crate) walk: bool,
    /// The arrow for those who turn left from a lane of their own, where there is one: dark as
    /// red, since the lamp counts for them then.
    pub(crate) arrow: Option<Lamp>,
}

impl Shows {
    /// Everything a light may show.
    const ALL: [Self; 16] = [
        Self::new(Some(Lamp::Red), false),
        Self::new(Some(Lamp::Red), true),
        Self::new(Some(Lamp::Yellow), false),
        Self::new(Some(Lamp::Green), false),
        Self::new(Some(Lamp::Green), true),
        Self::new(None, false),
        Self::new(Some(Lamp::Red), false).with_arrow(Some(Lamp::Red)),
        Self::new(Some(Lamp::Red), true).with_arrow(Some(Lamp::Red)),
        Self::new(Some(Lamp::Yellow), false).with_arrow(Some(Lamp::Red)),
        Self::new(Some(Lamp::Green), false).with_arrow(Some(Lamp::Red)),
        Self::new(Some(Lamp::Green), true).with_arrow(Some(Lamp::Red)),
        Self::new(None, false).with_arrow(Some(Lamp::Red)),
        Self::new(Some(Lamp::Red), false).with_arrow(Some(Lamp::Yellow)),
        Self::new(Some(Lamp::Red), false).with_arrow(Some(Lamp::Green)),
        Self::new(Some(Lamp::Green), false).with_arrow(Some(Lamp::Yellow)),
        Self::new(Some(Lamp::Green), false).with_arrow(Some(Lamp::Green)),
    ];

    /// A lamp, and whether people may walk.
    pub(crate) const fn new(lamp: Option<Lamp>, walk: bool) -> Self {
        Self {
            lamp,
            walk,
            arrow: None,
        }
    }

    /// The same with an arrow, or without one.
    pub(crate) const fn with_arrow(mut self, arrow: Option<Lamp>) -> Self {
        self.arrow = arrow;
        self
    }
}

/// The colour a light is given for what it shows. The figure draws the
/// lamp of that colour lit.
pub(crate) fn lamp_color(shows: Shows) -> [f32; 4] {
    if let Some(arrow) = shows.arrow {
        // Every one of these is a mark of its own, well apart from the others.
        let step = |lamp: Lamp| match lamp {
            Lamp::Red => 0.2,
            Lamp::Yellow => 0.4,
            Lamp::Green => 0.6,
        };
        let walk = if shows.walk { 0.6 } else { 0.2 };
        return [shows.lamp.map_or(0.8, step), step(arrow), walk, 1.0];
    }
    match (shows.lamp, shows.walk) {
        (Some(Lamp::Red), false) => [1.0, 0.08, 0.05, 1.0],
        (Some(Lamp::Red), true) => [1.0, 0.08, 0.5, 1.0],
        (Some(Lamp::Yellow), _) => [1.0, 0.75, 0.05, 1.0],
        (Some(Lamp::Green), false) => [0.05, 1.0, 0.35, 1.0],
        (Some(Lamp::Green), true) => [0.05, 1.0, 0.85, 1.0],
        (None, _) => NO_LAMP,
    }
}

/// What a light of such a colour shows.
pub(crate) fn shown_by(color: [f32; 4]) -> Shows {
    // Colours are sent in steps, so the nearest is meant.
    let off = |shows: Shows| -> f32 {
        lamp_color(shows)
            .iter()
            .zip(color)
            .map(|(a, b)| (a - b) * (a - b))
            .sum()
    };
    Shows::ALL
        .into_iter()
        .min_by(|a, b| off(*a).total_cmp(&off(*b)))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_is_known_by_its_colour_after_it_was_rounded() {
        for shows in Shows::ALL {
            let sent = lamp_color(shows).map(|part| (part * 31.0).round() / 31.0);
            assert_eq!(shown_by(sent), shows);
        }
    }
}
