//! How a crowd goes: the closer together people are, the slower each of them walks.

/// How steeply people slow down as they come closer together, in people per square metre, and
/// how many stand in a square metre where nobody gets on any more. Both are from U. Weidmann,
/// "Transporttechnik der Fussgänger", 1993, who fitted them to what 25 earlier studies measured.
const SLOWS_BY_PER_M2: f64 = 1.913;
const STANDS_AT_PER_M2: f64 = 5.4;
/// However close the crowd, it does not stand for good.
const LEAST_PACE: f64 = 0.02;

/// How fast people walk among so many others per square metre, as a share of how fast they
/// walk alone, 0 to 1.
pub fn crowd_pace(people_per_m2: f64) -> f64 {
    if people_per_m2 <= 0.0 {
        return 1.0;
    }
    let room_m2 = 1.0 / people_per_m2 - 1.0 / STANDS_AT_PER_M2;
    (1.0 - (-SLOWS_BY_PER_M2 * room_m2).exp()).clamp(LEAST_PACE, 1.0)
}

/// How much of what lies within `within_m` metres of somebody is on the path they walk on, in
/// square metres: the path reaches `half_wide_m` metres to each side of its middle, and they
/// are `aside_m` metres from there.
pub fn room_round_m2(within_m: f64, half_wide_m: f64, aside_m: f64) -> f64 {
    // What of a circle lies to the left of a line that far right of its middle, but for what
    // is the same for every line.
    let left_of = |right_m: f64| {
        let right_m = right_m.clamp(-within_m, within_m);
        let high_m = (within_m * within_m - right_m * right_m).max(0.0).sqrt();
        right_m * high_m + within_m * within_m * (right_m / within_m.max(1e-9)).asin()
    };
    (left_of(half_wide_m - aside_m) - left_of(-half_wide_m - aside_m)).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_most_people_get_past_where_it_is_neither_empty_nor_full() {
        // By the published curve: 1.34 m/s alone, and at most about 1.2 people per metre of
        // width and second, where there are about 1.75 in a square metre.
        let flow = |people: f64| people * 1.34 * crowd_pace(people);
        let most = (1..540).map(|it| f64::from(it) * 0.01);
        let most = most
            .max_by(|a, b| flow(*a).total_cmp(&flow(*b)))
            .unwrap_or(0.0);
        assert!((most - 1.75).abs() < 0.1, "{most}");
        assert!((flow(most) - 1.22).abs() < 0.03, "{}", flow(most));
        assert_eq!(crowd_pace(0.0), 1.0);
        assert!(crowd_pace(0.2) > 0.99 && crowd_pace(6.0) == LEAST_PACE);
    }

    #[test]
    fn a_path_has_less_room_than_an_open_place() {
        let circle = std::f64::consts::PI * 4.0;
        assert!((room_round_m2(2.0, 50.0, 0.0) - circle).abs() < 1e-9);
        // By the edge of a wide one there is half of it.
        assert!((room_round_m2(2.0, 50.0, 50.0) - circle * 0.5).abs() < 1e-9);
        // A narrow path is nearly a strip.
        assert!((room_round_m2(2.0, 0.1, 0.0) - 0.8).abs() < 0.01);
    }
}
