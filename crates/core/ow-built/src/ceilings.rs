//! What hangs from the ceilings of rooms: a lamp of its own for each home and each storey, and
//! in halls a pipe for the air, a smoke alarm, a sign on two wires.

use crate::hall::Hall;
use crate::interior::Standing;
use crate::mesh::{BuiltMesh, Site};
use crate::put_down::{Look, Put};
use ow_math::SeededRng;
use ow_props::Prop;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// How high over the floor everything that hangs ends, in metres: nobody's head touches it.
const CLEAR_M: f64 = 2.1;
/// How far what hangs keeps from walls and stairs, in metres.
const FROM_WALLS_M: f64 = 0.25;
/// How far beside a lamp something else hangs, and the share of lamps that have such a thing by
/// them, in metres.
const BESIDE_M: f64 = 1.7;
const SHARE: f64 = 0.5;

/// What homes have.
const IN_HOMES: &[Look] = &[
    (Prop::RoundLampOnTheCeiling, [221, 215, 203]),
    (Prop::LampWithThreeGlobes, [203, 173, 97]),
    (Prop::CeilingFanWithALamp, [173, 139, 97]),
    (Prop::CrystalChandelier, [212, 181, 105]),
    (Prop::IronRingOfCandles, [63, 60, 56]),
    (Prop::BigTinShade, [89, 139, 124]),
    (Prop::RowOfSmallShades, [206, 89, 69]),
    (Prop::WickerLamp, [203, 170, 124]),
    (Prop::ColouredGlassLamp, [111, 149, 124]),
    (Prop::RowOfSpotlights, [63, 63, 66]),
    (Prop::StarOfBulbs, [212, 181, 105]),
    (Prop::LanternOnAChain, [89, 80, 69]),
    (Prop::DrumOfCloth, [223, 212, 188]),
    (Prop::BareBulbOnACord, [89, 89, 89]),
    (Prop::PetalsOfPaper, [239, 231, 218]),
];
/// What the halls of flats have.
const IN_STAIRWELLS: &[Look] = &[
    (Prop::RoundLampOnTheCeiling, [221, 215, 203]),
    (Prop::LongTubeLamp, [236, 237, 239]),
    (Prop::LanternOnAChain, [89, 80, 69]),
    (Prop::LampWithThreeGlobes, [203, 173, 97]),
    (Prop::BigTinShade, [89, 139, 124]),
    (Prop::SquareOfLight, [239, 240, 241]),
];
/// What is over those who work.
const AT_WORK: &[Look] = &[
    (Prop::LongTubeLamp, [236, 237, 239]),
    (Prop::TwoTubesInACage, [188, 191, 194]),
    (Prop::SquareOfLight, [239, 240, 241]),
    (Prop::RowOfSpotlights, [63, 63, 66]),
];
/// What hangs in hotels, banks and churches.
const FINE: &[Look] = &[
    (Prop::CrystalChandelier, [212, 181, 105]),
    (Prop::IronRingOfCandles, [63, 60, 56]),
    (Prop::LampWithThreeGlobes, [203, 173, 97]),
    (Prop::StarOfBulbs, [212, 181, 105]),
    (Prop::DrumOfCloth, [223, 212, 188]),
];
/// What hangs where people read, look and have their hair cut.
const QUIET: &[Look] = &[
    (Prop::RowOfSmallShades, [206, 89, 69]),
    (Prop::ColouredGlassLamp, [111, 149, 124]),
    (Prop::PetalsOfPaper, [239, 231, 218]),
    (Prop::RowOfSpotlights, [63, 63, 66]),
    (Prop::BigTinShade, [89, 139, 124]),
];
/// What else hangs at work.
const AIR: &[Look] = &[
    (Prop::RoundAirPipe, [212, 215, 218]),
    (Prop::AirOutletInTheCeiling, [239, 240, 240]),
    (Prop::SmokeAlarmAndSprinkler, [236, 235, 231]),
];
/// What else hangs where people ask their way.
const SIGNED: &[Look] = &[
    (Prop::SignOnTwoWires, [89, 149, 105]),
    (Prop::SmokeAlarmAndSprinkler, [236, 235, 231]),
    (Prop::AirOutletInTheCeiling, [239, 240, 240]),
];
/// What else hangs over children.
const GAY: &[Look] = &[
    (Prop::PaperStarsOnThreads, [236, 203, 89]),
    (Prop::BalloonsAtTheCeiling, [203, 63, 63]),
    (Prop::SmokeAlarmAndSprinkler, [236, 235, 231]),
];

/// What a room is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Under {
    /// A room of a home.
    Home,
    /// The hall of a building of flats.
    Stairwell,
    /// A room that everybody walks into.
    Hall(Hall),
}

