//! Models of people: which node is which bone of a body, and what whoever made
//! one allows.

/// Defines the bones of a body with the words they go by in VRM files.
macro_rules! bones {
    ($($(#[$about:meta])* $bone:ident = $word:literal,)+) => {
        /// A bone of a person. Of hands and faces there is none: they go with
        /// what they are on.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum HumanBone {
            $($(#[$about])* $bone,)+
        }

        impl HumanBone {
            /// All of them.
            pub const ALL: &'static [Self] = &[$(Self::$bone,)+];

            /// The word it goes by in VRM files.
            pub fn word(self) -> &'static str {
                match self {
                    $(Self::$bone => $word,)+
                }
            }

            /// The bone that goes by a word.
            pub fn of(word: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|bone| bone.word() == word)
            }
        }
    };
}

bones! {
    /// What all the others are on.
    Hips = "hips",
    /// The spine over the hips.
    Spine = "spine",
    /// The chest.
    Chest = "chest",
    /// The chest at the shoulders.
    UpperChest = "upperChest",
    /// The neck.
    Neck = "neck",
    /// The head.
    Head = "head",
    /// The left shoulder.
    LeftShoulder = "leftShoulder",
    /// The left arm over the elbow.
    LeftUpperArm = "leftUpperArm",
    /// The left arm under the elbow.
    LeftLowerArm = "leftLowerArm",
    /// The left hand.
    LeftHand = "leftHand",
    /// The right shoulder.
    RightShoulder = "rightShoulder",
    /// The right arm over the elbow.
    RightUpperArm = "rightUpperArm",
    /// The right arm under the elbow.
    RightLowerArm = "rightLowerArm",
    /// The right hand.
    RightHand = "rightHand",
    /// The left thigh.
    LeftUpperLeg = "leftUpperLeg",
    /// The left shin.
    LeftLowerLeg = "leftLowerLeg",
    /// The left foot.
    LeftFoot = "leftFoot",
    /// The right thigh.
    RightUpperLeg = "rightUpperLeg",
    /// The right shin.
    RightLowerLeg = "rightLowerLeg",
    /// The right foot.
    RightFoot = "rightFoot",
}

impl HumanBone {
    /// Whether nobody can be without it: the spine over the hips, the chest,
    /// the neck and the shoulders are left out of some files.
    pub fn is_needed(self) -> bool {
        !matches!(
            self,
            Self::Spine
                | Self::Chest
                | Self::UpperChest
                | Self::Neck
                | Self::LeftShoulder
                | Self::RightShoulder
        )
    }
}

/// What a file says of whoever it shows, and of what may be done with it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CharacterNotes {
    /// The name of the character.
    pub title: String,
    /// Who made it.
    pub authors: Vec<String>,
    /// The licence, as words or an address.
    pub licence: String,
    /// Whether everybody may appear as it, and not only who made it or whom
    /// they allow.
    pub for_everybody: bool,
    /// Whether the file may be passed on.
    pub may_be_passed_on: bool,
}

/// A person in a model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelCharacter {
    /// The nodes that are bones, by their places in
    /// [`crate::ModelData::nodes`]. Every bone that is needed is there, and
    /// none twice.
    pub bones: Vec<(HumanBone, usize)>,
    /// Whether it looks along -Z, as the first VRM files do, and not along +Z.
    pub looks_along_minus_z: bool,
    /// What is said of it.
    pub notes: CharacterNotes,
}

impl ModelCharacter {
    /// The node that is a bone.
    pub fn node(&self, bone: HumanBone) -> Option<usize> {
        let mut bones = self.bones.iter();
        bones.find(|(it, _)| *it == bone).map(|(_, node)| *node)
    }
}
