//! The colours by which a client knows what a traffic light shows.

use ow_traffic::Lamp;

/// The colour of a light that shows nothing, for want of power.
const NO_LAMP: [f32; 4] = [0.05, 0.05, 0.05, 1.0];

/// The colour a light is given for what it shows. The figure draws the
/// lamp of that colour lit.
pub(crate) fn lamp_color(lamp: Option<Lamp>) -> [f32; 4] {
    match lamp {
        Some(Lamp::Red) => [1.0, 0.08, 0.05, 1.0],
        Some(Lamp::Yellow) => [1.0, 0.75, 0.05, 1.0],
        Some(Lamp::Green) => [0.05, 1.0, 0.35, 1.0],
        None => NO_LAMP,
    }
}

/// What a light of such a colour shows, if anything.
pub(crate) fn lamp_of(color: [f32; 4]) -> Option<Lamp> {
    // Colours are sent in steps, so the nearest is meant.
    let off = |lamp: Option<Lamp>| -> f32 {
        lamp_color(lamp)
            .iter()
            .zip(color)
            .map(|(a, b)| (a - b) * (a - b))
            .sum()
    };
    [Some(Lamp::Red), Some(Lamp::Yellow), Some(Lamp::Green), None]
        .into_iter()
        .min_by(|a, b| off(*a).total_cmp(&off(*b)))
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_light_is_known_by_its_colour_after_it_was_rounded() {
        for lamp in [Some(Lamp::Red), Some(Lamp::Yellow), Some(Lamp::Green), None] {
            let sent = lamp_color(lamp).map(|part| (part * 31.0).round() / 31.0);
            assert_eq!(lamp_of(sent), lamp);
        }
    }
}
