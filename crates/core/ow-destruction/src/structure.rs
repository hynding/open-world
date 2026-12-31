//! What holds a building up, and when that is no longer enough.
//!
//! The walls of a building are thirty-two sections round its outline, and each was built to
//! bear its own share of what is over them. What a lost section bore goes to those that stand
//! nearest on either side, the nearest the most. One that has to bear too much gives way as
//! well ([`overborne`]), and so on round the building: a few holes far apart do nothing, and as
//! many side by side bring a small house down.
//!
//! A large building stands on wings, each on its own sections. One that has lost too many of
//! them comes down by itself, sooner beside one that is down already, for that pulls at it, and
//! once most of them are down the rest follows, a wing at a time
//! ([`StructureRules::next_wing`]).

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
        /// comes down a wing at a time.
        whole_up_to_m: 10.0,
        /// Up to this large a floor it does too, in square metres.
        whole_up_to_m2: 700.0,
        /// How long a section that bears too much holds, in seconds.
        gives_way_after_s: 0.35,
        /// 1 lets the wings of large buildings come down; 0 has them stand on what is left.
        frames_fall: 1.0,
        /// The share of its own walls that a wing falls without, 0 to 1.
        wing_falls_without: 0.6,
        /// How much smaller that share is for each wing beside it that is down.
        wing_pulls: 0.12,
        /// The share of its wings that a large building falls without, 0 to 1.
        frame_falls_without: 0.6,
        /// How long a wing that has lost too much holds, in seconds.
        wing_gives_way_after_s: 1.8,
        /// How far a building that falls, or a wing of it, strikes those beside it, in metres
        /// for each metre of its height.
        strikes_share: 0.25,
        /// The pressure of a blast that breaks a timber wall, in kilopascals.
        timber_kpa: 22.0,
        /// The same for a masonry wall.
        masonry_kpa: 38.0,
        /// The ground speed at which half the small timber buildings fall in an earthquake, in
        /// metres per second.
        quake_timber_m_s: 5.0,
        /// The same for small masonry buildings.
        quake_masonry_m_s: 2.6,
        /// The same at which half the large buildings lose a wing.
        quake_frame_m_s: 7.5,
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

    /// Whether the wings of large buildings come down.
    pub fn lets_wings_fall(&self) -> bool {
        self.enabled >= 0.5 && self.frames_fall >= 0.5
    }

    /// Which wing of a large building comes down next, if any does, when it has lost the
    /// sections `lost`, one bit each. `wings` has for each the sections it stands on and the
    /// wings beside it, one bit each.
    pub fn next_wing(&self, wings: &[(u32, u32)], lost: u32) -> Option<usize> {
        if !self.lets_wings_fall() {
            return None;
        }
        let is_down = |sections: u32| lost & sections == sections;
        let down = (0_u32..)
            .zip(wings)
            .filter(|(_, (sections, _))| is_down(*sections))
            .fold(0_u32, |all, (number, _)| all | 1 << number);
        let share_down = f64::from(down.count_ones()) / wings.len().max(1) as f64;
        let rest_follows = share_down >= self.frame_falls_without;
        let overdue = |(sections, beside): &(u32, u32)| {
            let share =
                f64::from((lost & sections).count_ones()) / f64::from(sections.count_ones().max(1));
            let pulls = f64::from((beside & down).count_ones());
            let is_pulled_along = rest_follows && pulls > 0.0;
            let least = (self.wing_falls_without - self.wing_pulls * pulls).max(0.0);
            // One that has lost nothing holds, whatever is beside it.
            let over = share - least;
            (is_pulled_along || (share > 0.0 && over >= -1e-9))
                .then_some(over + if is_pulled_along { 1.0 } else { 0.0 })
        };
        wings
            .iter()
            .enumerate()
            .filter(|(_, (sections, _))| !is_down(*sections))
            .filter_map(|(number, wing)| Some((number, overdue(wing)?)))
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
            .map(|(number, _)| number)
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

    /// Six wings in two rows of three, each on four sections and the last two on more.
    fn six() -> Vec<(u32, u32)> {
        let beside = [0b1010, 0b10101, 0b100010, 0b10001, 0b101010, 0b10100];
        let sections = (0..6).map(|number| run(4) << (number * 4));
        sections.zip(beside).collect()
    }

    /// Which wings come down one after another once `lost` is gone.
    fn falls(rules: &StructureRules, wings: &[(u32, u32)], mut lost: u32) -> Vec<usize> {
        let mut order = Vec::new();
        while let Some(next) = rules.next_wing(wings, lost) {
            order.push(next);
            lost |= wings[next].0;
        }
        order
    }

    #[test]
    fn a_wing_falls_alone_and_most_of_them_take_the_rest_along() {
        let (rules, wings) = (StructureRules::default(), six());
        assert_eq!(falls(&rules, &wings, run(2)), Vec::<usize>::new());
        assert_eq!(falls(&rules, &wings, run(3)), vec![0]);
        // One that has lost half its walls stands alone and not between two that are down.
        assert_eq!(falls(&rules, &wings, 0b11 << 4), Vec::<usize>::new());
        assert_eq!(
            falls(&rules, &wings, run(4) | 0b11 << 4 | run(4) << 8),
            vec![1]
        );
        // Four of six are down: so is the rest, one by one.
        let mut all = falls(&rules, &wings, run(16));
        all.sort_unstable();
        assert_eq!(all, vec![4, 5]);
        let off = StructureRules {
            frames_fall: 0.0,
            ..rules
        };
        assert_eq!(off.next_wing(&wings, run(3)), None);
        assert_eq!(rules.next_wing(&[], run(3)), None);
    }
}
