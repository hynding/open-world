//! What somebody wears and has with them, as it is drawn, and the colours of it.

use super::hand::{Fingers, Hand};
use super::mesh::Part;
use super::worn::Costume;
use ow_port_render::Finish;
use ow_session::{
    Bag, Beard, Bottom, Feature, Footwear, Frame, Glasses, Guise, Hair, Hat, Neckwear, Print, Top,
    Wristwear,
};

/// The colours of helmets and hats, as linear red, green and blue.
const HELMETS: [[f32; 3]; 5] = [
    [0.03, 0.03, 0.035],
    [0.7, 0.7, 0.7],
    [0.5, 0.04, 0.03],
    [0.04, 0.12, 0.35],
    [0.15, 0.15, 0.16],
];
/// The colours of the hard hats of whoever builds, as linear red, green and blue.
const HARD_HATS: [[f32; 3]; 3] = [[0.85, 0.6, 0.03], [0.8, 0.8, 0.78], [0.8, 0.3, 0.02]];
const STRAW: [f32; 3] = [0.62, 0.46, 0.25];
/// The colours of hats of felt and of wool, and of what is tied or wound round a head or a neck.
const FELTS: [[f32; 3]; 5] = [
    [0.2, 0.11, 0.055],
    [0.05, 0.035, 0.028],
    [0.42, 0.3, 0.17],
    [0.13, 0.13, 0.135],
    [0.02, 0.02, 0.022],
];
const SCARVES: [[f32; 3]; 8] = [
    [0.5, 0.04, 0.045],
    [0.03, 0.07, 0.24],
    [0.68, 0.45, 0.08],
    [0.62, 0.58, 0.5],
    [0.04, 0.24, 0.2],
    [0.3, 0.05, 0.2],
    [0.07, 0.07, 0.075],
    [0.66, 0.3, 0.34],
];
const BAGS: [[f32; 3]; 5] = [
    [0.03, 0.03, 0.035],
    [0.17, 0.075, 0.03],
    [0.05, 0.08, 0.16],
    [0.09, 0.12, 0.07],
    [0.3, 0.05, 0.05],
];
const UNIFORM_SHOES: [f32; 3] = [0.03, 0.03, 0.032];
const UMBRELLAS: [[f32; 3]; 6] = [
    [0.02, 0.02, 0.022],
    [0.02, 0.02, 0.022],
    [0.02, 0.035, 0.1],
    [0.32, 0.03, 0.04],
    [0.03, 0.14, 0.09],
    [0.5, 0.33, 0.04],
];
/// Of so many people, one leaves home without an umbrella.
const GOES_WITHOUT_ONE_IN: u8 = 3;
/// Whoever wears a shirt whose luminance is below this, as the police do, wears trousers
/// of the same cloth.
const UNIFORM_BELOW: f32 = 0.13;
/// How near to the colour of a uniform each channel of a shirt of it is.
const UNIFORM_WITHIN: f32 = 0.02;
/// How much of its colour stubble takes from the hair.
const STUBBLE: f32 = 0.45;
/// Somebody under this height is a child, in metres.
const CHILD_UNDER_M: f32 = 1.5;

/// What tells one person from another besides the colour of their shirt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Looks {
    guise: Guise,
    helmet: bool,
    guitar: bool,
    paddle: bool,
    /// The paddle in both hands has a blade at each end.
    two_blades: bool,
    phone: bool,
    /// Whether they have a phone in the left hand, to read what is on it.
    reads: bool,
    costume: Option<Costume>,
    /// Which umbrella they own, and whether it is up.
    umbrella: u8,
    is_under_umbrella: bool,
    /// Whether all they wear is of one cloth.
    uniform: bool,
    /// Whether they are at work on a building site: in a hard hat, trousers and boots.
    builds: bool,
    suit: bool,
    is_child: bool,
    /// Whether they are near enough for their eyes to be seen.
    is_close: bool,
    /// What the left and the right hand do.
    fingers: [Fingers; 2],
}

/// Whether a shirt of a colour is that of a uniform: the police and the ambulance wear dark ones,
/// and fire crews, lifeguards and helicopter crews their own.
fn is_of_a_uniform(shirt: [f32; 4]) -> bool {
    luminance(shirt) < UNIFORM_BELOW || is_among(&crate::play::UNIFORM_COLORS, shirt)
}

