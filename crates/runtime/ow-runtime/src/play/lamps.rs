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
}

impl Shows {
    /// Everything a light may show.
    const ALL: [Self; 6] = [
        Self::new(Some(Lamp::Red), false),
        Self::new(Some(Lamp::Red), true),
        Self::new(Some(Lamp::Yellow), false),
        Self::new(Some(Lamp::Green), false),
        Self::new(Some(Lamp::Green), true),
        Self::new(None, false),
    ];

    /// A lamp, and whether people may walk.
    pub(crate) const fn new(lamp: Option<Lamp>, walk: bool) -> Self {
        Self { lamp, walk }
    }
}

/// The colour a light is given for what it shows. The figure draws the
/// lamp of that colour lit.
pub(crate) fn lamp_color(shows: Shows) -> [f32; 4] {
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
