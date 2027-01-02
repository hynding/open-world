//! Bodies that fall limp, and how they get back on their feet.

use crate::BodyPlan;
use ow_math::{Transform, Vec3};
use ow_rules::rule_struct;

rule_struct! {
    /// How bodies fall when what holds them up is gone.
    pub struct RagdollRules under "ragdoll" {
        /// 1 has people and animals who are knocked down fall limb by
        /// limb where the physics can join bodies; 0 lays them down stiff.
        enabled: 1.0,
        /// The most bodies that lie limp at once; the rest go down stiff.
        most: 6.0,
        /// What a person weighs, in kilograms.
        person_kg: 75.0,
        /// How much a body grips what it slides over, 0 to about 1.
        friction: 0.8,
        /// How quickly swinging limbs come to rest, per second.
        damping: 1.5,
        /// A body whose trunk is slower than this has come to rest, in
        /// metres per second.
        still_m_s: 0.35,
        /// How long it must be that slow, in seconds.
        still_for_s: 0.3,
        /// A body that has not come to rest after this long is taken to
        /// have, in seconds.
        longest_s: 12.0,
        /// The fastest a body is ever thrown, in metres per second.
        most_m_s: 30.0,
    }
}

impl BodyPlan {
    /// Where each part is on a body standing at `feet`, facing its -Z.
    pub fn standing(&self, feet: &Transform) -> Vec<Transform> {
        self.limbs
            .iter()
            .map(|limb| Transform {
                translation: feet.translation + (feet.rotation * limb.middle_m).as_dvec3(),
                rotation: feet.rotation,
                ..*feet
            })
            .collect()
    }

    /// Where each part is on the way from lying as `lying` says to standing
    /// at `feet`, with `share` of the way done, 0 to 1. The joints hold all
    /// the way. A list that is not of this body's parts gives it standing.
    pub fn getting_up(&self, lying: &[Transform], feet: &Transform, share: f64) -> Vec<Transform> {
        let mut poses = self.standing(feet);
        if lying.len() != poses.len() {
            return poses;
        }
        let share = share.clamp(0.0, 1.0);
        let done = share * share * (3.0 - 2.0 * share);
        let turned = done as f32;
        if let (Some(trunk), Some(lay)) = (poses.first_mut(), lying.first()) {
            trunk.translation = lay.translation + (trunk.translation - lay.translation) * done;
            trunk.rotation = lay.rotation.slerp(trunk.rotation, turned);
        }
        for link in &self.links {
            let (Some(from), Some(from_lay), Some(to_lay)) = (
                poses.get(link.from).copied(),
                lying.get(link.from),
                lying.get(link.to),
            ) else {
                continue;
            };
            // On a standing body every part is turned the same way.
            let bent = from_lay.rotation.inverse() * to_lay.rotation;
            let rotation = from.rotation * bent.slerp(ow_math::Quat::IDENTITY, turned);
            let arm = |part: usize| -> Vec3 {
                self.limbs
                    .get(part)
                    .map_or(Vec3::ZERO, |limb| link.at_m - limb.middle_m)
            };
            let joint = from.translation + (from.rotation * arm(link.from)).as_dvec3();
            if let Some(to) = poses.get_mut(link.to) {
                to.rotation = rotation;
                to.translation = joint - (rotation * arm(link.to)).as_dvec3();
            }
        }
        poses
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::{DVec3, Quat};

    fn joints_hold(plan: &BodyPlan, poses: &[Transform]) {
        for link in &plan.links {
            let at = |part: usize| {
                poses[part].translation
                    + (poses[part].rotation * (link.at_m - plan.limbs[part].middle_m)).as_dvec3()
            };
            let apart = at(link.from).distance(at(link.to));
            assert!(apart < 1e-3, "{link:?} is {apart} m apart");
        }
    }

    #[test]
    fn someone_getting_up_stays_in_one_piece_and_ends_on_their_feet() {
        let plan = BodyPlan::person(Vec3::new(0.5, 1.8, 0.27), 75.0);
        let feet = Transform::from_translation(DVec3::new(4.0, 2.0, -3.0))
            .with_rotation(Quat::from_axis_angle(Vec3::Y, 0.7));
        joints_hold(&plan, &plan.standing(&feet));
        // Lying: the trunk on its back and every other part bent.
        let mut lying = plan.standing(&feet);
        lying[0].rotation = Quat::from_axis_angle(Vec3::X, 1.5);
        lying[0].translation = DVec3::new(3.0, 2.1, -3.5);
        for (index, pose) in lying.iter_mut().enumerate().skip(1) {
            pose.rotation = Quat::from_axis_angle(Vec3::Z, 0.2 * index as f32);
        }
        for step in 0..=10 {
            let poses = plan.getting_up(&lying, &feet, f64::from(step) / 10.0);
            joints_hold(&plan, &poses);
        }
        let start = plan.getting_up(&lying, &feet, 0.0);
        assert!(start[0].translation.distance(lying[0].translation) < 1e-6);
        let end = plan.getting_up(&lying, &feet, 1.0);
        for (pose, wanted) in end.iter().zip(plan.standing(&feet)) {
            assert!(pose.translation.distance(wanted.translation) < 1e-3);
        }
    }
}