/// Whether a shirt is of one of some colours.
fn is_among(colors: &[[f32; 4]], shirt: [f32; 4]) -> bool {
    colors.iter().any(|worn| {
        let mut channels = worn.iter().zip(shirt).take(3);
        channels.all(|(worn, own)| (worn - own).abs() < UNIFORM_WITHIN)
    })
}

impl Looks {
    /// The looks that go with a number: always the same, and spread evenly.
    pub(crate) fn of(number: u64) -> Self {
        Self::with_guise(number, None)
    }

    /// The looks of somebody with a number who was given a guise, or has the one that goes
    /// with the number.
    pub(crate) fn with_guise(number: u64, guise: Option<Guise>) -> Self {
        let kinds = UMBRELLAS.len() as u64 * u64::from(GOES_WITHOUT_ONE_IN);
        // A prime apart from what the guise is made of.
        let umbrella = (number.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) % kinds;
        Self {
            guise: guise.unwrap_or_else(|| Guise::invented(number)),
            helmet: false,
            guitar: false,
            paddle: false,
            two_blades: false,
            phone: false,
            reads: false,
            costume: None,
            umbrella: umbrella as u8,
            is_under_umbrella: false,
            uniform: false,
            builds: false,
            suit: false,
            is_child: false,
            is_close: false,
            fingers: [Fingers::Loose; 2],
        }
    }

    /// How they look by themselves.
    pub(crate) fn guise(&self) -> &Guise {
        &self.guise
    }

    /// The same person in a shirt of a colour: whoever wears a uniform has all of it on, unless
    /// the colour is one they chose.
    pub(crate) fn dressed_in(self, shirt: [f32; 4]) -> Self {
        let chosen = self.guise.top_color().is_some();
        let builds = !chosen && is_among(&crate::play::BUILDER_COLORS, shirt);
        Self {
            uniform: !chosen && is_of_a_uniform(shirt),
            builds,
            ..self
        }
    }

    /// Whether somebody so tall, in metres, is a child.
    pub(crate) fn is_of_a_child(height_m: f32) -> bool {
        height_m < CHILD_UNDER_M
    }

    /// The same person as somebody so tall is: a child has nothing of a grown person's.
    pub(crate) fn as_tall_as(self, height_m: f32) -> Self {
        if !Self::is_of_a_child(height_m) {
            return self;
        }
        let guise = self.guise;
        let color = guise.kind(Feature::HairColor) % 6;
        let hair = match guise.hair() {
            Hair::Bald | Hair::Receding => Hair::Short,
            hair => hair,
        };
        let top = match guise.top() {
            Top::Hoodie | Top::Sweater => guise.top(),
            _ => Top::Tee,
        };
        let guise = guise
            .in_trousers()
            .with(Feature::Frame, Frame::Broad as u8)
            .with(Feature::Girth, 1)
            .with(Feature::Age, 0)
            .with(Feature::Hair, hair as u8)
            .with(Feature::HairColor, color)
            .with(Feature::Beard, Beard::Shaved as u8)
            .with(Feature::Glasses, Glasses::Bare as u8)
            .with(Feature::Neckwear, Neckwear::Bare as u8)
            .with(Feature::Wristwear, Wristwear::Bare as u8)
            .with(Feature::Top, top as u8);
        let guise = match guise.bag() {
            Bag::Bare | Bag::Satchel | Bag::WaistBag => guise,
            Bag::Camera => guise.with(Feature::Bag, Bag::Bare as u8),
            _ => guise.with(Feature::Bag, Bag::Backpack as u8),
        };
        Self {
            guise,
            is_child: true,
            ..self
        }
    }

    /// The same person dressed for the beach.
    pub(crate) fn for_the_beach(self) -> Self {
        Self {
            guise: self.guise.for_the_beach(),
            suit: false,
            ..self
        }
    }

    /// The same person in trousers instead of a skirt.
    pub(crate) fn in_trousers(self) -> Self {
        Self {
            guise: self.guise.in_trousers(),
            ..self
        }
    }

