//! What holds a building up, and when that is no longer enough.
//!
//! The walls of a building are thirty-two sections round its outline, and each was built to
//! bear its own share of what is over them. What a lost section bore goes to those that stand
//! nearest on either side, the nearest the most. One that has to bear too much gives way as
//! well ([`overborne`]), and so on round the building: a few holes far apart do nothing, and as
//! many side by side bring a small house down.

use crate::material::Material;
use ow_rules::rule_struct;

/// How many sections the walls of a building have.
const SECTIONS: u32 = 32;
/// The shares of what a lost section bore, on each side, that the nearest sections standing
/// there take.
const PASSED_ON: [f64; 3] = [0.25, 0.15, 0.1];

rule_struct! {
    /// How buildings come down.
    pub struct StructureRules under "structure" {
        /// 1 lets buildings fall; 0 has them stand however many of their walls are gone.
        enabled: 1.0,
        /// How many times its own share a section of a timber wall bears before it gives way.
        timber_bears: 2.4,
        /// The same for a masonry wall.
        masonry_bears: 2.1,
        /// The share of its walls that a building falls without, 0 to 1, wherever they were.
        falls_without: 0.45,
        /// Up to this high a building falls whole, in metres. A higher one has a frame, and
        /// loses only what stood on the walls it lost.
        whole_up_to_m: 10.0,
        /// Up to this large a floor it does too, in square metres.
        whole_up_to_m2: 700.0,
        /// How long a section that bears too much holds, in seconds.
        gives_way_after_s: 0.35,
        /// The pressure of a blast that breaks a timber wall, in kilopascals.
        timber_kpa: 22.0,
        /// The same for a masonry wall.
        masonry_kpa: 38.0,
        /// The ground speed at which half the small timber buildings fall in an earthquake, in
        /// metres per second.
        quake_timber_m_s: 5.0,
        /// The same for small masonry buildings.
        quake_masonry_m_s: 2.6,
        /// How long nobody must have been near a building that lies in a heap for it to be
        /// built again, in seconds; negative leaves it lying for ever.
        rebuilt_s: 1200.0,
    }
}

impl StructureRules {
    /// How many times its share a section of a wall made of `material` bears.
    pub fn bears(&self, material: Material) -> f64 {
        match material {
            Material::Wood => self.timber_bears,
            _ => self.masonry_bears,
        }
    }

    /// The pressure that breaks a wall made of `material`, in kilopascals.
    pub fn breaks_kpa(&self, material: Material) -> f64 {
        match material {
            Material::Wood => self.timber_kpa,
            _ => self.masonry_kpa,
        }
    }

    /// The ground speed at which half the buildings with walls of `material` fall, in metres
    /// per second.
    pub fn falls_at_m_s(&self, material: Material) -> f64 {
        match material {
            Material::Wood => self.quake_timber_m_s,
            _ => self.quake_masonry_m_s,
        }
    }

    /// Whether a building so high, in metres, over so large a floor, in square metres, falls
    /// whole when it falls.
    pub fn falls_whole(&self, height_m: f64, floor_m2: f64) -> bool {
        self.enabled >= 0.5 && height_m <= self.whole_up_to_m && floor_m2 <= self.whole_up_to_m2
    }

    /// Whether a building without the sections `lost`, one bit each, falls.
    pub fn is_down(&self, lost: u32) -> bool {
        self.enabled >= 0.5
            && f64::from(lost.count_ones()) >= f64::from(SECTIONS) * self.falls_without.max(0.0)
    }
}

/// The sections, one bit each, that have to bear more than `bears` times their own share once
/// those of `lost` are gone. A wall that has lost nothing holds.
pub fn overborne(lost: u32, bears: f64) -> u32 {
    let is_lost = |section: u32| lost & 1 << (section % SECTIONS) != 0;
    if lost == 0 || lost == u32::MAX {
        return 0;
    }
    let mut borne = [1.0_f64; SECTIONS as usize];
    for gone in (0..SECTIONS).filter(|section| is_lost(*section)) {
        for way in [1, SECTIONS - 1] {
            let standing = (1..SECTIONS)
                .map(|step| (gone + step * way) % SECTIONS)
                .filter(|section| !is_lost(*section));
            for (section, share) in standing.zip(PASSED_ON) {
                if let Some(borne) = borne.get_mut(section as usize) {
                    *borne += share;
                }
            }
        }
    }
    (0..SECTIONS)
        .zip(borne)
        .filter(|(section, borne)| !is_lost(*section) && *borne > bears)
        .fold(0, |all, (section, _)| all | 1 << section)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many sections side by side.
    fn run(count: u32) -> u32 {
        ((1_u64 << count) - 1) as u32
    }

    /// How many sections are gone once nothing more gives way.
    fn settled(mut lost: u32, bears: f64) -> u32 {
        loop {
            let more = overborne(lost, bears);
            if more == 0 {
                return lost.count_ones();
            }
            lost |= more;
        }
    }

    #[test]
    fn a_few_holes_hold_and_a_wide_gap_goes_on_round_the_house() {
        let rules = StructureRules::default();
        let timber = rules.bears(Material::Wood);
        for count in 0..=5 {
            assert_eq!(settled(run(count), timber), count);
        }
        let down = settled(run(6), timber);
        assert!(down as f64 >= 32.0 * rules.falls_without, "{down}");
        // Masonry is heavier for what it bears.
        assert!(settled(run(5), rules.bears(Material::Masonry)) > 5);
    }

    #[test]
    fn holes_far_apart_do_less_than_as_many_side_by_side() {
        let apart = 1 | 1 << 5 | 1 << 11 | 1 << 16 | 1 << 21 | 1 << 27;
        assert_eq!(settled(apart, 2.4), 6);
        assert!(settled(run(6), 2.4) > 6);
    }

    #[test]
    fn what_is_lost_passes_on_all_that_it_bore() {
        let shared: f64 = PASSED_ON.iter().sum();
        assert!((shared * 2.0 - 1.0).abs() < 1e-12);
        // The section on either side of a gap bears the most, wherever it is.
        for turn in 0..32 {
            let gap = run(4).rotate_left(turn);
            let most = overborne(gap, 1.9);
            assert_eq!(most, (1_u32 << 4 | 1 << 31).rotate_left(turn));
        }
        assert_eq!(overborne(u32::MAX, 0.0), 0);
    }

    #[test]
    fn only_small_buildings_fall_whole_and_none_when_that_is_off() {
        let rules = StructureRules::default();
        assert!(rules.falls_whole(6.0, 150.0));
        assert!(!rules.falls_whole(30.0, 150.0) && !rules.falls_whole(6.0, 4_000.0));
        assert!(rules.is_down(run(16)) && !rules.is_down(run(8)));
        let off = StructureRules {
            enabled: 0.0,
            ..rules
        };
        assert!(!off.falls_whole(6.0, 150.0) && !off.is_down(u32::MAX));
    }
}
