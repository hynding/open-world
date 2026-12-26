//! What parts a body has and how they are joined.

use ow_math::Vec3;

/// What a part of a body is, for whoever draws it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LimbKind {
    /// A head with a face on its -Z side.
    Head,
    /// The part the others hang from.
    Trunk,
    /// What a person's legs hang from.
    Hips,
    /// An arm from the shoulder to the elbow.
    UpperArm,
    /// An arm from the elbow down, with the hand.
    Forearm,
    /// A leg from the hip to the knee.
    Thigh,
    /// A leg from the knee down, with the foot.
    Shin,
    /// Any other part.
    Limb,
}

/// The colour of a part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tone {
    /// The body's own colour, darkened by this share: 1 leaves it as it is.
    Own(f32),
    /// Bare skin.
    Skin,
}

/// One rigid part of a body.
///
/// Places are for the body standing on the origin and facing -Z: X to its
/// right, Y up, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limb {
    /// What it is.
    pub kind: LimbKind,
    /// Where its middle is, in metres.
    pub middle_m: Vec3,
    /// Its size along each axis, in metres.
    pub size_m: Vec3,
    /// Its share of the body's mass, 0 to 1.
    pub mass_share: f32,
    /// Its colour.
    pub tone: Tone,
}

/// How a joint bends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Bend {
    /// A ball in a socket: how far it swings from the axis and how far it
    /// twists about it, in radians.
    Ball {
        /// The axis at rest.
        axis: Vec3,
        /// The most it swings, in radians.
        swing_rad: f32,
        /// The most it twists either way, in radians.
        twist_rad: f32,
    },
    /// A hinge about an axis, with the least and the most it turns, in
    /// radians.
    Hinge {
        /// The axis of the hinge.
        axis: Vec3,
        /// The least it turns, in radians.
        least_rad: f32,
        /// The most it turns, in radians.
        most_rad: f32,
    },
}

/// A joint between two parts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    /// The part it hangs from, by its place in the plan's list.
    pub from: usize,
    /// The part that hangs, by its place in the plan's list.
    pub to: usize,
    /// Where the joint is on the standing body, in metres.
    pub at_m: Vec3,
    /// How it bends.
    pub bend: Bend,
}

/// The parts of a body and its joints. The first part is its trunk.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyPlan {
    /// What the whole body weighs, in kilograms.
    pub mass_kg: f32,
    /// The parts.
    pub limbs: Vec<Limb>,
    /// The joints. There is one fewer than there are parts, so everything
    /// hangs together.
    pub links: Vec<Link>,
}

/// The two sides of a body, as a sign on X: left, then right.
const SIDES: [f32; 2] = [-1.0, 1.0];

fn limb(kind: LimbKind, middle: [f32; 3], size: [f32; 3], mass_share: f32, tone: Tone) -> Limb {
    Limb {
        kind,
        middle_m: Vec3::from_array(middle),
        size_m: Vec3::from_array(size),
        mass_share,
        tone,
    }
}

fn ball(axis: Vec3, swing_rad: f32, twist_rad: f32) -> Bend {
    Bend::Ball {
        axis,
        swing_rad,
        twist_rad,
    }
}