    /// The same person with a helmet on, or without.
    pub(crate) fn in_helmet(self, helmet: bool) -> Self {
        Self { helmet, ..self }
    }

    /// The same person in a helmet and a suit for the air, which covers arms and legs.
    pub(crate) fn in_suit(self) -> Self {
        Self {
            helmet: true,
            suit: true,
            ..self
        }
    }

    /// The same person with a guitar, or without.
    pub(crate) fn with_guitar(self, guitar: bool) -> Self {
        Self { guitar, ..self }
    }

    /// The same person with the paddle of a kayak, or without.
    pub(crate) fn with_two_blades(self, two_blades: bool) -> Self {
        Self { two_blades, ..self }
    }

    /// The same person with a paddle, or without.
    pub(crate) fn with_paddle(self, paddle: bool) -> Self {
        Self { paddle, ..self }
    }

    /// The same person with a phone held up, or without.
    pub(crate) fn with_phone(self, phone: bool) -> Self {
        Self { phone, ..self }
    }

    /// The same person with a phone in the left hand, or without.
    pub(crate) fn reading(self, reads: bool) -> Self {
        Self { reads, ..self }
    }

    /// The same person seen from close by, or not.
    pub(crate) fn seen_close(self, is_close: bool) -> Self {
        Self { is_close, ..self }
    }

    /// The same person with the left and the right hand like this.
    pub(crate) fn with_fingers(self, fingers: [Fingers; 2]) -> Self {
        Self { fingers, ..self }
    }

    /// The hand on a side, 0 for the left one.
    pub(super) fn hand(&self, side: usize) -> Hand {
        let fingers = self.fingers.get(side).copied().unwrap_or(Fingers::Loose);
        Hand::new(fingers, side == 0)
    }

    /// The same person with what they wear or carry on some day, or without.
    pub(crate) fn in_costume(self, costume: Option<Costume>) -> Self {
        Self { costume, ..self }
    }

    /// Whether they have an umbrella with them.
    pub(crate) fn has_umbrella(&self) -> bool {
        !self.umbrella.is_multiple_of(GOES_WITHOUT_ONE_IN)
    }

    /// The same person with their umbrella up, or down and out of sight.
    pub(crate) fn under_umbrella(self, is_under_umbrella: bool) -> Self {
        Self {
            is_under_umbrella,
            ..self
        }
    }

    /// Whether their umbrella is up.
    pub(crate) fn is_under_umbrella(&self) -> bool {
        self.is_under_umbrella
    }

    pub(super) fn has_helmet(&self) -> bool {
        self.helmet
    }

    pub(super) fn has_guitar(&self) -> bool {
        self.guitar
    }

    pub(super) fn has_two_blades(&self) -> bool {
        self.two_blades
    }

    pub(super) fn has_paddle(&self) -> bool {
        self.paddle
    }

    pub(super) fn has_phone(&self) -> bool {
        self.phone
    }

    pub(super) fn reads(&self) -> bool {
        self.reads
    }

    pub(super) fn costume(&self) -> Option<Costume> {
        self.costume
    }

    pub(super) fn is_close(&self) -> bool {
        self.is_close
    }

    pub(super) fn is_child(&self) -> bool {
        self.is_child
    }

    /// Whether a costume covers the head and all under it.
    fn is_covered(&self) -> bool {
        matches!(
            self.costume,
            Some(Costume::Sheet | Costume::Witch | Costume::Gown)
        )
    }

    /// What is on the trunk and the arms.
    pub(super) fn top(&self) -> Top {
        if self.suit {
            Top::Sweater
        } else if self.uniform {
            Top::Shirt
        } else if self.is_covered() {
            Top::Tee
        } else {
            self.guise.top()
        }
    }

    pub(super) fn print(&self) -> Print {
        if self.suit || self.uniform || self.is_covered() {
            Print::Plain
        } else {
            self.guise.print()
        }
    }

    /// Whether the arms are covered to the hands.
    pub(super) fn has_long_sleeves(&self) -> bool {
        matches!(
            self.top(),
            Top::Sweater | Top::LongShirt | Top::Hoodie | Top::Jacket
        )
    }

