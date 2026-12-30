//! The number on a bus. Buses of every line are painted alike, but for a shade of red too
//! faint to see that says which line it is, so that a bus is sent as any other figure.

/// What buses are painted.
const PAINT: [f32; 4] = [0.02, 0.32, 0.36, 1.0];
/// How much more red there is for each number.
const RED_EACH: f32 = 0.000_5;

/// The paint of a bus with a number on its front, or without.
pub(crate) fn bus_paint(number: Option<u8>) -> [f32; 4] {
    let [r, g, b, a] = PAINT;
    [r + f32::from(number.unwrap_or(0)) * RED_EACH, g, b, a]
}

/// The number on a bus of a paint, also when soot has darkened it.
pub(crate) fn number_of_bus([r, g, ..]: [f32; 4]) -> Option<u8> {
    let red = r / g.max(1e-6) * PAINT[1] - PAINT[0];
    let number = (red / RED_EACH).round();
    (1.0..=99.0).contains(&number).then_some(number as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bus_shows_its_number_as_new_and_as_a_wreck() {
        assert_eq!(number_of_bus(bus_paint(None)), None);
        for number in 1..=99 {
            let paint = bus_paint(Some(number));
            assert_eq!(number_of_bus(paint), Some(number));
            assert_eq!(number_of_bus(paint.map(|share| share * 0.35)), Some(number));
        }
    }
}
