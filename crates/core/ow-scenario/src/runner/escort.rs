//! Those of a mission's cast who are brought somewhere under the players' protection: who is
//! after them, and how much heart they have left.

use super::{Checkpoint, Runner};
use crate::{Goal, Scenario};
use std::collections::BTreeMap;

/// How much heart somebody has at the least when a mission goes on from a checkpoint, as a
/// share: one who had next to none left would be lost again before anybody could help.
const TAKES_HEART: f64 = 0.6;

impl Runner {
    /// Something frightens somebody of the cast out of a share of their heart.
    pub fn frighten(&mut self, member: usize, share: f64) {
        self.change_heart(member, -share);
    }

    /// Somebody of the cast takes heart again by a share.
    pub fn calm(&mut self, member: usize, share: f64) {
        self.change_heart(member, share);
    }

    fn change_heart(&mut self, member: usize, by: f64) {
        if !by.is_finite() {
            return;
        }
        // Whoever has lost it all goes no farther.
        let now = self.heart(member);
        if now <= 0.0 {
            return;
        }
        let next = (now + by).clamp(0.0, 1.0);
        if next < 1.0 {
            self.hearts.insert(member, next);
        } else {
            self.hearts.remove(&member);
        }
    }

    /// How much heart somebody of the cast has left, from 0 to 1. With none they go no farther.
    pub fn heart(&self, member: usize) -> f64 {
        self.hearts.get(&member).copied().unwrap_or(1.0)
    }

    /// Whom somebody of the cast is after, unless they have given up.
    pub fn menaces(&self, member: usize) -> Option<usize> {
        let whom = self.menaces.get(&member).copied()?;
        (!self.routed.contains(&member)).then_some(whom)
    }

    /// Whom the players are to bring somewhere safely now.
    pub fn escorted(&self) -> Vec<usize> {
        let goals = self.asked().into_iter();
        goals
            .filter_map(|goal| match goal {
                Goal::Escort { member, .. } => Some(member),
                _ => None,
            })
            .collect()
    }

    /// How much heart everybody has at a checkpoint who had not all of it.
    pub(super) fn hearts_at(checkpoint: &Checkpoint) -> BTreeMap<usize, f64> {
        let hearts = checkpoint.hearts.iter();
        hearts
            .map(|(member, heart)| (*member, heart.clamp(TAKES_HEART, 1.0)))
            .collect()
    }

    /// Whoever was brought somewhere safely is safe there: those who were after them give up.
    pub(super) fn is_safe(&mut self, goal: Goal) {
        let Goal::Escort { member, .. } = goal else {
            return;
        };
        let after = self.menaces.iter().filter(|(_, whom)| **whom == member);
        let after: Vec<usize> = after.map(|(who, _)| *who).collect();
        self.routed.extend(after);
        self.hearts.remove(&member);
    }

    /// Why a mission has gone wrong if it was too much for somebody who was to be brought
    /// somewhere, unless the step says what comes of that.
    pub(super) fn lost_heart(&self) -> Option<String> {
        let asked = self.asked();
        let lost = self.escorted().into_iter().find(|member| {
            self.heart(*member) <= 0.0 && !asked.contains(&Goal::Disheartened(*member))
        })?;
        let member = self.scenario.plot.cast.get(lost)?;
        Some(format!("It was too much for {}.", member.name))
    }
}

impl Scenario {
    /// Whether anybody is to be brought somewhere safely in it.
    pub fn has_escorts(&self) -> bool {
        self.goals()
            .any(|(goal, _)| matches!(goal, Goal::Escort { .. }))
    }
}