    /// What is on the legs.
    pub(super) fn bottom(&self) -> Bottom {
        if self.suit || self.uniform || self.builds || self.is_covered() {
            Bottom::Trousers
        } else {
            self.guise.bottom()
        }
    }

    /// What is seen from close by of what a part is of.
    pub(crate) fn finish(&self, part: Part) -> Option<Finish> {
        let is_of_their_own = !(self.suit || self.uniform || self.is_covered());
        match part.finish() {
            Some(Finish::Cloth)
                if part.cloth() == Cloth::Trousers
                    && is_of_their_own
                    && self.guise.is_in_denim() =>
            {
                Some(Finish::Denim)
            }
            finish => finish,
        }
    }

    /// The hair that is seen: a hat presses it down.
    pub(super) fn hair(&self) -> Option<Hair> {
        if self.helmet {
            return None;
        }
        let hair = self.guise.hair();
        let hat = self.hat();
        if matches!(hat, Hat::Turban | Hat::Headscarf) {
            return None;
        }
        // A band presses down no more than what stands out far.
        let is_open = matches!(hat, Hat::Visor | Hat::Headband);
        let is_pressed = !is_open && hat != Hat::Bare || self.costume == Some(Costume::Witch);
        Some(match hair {
            Hair::Bald => return None,
            Hair::Full if is_open => Hair::Curls,
            Hair::Swept | Hair::Bun | Hair::Receding if is_pressed => Hair::Short,
            Hair::Full | Hair::Curls | Hair::FlatTop | Hair::TwoBuns | Hair::Crest
                if is_pressed =>
            {
                Hair::Cropped
            }
            hair => hair,
        })
    }

    /// What they have on their feet: boots with a uniform or a suit and for work on a
    /// building site, and nothing high for a
    /// child.
    pub(crate) fn footwear(&self) -> Footwear {
        match self.guise.footwear() {
            _ if self.suit || self.uniform || self.builds => Footwear::Boots,
            Footwear::Heels if self.is_child => Footwear::Trainers,
            own => own,
        }
    }

    pub(super) fn hat(&self) -> Hat {
        if self.helmet || self.uniform || self.is_covered() {
            Hat::Bare
        } else if self.builds {
            // A hard hat has the shape of a cap.
            Hat::Cap
        } else {
            self.guise.hat()
        }
    }

    pub(super) fn glasses(&self) -> Glasses {
        if self.helmet || self.is_covered() {
            Glasses::Bare
        } else {
            match self.guise.glasses() {
                // There is no room for them on a hat.
                Glasses::PushedUp if self.hat() != Hat::Bare => Glasses::Dark,
                own => own,
            }
        }
    }

    pub(super) fn beard(&self) -> Beard {
        if self.helmet || self.is_covered() {
            Beard::Shaved
        } else {
            self.guise.beard()
        }
    }

    /// What is round the neck: nothing that hangs over a uniform or a costume, and little of it
    /// from afar.
    pub(super) fn neck(&self) -> Option<Neckwear> {
        let has_none = self.suit
            || self.uniform
            || self.builds
            || self.helmet
            || self.costume.is_some()
            || self.hat() == Hat::Headscarf;
        let worn = self.guise.neckwear();
        let is_small = matches!(
            worn,
            Neckwear::Beads | Neckwear::Chain | Neckwear::Lanyard | Neckwear::BowTie
        );
        let is_seen = worn != Neckwear::Bare && !has_none && (self.is_close || !is_small);
        is_seen.then_some(worn)
    }

    /// What is round the wrist on a side, 0 for the left one: only seen from close by, and not
    /// under a sleeve.
    pub(super) fn wrist(&self, side: usize) -> Option<Wristwear> {
        let worn = self.guise.wristwear();
        let is_on_it = match worn {
            Wristwear::Bare => false,
            Wristwear::Watch => side == 0,
            Wristwear::Bangles => side == 1,
            Wristwear::Sweatbands => true,
        };
        let is_seen = self.is_close && !self.has_long_sleeves() && !self.is_covered();
        (is_on_it && is_seen).then_some(worn)
    }