impl Under {
    /// The lamps it may have, and what may hang beside them.
    fn kinds(self) -> (&'static [Look], &'static [Look]) {
        match self {
            Self::Home => (IN_HOMES, &[]),
            Self::Stairwell => (IN_STAIRWELLS, &[]),
            Self::Hall(Hall::Office | Hall::Gym | Hall::FireStation) => (AT_WORK, AIR),
            Self::Hall(Hall::Clinic) => (AT_WORK, SIGNED),
            Self::Hall(Hall::School) => (AT_WORK, GAY),
            Self::Hall(Hall::Bank | Hall::Hotel) => (FINE, SIGNED),
            Self::Hall(Hall::Church) => (FINE, &[]),
            Self::Hall(Hall::Library | Hall::Gallery | Hall::Salon) => (QUIET, SIGNED),
        }
    }
}

/// A room as it is seen from below: its corners, what of it is open above, and how high its floor
/// and its ceiling are over the building's base, in metres.
pub(crate) struct Overhead<'a> {
    pub(crate) outline: &'a [Plan],
    pub(crate) taken: &'a [Standing],
    pub(crate) heights_m: (f64, f64),
    /// One metre in from its door.
    pub(crate) inward: Plan,
}

impl Overhead<'_> {
    /// Something that hangs from the ceiling at a place, if it has room there.
    fn hung(&self, look: Look, at: Plan) -> Option<Put> {
        let (floor_m, ceiling_m) = self.heights_m;
        let foot_m = ceiling_m - f64::from(look.0.size_m().y);
        let put = Put {
            look,
            at,
            front: (-self.inward.0, -self.inward.1),
            foot_m,
        };
        let is_clear = foot_m - floor_m >= CLEAR_M;
        (is_clear && put.fits(self.outline, self.taken, FROM_WALLS_M)).then_some(put)
    }

    /// What hangs where its `lamps` are and beside them: for each lamp, its model if one has room
    /// there, and what hangs beside it.
    pub(crate) fn hang(
        &self,
        under: Under,
        lamps: &[Plan],
        seed: u64,
    ) -> Vec<(Option<Put>, Option<Put>)> {
        let (kinds, others) = under.kinds();
        let mut rng = SeededRng::new(seed);
        let first = rng.index(kinds.len().max(1));
        // One room has one kind of lamp: the first that has room over people's heads.
        let lamp = kinds.iter().cycle().skip(first).take(kinds.len());
        let lamp = lamp
            .copied()
            .find(|look| lamps.iter().any(|at| self.hung(*look, *at).is_some()));
        lamps
            .iter()
            .map(|at| {
                let hung = lamp.and_then(|look| self.hung(look, *at));
                let (is_wanted, which) = (rng.chance(SHARE), rng.index(others.len().max(1)));
                let beside = (
                    at.0 + self.inward.0 * BESIDE_M,
                    at.1 + self.inward.1 * BESIDE_M,
                );
                let other = others.get(which).filter(|_| is_wanted);
                (hung, other.and_then(|look| self.hung(*look, beside)))
            })
            .collect()
    }

    /// Adds all of that. Gives the lamps that have no model there.
    pub(crate) fn add(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        (under, lamps): (Under, &[Plan]),
        seed: u64,
    ) -> Vec<Plan> {
        let hung = self.hang(under, lamps, seed);
        for put in hung
            .iter()
            .flat_map(|(lamp, other)| [lamp, other])
            .flatten()
        {
            put.add_seen(mesh, site, 0);
        }
        let all = lamps.iter().zip(&hung);
        all.filter(|(_, (lamp, _))| lamp.is_none())
            .map(|(at, _)| *at)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: [Plan; 4] = [(0.0, 0.0), (9.0, 0.0), (9.0, 7.0), (0.0, 7.0)];

    fn overhead(high_m: f64, taken: &[Standing]) -> Overhead<'_> {
        Overhead {
            outline: &ROOM,
            taken,
            heights_m: (0.3, 0.3 + high_m),
            inward: (0.0, 1.0),
        }
    }

    #[test]
    fn nobody_walks_into_a_lamp_and_every_room_has_one() {
        let halls = Hall::ALL.map(Under::Hall);
        for under in [Under::Home, Under::Stairwell].into_iter().chain(halls) {
            for high_m in [2.3, 2.6, 3.4] {
                for seed in 0..40 {
                    let hung = overhead(high_m, &[]).hang(under, &[(4.5, 2.5)], seed);
                    let [(lamp, other)] = hung.as_slice() else {
                        panic!("{under:?}");
                    };
                    assert!(lamp.is_some() || high_m < 2.6, "{under:?} {high_m}");
                    for put in lamp.iter().chain(other) {
                        assert!(put.foot_m - 0.3 >= CLEAR_M);
                        assert!((put.foot_m + put.size_m().1 - 0.3 - high_m).abs() < 1e-6);
                    }
                }
            }
        }
    }

    #[test]
    fn nothing_hangs_over_stairs_and_in_walls() {
        let stairs = [[(4.0, 2.0), (5.0, 2.0), (5.0, 5.0), (4.0, 5.0)]];
        for seed in 0..40 {
            let hung = overhead(3.0, &stairs).hang(Under::Home, &[(4.5, 2.5), (0.1, 3.0)], seed);
            assert!(hung.iter().all(|(lamp, _)| lamp.is_none()), "{hung:?}");
        }
    }
}
