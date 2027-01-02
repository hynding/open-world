//! Bodies that fall limp, and how they get back on their feet.

use crate::{BodyPlan, LimbKind};
use ow_math::{DVec3, Quat, Transform, Vec3};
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

/// How much of getting up is done when somebody has their feet under them.
const CROUCHES_AT: f64 = 0.55;
/// How far the trunk, the upper arms and forearms, and the thighs and shins
/// of somebody low on their feet are turned, in radians: ahead at the lower
/// end where that is more than 0.
const CROUCH_TRUNK_RAD: f32 = -0.75;
const CROUCH_ARMS_RAD: (f32, f32) = (0.35, 0.9);
const CROUCH_LEGS_RAD: (f32, f32) = (1.55, -0.55);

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
    /// the way. A person first gets their feet under them and then
    /// straightens their knees. A list that is not of this body's parts
    /// gives it standing.
    pub fn getting_up(&self, lying: &[Transform], feet: &Transform, share: f64) -> Vec<Transform> {
        let standing = self.standing(feet);
        if lying.len() != standing.len() {
            return standing;
        }
        let share = share.clamp(0.0, 1.0);
        let Some(crouching) = self.crouching(feet) else {
            return self.between(lying, &standing, eased(share));
        };
        if share < CROUCHES_AT {
            return self.between(lying, &crouching, eased(share / CROUCHES_AT));
        }
        let up = eased((share - CROUCHES_AT) / (1.0 - CROUCHES_AT));
        let mut poses = self.between(&crouching, &standing, up);
        self.put_on_feet(&mut poses, feet);
        poses
    }

    /// The same body low on its feet, if it is that of a person.
    fn crouching(&self, feet: &Transform) -> Option<Vec<Transform>> {
        let is_person = self.limbs.iter().any(|limb| limb.kind == LimbKind::Shin);
        let mut poses = is_person.then(|| self.standing(feet))?;
        for (pose, limb) in poses.iter_mut().zip(&self.limbs) {
            let ahead_rad = match limb.kind {
                LimbKind::Trunk => CROUCH_TRUNK_RAD,
                LimbKind::Hips => CROUCH_TRUNK_RAD * 0.5,
                LimbKind::Head => CROUCH_TRUNK_RAD * 0.3,
                LimbKind::UpperArm => CROUCH_ARMS_RAD.0,
                LimbKind::Forearm => CROUCH_ARMS_RAD.1,
                LimbKind::Thigh => CROUCH_LEGS_RAD.0,
                LimbKind::Shin => CROUCH_LEGS_RAD.1,
                LimbKind::Limb => 0.0,
            };
            pose.rotation = feet.rotation * Quat::from_rotation_x(ahead_rad);
        }
        self.join(&mut poses);
        self.put_on_feet(&mut poses, feet);
        Some(poses)
    }

    /// Moves a whole body so that the middle between its soles is at `feet`.
    fn put_on_feet(&self, poses: &mut [Transform], feet: &Transform) {
        let soles = self.limbs.iter().zip(&*poses);
        let soles = soles.filter(|(limb, _)| limb.kind == LimbKind::Shin);
        let (mut off, mut many) = (DVec3::ZERO, 0.0);
        for (limb, pose) in soles {
            let sole = Vec3::new(0.0, -limb.size_m.y * 0.5, 0.0);
            off += pose.translation + (pose.rotation * sole).as_dvec3() - feet.translation;
            many += 1.0;
        }
        if many > 0.0 {
            for pose in poses {
                pose.translation -= off / many;
            }
        }
    }

    /// Part of the way from one pose to another, every joint holding.
    fn between(&self, from: &[Transform], to: &[Transform], share: f64) -> Vec<Transform> {
        let mut poses = to.to_vec();
        let turned = share as f32;
        if let (Some(trunk), Some(was)) = (poses.first_mut(), from.first()) {
            trunk.translation = was.translation + (trunk.translation - was.translation) * share;
            trunk.rotation = was.rotation.slerp(trunk.rotation, turned);
        }
        for link in &self.links {
            let bent = |poses: &[Transform]| {
                let (from, to) = (poses.get(link.from)?, poses.get(link.to)?);
                Some(from.rotation.inverse() * to.rotation)
            };
            let Some((was, will)) = bent(from).zip(bent(to)) else {
                continue;
            };
            let Some(holds) = poses.get(link.from).map(|pose| pose.rotation) else {
                continue;
            };
            if let Some(pose) = poses.get_mut(link.to) {
                pose.rotation = holds * was.slerp(will, turned);
            }
        }
        self.join(&mut poses);
        poses
    }

    /// Puts every part where the joint to the one that holds it is, the
    /// trunk staying where it is.
    fn join(&self, poses: &mut [Transform]) {
        for link in &self.links {
            let arm = |part: usize| -> Vec3 {
                self.limbs
                    .get(part)
                    .map_or(Vec3::ZERO, |limb| link.at_m - limb.middle_m)
            };
            let Some(from) = poses.get(link.from).copied() else {
                continue;
            };
            let joint = from.translation + (from.rotation * arm(link.from)).as_dvec3();
            if let Some(to) = poses.get_mut(link.to) {
                to.translation = joint - (to.rotation * arm(link.to)).as_dvec3();
            }
        }
    }
}

fn eased(share: f64) -> f64 {
    share * share * (3.0 - 2.0 * share)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        // Half way they are low, on their feet and not as stiff as a plank.
        let low = plan.getting_up(&lying, &feet, 0.55);
        let sole_m = |pose: &Transform| (pose.translation - feet.translation).length() as f32;
        assert!(low[0].translation.y - feet.translation.y < 0.95);
        let shins = plan.limbs.iter().zip(&low);
        for (limb, pose) in shins.filter(|(limb, _)| limb.kind == LimbKind::Shin) {
            assert!(sole_m(pose) < limb.size_m.y, "{}", sole_m(pose));
        }
        let start = plan.getting_up(&lying, &feet, 0.0);
        assert!(start[0].translation.distance(lying[0].translation) < 1e-6);
        let end = plan.getting_up(&lying, &feet, 1.0);
        for (pose, wanted) in end.iter().zip(plan.standing(&feet)) {
            assert!(pose.translation.distance(wanted.translation) < 1e-3);
        }
    }
}