    pub(super) fn bag(&self) -> Bag {
        let has_none = self.suit
            || self.uniform
            || self.builds
            || self.guitar
            || self.paddle
            || self.two_blades
            || self.costume.is_some();
        if has_none {
            Bag::Bare
        } else {
            self.guise.bag()
        }
    }

    /// The colour of a kind of cloth, or of what is not covered by any, for
    /// someone in a shirt of colour `shirt`.
    pub(crate) fn color(&self, cloth: Cloth, shirt: [f32; 4]) -> [f32; 4] {
        let opaque = |[red, green, blue]: [f32; 3]| [red, green, blue, shirt[3]];
        let of = |feature| opaque(self.guise.color(feature).unwrap_or([0.5; 3]));
        let pick = |colors: &[[f32; 3]], index: u8| {
            let index = usize::from(index) % colors.len().max(1);
            opaque(colors.get(index).copied().unwrap_or([0.5; 3]))
        };
        let kind = |feature| self.guise.kind(feature);
        let is_uniform = self.suit || self.uniform;
        match cloth {
            Cloth::Shirt => shirt,
            Cloth::Own => [1.0; 4],
            Cloth::Skin => of(Feature::Skin),
            Cloth::Hair => of(Feature::HairColor),
            Cloth::Stubble => {
                let (skin, hair) = (of(Feature::Skin), of(Feature::HairColor));
                let mixed = |at: usize| skin[at] + (hair[at] - skin[at]) * STUBBLE;
                [mixed(0), mixed(1), mixed(2), shirt[3]]
            }
            Cloth::Helmet if self.hat() == Hat::Brimmed && !self.helmet => opaque(STRAW),
            Cloth::Helmet if self.builds && !self.helmet => {
                pick(&HARD_HATS, kind(Feature::HairColor))
            }
            Cloth::Helmet if !self.helmet && is_of_felt(self.hat()) => {
                pick(&FELTS, kind(Feature::Face) + kind(Feature::BottomColor))
            }
            Cloth::Helmet if !self.helmet && is_of_cloth(self.hat()) => {
                pick(&SCARVES, kind(Feature::Face) + kind(Feature::BottomColor))
            }
            Cloth::Neck => pick(
                &SCARVES,
                kind(Feature::Shoes) + kind(Feature::BottomColor) * 3,
            ),
            Cloth::Helmet => pick(
                &HELMETS,
                kind(Feature::HairColor) + kind(Feature::BottomColor),
            ),
            Cloth::Bag => pick(&BAGS, kind(Feature::Shoes) + kind(Feature::Face) * 3),
            Cloth::Shoes if is_uniform => opaque(UNIFORM_SHOES),
            Cloth::Shoes => of(Feature::Shoes),
            Cloth::Umbrella => pick(&UMBRELLAS, self.umbrella / GOES_WITHOUT_ONE_IN),
            Cloth::Trousers if is_uniform => {
                [shirt[0] * 0.7, shirt[1] * 0.7, shirt[2] * 0.7, shirt[3]]
            }
            Cloth::Trousers if self.bottom() == Bottom::Dress => shirt,
            Cloth::Trousers => of(Feature::BottomColor),
        }
    }
}

/// Whether a hat is of felt or wool, which comes in quiet colours.
fn is_of_felt(hat: Hat) -> bool {
    matches!(hat, Hat::Felt | Hat::Cowboy | Hat::FlatCap)
}

/// Whether a hat is of thin cloth, which comes in bright ones.
fn is_of_cloth(hat: Hat) -> bool {
    matches!(
        hat,
        Hat::Beret | Hat::Bandana | Hat::Headband | Hat::Turban | Hat::Headscarf | Hat::Bucket
    )
}

/// How bright a linear colour is, from 0 to 1.
fn luminance(color: [f32; 4]) -> f32 {
    color[0] * 0.2126 + color[1] * 0.7152 + color[2] * 0.0722
}

/// What a part is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Cloth {
    Shirt,
    Trousers,
    Shoes,
    Skin,
    Hair,
    /// Hair a few days long, with the skin showing through.
    Stubble,
    /// Helmets and hats.
    Helmet,
    Bag,
    /// What is round the neck.
    Neck,
    Umbrella,
    /// Nothing of theirs: it has colours of its own.
    Own,
}