impl BodyPlan {
    /// A person of a shoulder width, height and depth in metres, standing
    /// as the person figure does.
    pub fn person(size_m: Vec3, mass_kg: f32) -> Self {
        const TROUSERS: Tone = Tone::Own(0.35);
        const SHIRT: Tone = Tone::Own(1.0);
        let (w, h, l) = (size_m.x, size_m.y, size_m.z);
        let (leg_h, torso_h, head) = (h * 0.47, h * 0.35, h * 0.13);
        // The hips are a third of the torso, the chest the rest.
        let (hips_h, chest_h) = (torso_h * 0.33, torso_h * 0.67);
        let waist = leg_h + hips_h;
        let neck = leg_h + torso_h;
        let mut limbs = vec![
            limb(
                LimbKind::Trunk,
                [0.0, waist + chest_h * 0.5, 0.0],
                [w * 0.9, chest_h, l],
                0.32,
                SHIRT,
            ),
            limb(
                LimbKind::Hips,
                [0.0, leg_h + hips_h * 0.5, 0.0],
                [w * 0.9, hips_h, l],
                0.14,
                SHIRT,
            ),
            limb(
                LimbKind::Head,
                [0.0, neck + head * 0.7, 0.0],
                [head, head * 1.2, head],
                0.08,
                Tone::Skin,
            ),
        ];
        let mut links = vec![
            Link {
                from: 0,
                to: 1,
                at_m: Vec3::new(0.0, waist, 0.0),
                bend: ball(Vec3::Y, 0.6, 0.4),
            },
            Link {
                from: 0,
                to: 2,
                at_m: Vec3::new(0.0, neck, 0.0),
                bend: ball(Vec3::Y, 0.7, 0.9),
            },
        ];
        let (arm_h, arm_y) = (torso_h * 0.45, leg_h + torso_h);
        let shin_h = leg_h * 0.5;
        for side in SIDES {
            let (arm_x, leg_x) = (side * w * 0.58, side * w * 0.2);
            let upper = limbs.len();
            for (kind, part, mass_share) in [
                (LimbKind::UpperArm, 0.5, 0.03),
                (LimbKind::Forearm, 1.5, 0.025),
            ] {
                limbs.push(limb(
                    kind,
                    [arm_x, arm_y - arm_h * part, 0.0],
                    [w * 0.2, arm_h, l * 0.6],
                    mass_share,
                    SHIRT,
                ));
            }
            for (kind, part, mass_share) in
                [(LimbKind::Thigh, 1.5, 0.11), (LimbKind::Shin, 0.5, 0.065)]
            {
                limbs.push(limb(
                    kind,
                    [leg_x, shin_h * part, 0.0],
                    [w * 0.32, shin_h, l * 0.7],
                    mass_share,
                    TROUSERS,
                ));
            }
            links.extend([
                Link {
                    from: 0,
                    to: upper,
                    at_m: Vec3::new(arm_x, arm_y, 0.0),
                    bend: ball(Vec3::Y, 1.9, 0.8),
                },
                // An elbow brings the hand forward.
                Link {
                    from: upper,
                    to: upper + 1,
                    at_m: Vec3::new(arm_x, arm_y - arm_h, 0.0),
                    bend: Bend::Hinge {
                        axis: Vec3::X,
                        least_rad: 0.0,
                        most_rad: 2.3,
                    },
                },
                Link {
                    from: 1,
                    to: upper + 2,
                    at_m: Vec3::new(leg_x, leg_h, 0.0),
                    bend: ball(Vec3::Y, 1.1, 0.4),
                },
                // A knee takes the foot back.
                Link {
                    from: upper + 2,
                    to: upper + 3,
                    at_m: Vec3::new(leg_x, shin_h, 0.0),
                    bend: Bend::Hinge {
                        axis: Vec3::X,
                        least_rad: -2.2,
                        most_rad: 0.0,
                    },
                },
            ]);
        }
        Self {
            mass_kg,
            limbs,
            links,
        }
    }

    /// An animal on four legs, of a width, a height to the top of its head
    /// and a length nose to tail in metres; `legs_share` is how much of its
    /// height its legs are.
    pub fn four_legged(size_m: Vec3, legs_share: f32, mass_kg: f32) -> Self {
        let (w, h, l) = (size_m.x, size_m.y, size_m.z);
        let legs = h * legs_share.clamp(0.2, 0.7);
        let body_h = h * 0.32;
        let mut limbs = vec![
            limb(
                LimbKind::Trunk,
                [0.0, legs + body_h * 0.5, l * 0.02],
                [w, body_h, l * 0.72],
                0.68,
                Tone::Own(1.0),
            ),
            limb(
                LimbKind::Limb,
                [0.0, h * 0.85, -l * 0.42],
                [w * 0.7, h * 0.3, l * 0.2],
                0.12,
                Tone::Own(1.0),
            ),
        ];
        let mut links = vec![Link {
            from: 0,
            to: 1,
            at_m: Vec3::new(0.0, h * 0.74, -l * 0.34),
            bend: ball(Vec3::Z, 0.8, 0.6),
        }];
        for (x, z) in [(-0.3, -0.3), (0.3, -0.3), (-0.3, 0.32), (0.3, 0.32)] {
            links.push(Link {
                from: 0,
                to: limbs.len(),
                at_m: Vec3::new(w * x, legs, l * z),
                bend: ball(Vec3::Y, 0.9, 0.3),
            });
            limbs.push(limb(
                LimbKind::Limb,
                [w * x, legs * 0.5, l * z],
                [w * 0.25, legs, l * 0.1],
                0.05,
                Tone::Own(0.8),
            ));
        }
        Self {
            mass_kg,
            limbs,
            links,
        }
    }

