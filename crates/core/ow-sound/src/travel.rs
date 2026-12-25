//! What the way from a sound to an ear does to it.

/// How fast sound goes through mild air, in metres per second.
pub const SPEED_OF_SOUND_M_S: f64 = 343.0;
/// What the air itself takes from an ordinary sound, in decibels a metre.
const AIR_DB_M: f32 = 0.005;
/// How far away the air has taken everything above 16 kHz, in metres.
const DULLS_FROM_M: f32 = 40.0;
/// The most that the air leaves of a sound, in hertz.
const CLEAREST_HZ: f32 = 16_000.0;
/// The least it leaves, however far off: thunder still rumbles.
const DULLEST_HZ: f32 = 250.0;

/// How loud something is some metres away, in decibels, given how loud it is
/// a metre away. It falls by 6 dB for each doubling, and a little more for
/// the air.
pub fn level_at_db(level_db: f32, distance_m: f32) -> f32 {
    let distance_m = distance_m.max(1.0);
    level_db - 20.0 * distance_m.log10() - AIR_DB_M * distance_m
}

/// The pitch above which the air has taken what there was of a sound by the
/// time it has come some metres, in hertz. High notes tire first.
pub fn clear_below_hz(distance_m: f32) -> f32 {
    (CLEAREST_HZ * (DULLS_FROM_M / distance_m.max(DULLS_FROM_M)).powf(0.8))
        .clamp(DULLEST_HZ, CLEAREST_HZ)
}

/// How long a sound takes to come some metres, in seconds.
pub fn delay_s(distance_m: f64) -> f64 {
    distance_m.max(0.0) / SPEED_OF_SOUND_M_S
}

/// How loud two sounds that have nothing to do with each other are together,
/// in decibels.
pub fn louder_together_db(a_db: f32, b_db: f32) -> f32 {
    let (most, least) = (a_db.max(b_db), a_db.min(b_db));
    if !least.is_finite() {
        return most;
    }
    most + 10.0 * (1.0 + 10.0_f32.powf((least - most) / 10.0)).log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sound_is_quieter_duller_and_later_with_distance() {
        assert_eq!(level_at_db(80.0, 0.2), level_at_db(80.0, 1.0));
        let doubled = level_at_db(80.0, 10.0) - level_at_db(80.0, 20.0);
        assert!((6.0..6.2).contains(&doubled), "{doubled}");
        assert_eq!(clear_below_hz(5.0), CLEAREST_HZ);
        assert!(clear_below_hz(400.0) < 3_000.0 && clear_below_hz(400.0) > 2_000.0);
        assert_eq!(clear_below_hz(1e6), DULLEST_HZ);
        assert!((delay_s(1_000.0) - 2.9).abs() < 0.1);
        let two = louder_together_db(60.0, 60.0);
        assert!((two - 63.0).abs() < 0.05, "{two}");
        assert_eq!(louder_together_db(60.0, f32::NEG_INFINITY), 60.0);
    }
}
