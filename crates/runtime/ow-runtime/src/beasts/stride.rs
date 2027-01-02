//! How four legs step at a walk, a trot and a gallop.

/// How long the legs of the horse are whose strides the numbers here are of, in metres. A
/// smaller animal takes shorter strides, and changes its gait at a lower speed: at that at
/// which its legs swing as they do on the horse.
pub(crate) const HORSE_LEG_M: f32 = 1.16;
/// Between these speeds a walk becomes a trot, and a trot a gallop, in metres per second.
const TROTS_M_S: (f32, f32) = (2.1, 2.7);
const GALLOPS_M_S: (f32, f32) = (5.0, 6.5);
/// How long a stride is at a walk, a trot and a gallop, in metres.
const STRIDES_M: [f32; 3] = [1.7, 2.6, 5.6];
/// How far the legs swing at each, in radians each way.
const SWINGS_RAD: [f32; 3] = [0.36, 0.42, 0.68];
/// How far the knees bend as the legs come forward, in radians.
const BENDS_RAD: [f32; 3] = [0.7, 1.1, 1.35];
/// Slower than this the legs come to rest, in metres per second.
const STEPS_FROM_M_S: f32 = 0.8;

/// The way an animal goes on its legs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    /// It walks, trots and gallops.
    Gallops,
    /// It walks, and flees in bounds off all four feet at once, as a mule deer does.
    Stots,
    /// It hops, both hind feet together, at any speed.
    Hops,
}

/// When in a stride each leg is set down at a walk, at a trot and at a gallop, as a share of
/// the stride: the hind and the fore leg of the left side, then those of the right.
pub(crate) fn set_down(way: Way) -> [[f32; 3]; 4] {
    match way {
        Way::Gallops => [
            [0.0, 0.0, 0.0],
            [0.25, 0.5, 0.45],
            [0.5, 0.5, 0.12],
            [0.75, 1.0, 0.6],
        ],
        Way::Stots => [
            [0.0, 0.0, 0.0],
            [0.25, 0.5, 0.04],
            [0.5, 0.5, 0.02],
            [0.75, 1.0, 0.06],
        ],
        Way::Hops => [[0.0; 3], [0.62; 3], [0.0; 3], [0.68; 3]],
    }
}

/// How an animal strides at a speed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Stride {
    /// How far it is from a walk to a trot and from there to a gallop, each 0 to 1.
    trots: f32,
    pub(crate) gallops: f32,
    /// How long it is, in metres.
    pub(crate) long_m: f32,
    /// How far the legs swing each way, and the knees bend, in radians.
    pub(crate) swing_rad: f32,
    pub(crate) bend_rad: f32,
}

impl Stride {
    /// The stride of an animal with legs of `leg_m` metres at `speed_m_s`.
    pub(crate) fn of(way: Way, leg_m: f32, speed_m_s: f32) -> Self {
        let smaller = leg_m / HORSE_LEG_M;
        let as_horse_m_s = speed_m_s / smaller.sqrt();
        let share = |(from, to): (f32, f32)| ((as_horse_m_s - from) / (to - from)).clamp(0.0, 1.0);
        let (trots, gallops) = if way == Way::Hops {
            (1.0, 1.0)
        } else {
            (share(TROTS_M_S), share(GALLOPS_M_S))
        };
        let moves = (as_horse_m_s / STEPS_FROM_M_S).clamp(0.0, 1.0);
        let mut stride = Self {
            trots,
            gallops,
            long_m: 0.0,
            swing_rad: 0.0,
            bend_rad: 0.0,
        };
        stride.long_m = stride.at(STRIDES_M) * smaller;
        stride.swing_rad = stride.at(SWINGS_RAD) * moves;
        if way == Way::Hops {
            // Short hops when it goes slowly.
            let short = (as_horse_m_s / GALLOPS_M_S.1).clamp(0.3, 1.0);
            stride.long_m *= short;
            stride.swing_rad *= short;
        }
        stride.bend_rad = stride.at(BENDS_RAD) * moves;
        stride
    }

    /// Something that is one thing at a walk, another at a trot and another at a gallop, at
    /// this stride.
    pub(crate) fn at(&self, [walk, trot, gallop]: [f32; 3]) -> f32 {
        let before = walk + (trot - walk) * self.trots;
        before + (gallop - before) * self.gallops
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_animals_take_shorter_strides_and_gallop_sooner() {
        let at = |leg_m, speed_m_s| Stride::of(Way::Gallops, leg_m, speed_m_s);
        assert!(at(0.4, 3.0).long_m < at(1.16, 3.0).long_m);
        assert!(at(0.4, 4.5).gallops > 0.9 && at(1.16, 4.5).gallops == 0.0);
        assert_eq!(at(0.4, 0.0).swing_rad, 0.0);
    }

    #[test]
    fn a_rabbit_sets_both_hind_feet_down_at_once() {
        let [hind, _, other, _] = set_down(Way::Hops);
        assert_eq!(hind, other);
        let slow = Stride::of(Way::Hops, 0.12, 0.4).long_m;
        assert!(slow < Stride::of(Way::Hops, 0.12, 8.0).long_m);
    }
}