    /// A bird of a wing span, body height and length in metres, its wings
    /// spread as the bird figure's are.
    pub fn bird(size_m: Vec3, mass_kg: f32) -> Self {
        let (w, h, l) = (size_m.x, size_m.y, size_m.z);
        let mut limbs = vec![
            limb(
                LimbKind::Trunk,
                [0.0, h * 0.5, 0.0],
                [w * 0.13, h, l * 0.8],
                0.7,
                Tone::Own(1.0),
            ),
            limb(
                LimbKind::Limb,
                [0.0, h * 0.6, -l * 0.5],
                [w * 0.07, h * 0.6, l * 0.2],
                0.06,
                Tone::Own(0.85),
            ),
        ];
        let mut links = vec![Link {
            from: 0,
            to: 1,
            at_m: Vec3::new(0.0, h * 0.6, -l * 0.4),
            bend: ball(Vec3::Z, 0.8, 0.5),
        }];
        for side in SIDES {
            links.push(Link {
                from: 0,
                to: limbs.len(),
                at_m: Vec3::new(side * w * 0.07, h * 0.75, -l * 0.02),
                bend: ball(Vec3::X, 1.2, 0.4),
            });
            limbs.push(limb(
                LimbKind::Limb,
                [side * w * 0.29, h * 0.75, -l * 0.02],
                [w * 0.42, h * 0.28, l * 0.36],
                0.12,
                Tone::Own(0.8),
            ));
        }
        Self {
            mass_kg,
            limbs,
            links,
        }
    }

    /// How high the middle of the trunk is on the standing body, in metres.
    pub fn trunk_height_m(&self) -> f32 {
        self.limbs.first().map_or(0.0, |trunk| trunk.middle_m.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plans() -> [BodyPlan; 3] {
        [
            BodyPlan::person(Vec3::new(0.5, 1.8, 0.27), 75.0),
            BodyPlan::four_legged(Vec3::new(0.32, 0.62, 0.95), 0.42, 22.0),
            BodyPlan::bird(Vec3::new(1.4, 0.2, 0.62), 1.0),
        ]
    }

    #[test]
    fn a_body_hangs_together_and_weighs_what_it_should() {
        for plan in plans() {
            assert_eq!(plan.links.len() + 1, plan.limbs.len());
            let share: f32 = plan.limbs.iter().map(|limb| limb.mass_share).sum();
            assert!((share - 1.0).abs() < 0.011, "{share}");
            // Every part but the trunk hangs from one before it is reached.
            let mut held = vec![false; plan.limbs.len()];
            held[0] = true;
            for link in &plan.links {
                assert!(held[link.from] && !held[link.to], "{link:?}");
                held[link.to] = true;
            }
            assert!(held.iter().all(|held| *held));
        }
    }

    #[test]
    fn joints_are_where_their_parts_meet() {
        for plan in plans() {
            for link in &plan.links {
                for index in [link.from, link.to] {
                    let limb = plan.limbs[index];
                    let off = link.at_m - limb.middle_m;
                    let half = limb.size_m * 0.5 + Vec3::splat(0.03);
                    // The arms hang beside the chest, not in it.
                    let beside = if index == 0 { limb.size_m.x * 0.2 } else { 0.0 };
                    assert!(
                        off.x.abs() <= half.x + beside
                            && off.y.abs() <= half.y
                            && off.z.abs() <= half.z,
                        "{link:?} is off {limb:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn parts_that_are_not_joined_do_not_overlap() {
        for plan in plans() {
            for (a, first) in plan.limbs.iter().enumerate() {
                for (b, second) in plan.limbs.iter().enumerate().skip(a + 1) {
                    let joined = plan.links.iter().any(|link| {
                        (link.from, link.to) == (a, b) || (link.to, link.from) == (a, b)
                    });
                    let apart = first.middle_m - second.middle_m;
                    let reach = (first.size_m + second.size_m) * 0.5;
                    let overlap = (reach.x - apart.x.abs())
                        .min(reach.y - apart.y.abs())
                        .min(reach.z - apart.z.abs());
                    assert!(joined || overlap < 1e-3, "{first:?} is in {second:?}");
                }
            }
        }
    }
}
