//! Trying on how one could look: in a hairdresser's chair, and in the fitting room of a clothes
//! shop.
//!
//! What is tried is seen at once, by everybody. Whoever pays keeps it: their own client is told,
//! and has them look so from then on, here and wherever else they play. Whoever does not has
//! what they came with again.

use super::halls::HallKey;
use super::{Panel, given};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_economy::HallRules;
use ow_inventory::{WornAt, money_text};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Feature, Guise};
use ow_sound::NoiseKind;

/// Where somebody tries something.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) enum FittedAt {
    /// At a hairdresser's.
    Salon(HallKey),
    /// In a clothes shop, by its place among the shops.
    Shop(usize),
}

/// What somebody has on them to see how it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Fitting {
    /// How they looked before, and what they were told to look like.
    before: Guise,
    worn: Option<Guise>,
    pub(in crate::play::server) tried: Guise,
    /// Whether it is paid for. It is theirs until their client has asked to look so.
    pub(in crate::play::server) is_bought: bool,
}

/// What is paid for one after the other, and which features come with it.
type Wares = &'static [(&'static [Feature], fn(&HallRules) -> f64)];

const AT_A_SALON: [(Feature, &str); 3] = [
    (Feature::Hair, "Hair"),
    (Feature::HairColor, "Hair colour"),
    (Feature::Beard, "Beard"),
];
const IN_A_SHOP: [(Feature, &str); 7] = [
    (Feature::Top, "Top"),
    (Feature::TopColor, "Top colour"),
    (Feature::Print, "On it"),
    (Feature::Bottom, "Below"),
    (Feature::BottomColor, "Its colour"),
    (Feature::Footwear, "Shoes"),
    (Feature::Shoes, "Shoe colour"),
];
const CUTS: Wares = &[
    (&[Feature::Hair, Feature::Beard], |rules| rules.salon_price),
    (&[Feature::HairColor], |rules| rules.dye_price),
];
const CLOTHES: Wares = &[
    (
        &[Feature::Top, Feature::TopColor, Feature::Print],
        |rules| rules.top_price,
    ),
    (&[Feature::Bottom, Feature::BottomColor], |rules| {
        rules.bottom_price
    }),
    (&[Feature::Footwear, Feature::Shoes], |rules| {
        rules.shoes_price
    }),
];
/// The lines that pay and that go back, counted from 0.
const PAYS: usize = 7;
const BACK: usize = 8;

impl FittedAt {
    /// What is heard as something else is tried there.
    fn tries(self) -> NoiseKind {
        match self {
            Self::Salon(_) => NoiseKind::Scissors,
            Self::Shop(_) => NoiseKind::TriesOn,
        }
    }

    fn rows(self) -> &'static [(Feature, &'static str)] {
        match self {
            Self::Salon(_) => &AT_A_SALON,
            Self::Shop(_) => &IN_A_SHOP,
        }
    }

    fn wares(self) -> Wares {
        match self {
            Self::Salon(_) => CUTS,
            Self::Shop(_) => CLOTHES,
        }
    }

    /// What it costs to go from one look to another here, in cents.
    fn price_cents(self, before: &Guise, tried: &Guise, rules: &HallRules) -> i64 {
        let has_changed = |feature: &Feature| before.kind(*feature) != tried.kind(*feature);
        let changed = self
            .wares()
            .iter()
            .filter(|(features, _)| features.iter().any(has_changed));
        let dollars: f64 = changed.map(|(_, price)| price(rules).max(0.0)).sum();
        (dollars * 100.0).round() as i64
    }
}

impl Player {
    /// What their client is to have them look like, and whether that is for good.
    pub(in crate::play::server) fn fitted(&self) -> Option<(Guise, bool)> {
        self.fitting
            .map(|fitting| (fitting.tried, fitting.is_bought))
    }
}

impl PlayServer {
    /// Who serves somebody there, what the place is called, and whether they are still there.
    fn fitter(&self, at: FittedAt) -> Option<(String, String)> {
        match at {
            FittedAt::Salon(hall) => {
                let (who, name, ..) = self.town.halls.desk_of(hall)?;
                Some((given(who).to_owned(), name.to_owned()))
            }
            FittedAt::Shop(shop) => {
                let unit = self.town.shops.get(shop)?;
                Some((given(&unit.keeper).to_owned(), unit.shop.name.clone()))
            }
        }
    }

    /// Has a player begin to try things, and turn round so that they see themselves.
    pub(super) fn begin_fitting(&mut self, peer: PeerId, at: FittedAt) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let worn = player.guise;
        let look = worn.unwrap_or_else(|| Guise::invented(0).of_usual_height());
        let said = if look.figure().is_some() {
            "I am sorry, I have nothing for somebody like you."
        } else {
            player.fitting = Some(Fitting {
                before: look,
                worn,
                tried: look,
                is_bought: false,
            });
            player.character.facing_rad = player.looks_rad + std::f64::consts::PI;
            match at {
                FittedAt::Salon(_) => "How would you like it? Look in the mirror.",
                FittedAt::Shop(_) => "Try on what you like. The mirror is over there.",
            }
        };
        player.panel = Panel::Fitting {
            at,
            said: said.to_owned(),
        };
    }

    /// The lines of what there is to try.
    pub(super) fn fitting_lines(&self, player: &Player, at: FittedAt, said: &str) -> Vec<String> {
        let Some((who, name)) = self.fitter(at) else {
            return Vec::new();
        };
        let money = money_text(player.inventory.money_cents);
        let mut lines = vec![
            format!("{name}. You have {money}."),
            format!("{who}: {said}"),
        ];
        if let Some(fitting) = player.fitting {
            let rows = (1..).zip(at.rows());
            lines.extend(rows.map(|(number, (feature, words))| {
                let kind = fitting.tried.kind(*feature);
                match feature.word(kind) {
                    Some(word) => format!("{number} {words}: {word}"),
                    None => format!("{number} {words}: {}/{}", kind + 1, feature.kinds()),
                }
            }));
            let cents = at.price_cents(&fitting.before, &fitting.tried, self.town.halls.rules());
            if cents > 0 {
                let cannot = if player.inventory.money_cents < cents {
                    " (you cannot pay)"
                } else {
                    ""
                };
                lines.push(format!("8 Keep it: {}{cannot}", money_text(cents)));
            }
        }
        lines.push("9 Back".to_owned());
        lines.push("0 Leave".to_owned());
        lines
    }

    /// Acts on a line chosen there.
    pub(super) fn choose_fitting(
        &mut self,
        peer: PeerId,
        at: FittedAt,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let rules = *self.town.halls.rules();
        if line == BACK {
            self.ends_fitting(peer, context);
            self.back_at_counter(peer, at);
            return;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(fitting) = player.fitting.as_mut().filter(|it| !it.is_bought) else {
            return;
        };
        if let Some((feature, _)) = at.rows().get(line) {
            let next = (fitting.tried.kind(*feature) + 1) % feature.kinds().max(1);
            fitting.tried = fitting.tried.with(*feature, next);
            player.guise = Some(fitting.tried);
            let _ = context.world.insert(player.entity, fitting.tried);
            let (tries, here) = (at.tries(), player.place.to_ecef());
            self.noise.make(tries, here, 0.0);
            return;
        }
        if line != PAYS {
            return;
        }
        let cents = at.price_cents(&fitting.before, &fitting.tried, &rules);
        if cents == 0 {
            return;
        }
        let says = |player: &mut Player, words: &str| {
            player.panel = Panel::Fitting {
                at,
                said: words.to_owned(),
            };
        };
        if player.inventory.pay(cents).is_err() {
            says(player, "You do not have the money for that.");
            return;
        }
        let has_new_top = [Feature::Top, Feature::TopColor, Feature::Print]
            .iter()
            .any(|feature| fitting.before.kind(*feature) != fitting.tried.kind(*feature));
        fitting.is_bought = true;
        if matches!(at, FittedAt::Shop(_)) && has_new_top {
            // What they wore over it goes into the bag.
            let over = player
                .inventory
                .worn_at(WornAt::Body, &self.town.catalogue)
                .map(|item| item.id.clone());
            if let Some(over) = over {
                player.inventory.wear(&over, &self.town.catalogue);
            }
        }
        let words = match at {
            FittedAt::Salon(_) => "Much better! See you in a few weeks.",
            FittedAt::Shop(_) => "It suits you. Keep it on, if you like.",
        };
        if matches!(at, FittedAt::Salon(_))
            && let Some(player) = self.players.get(&peer)
        {
            let here = player.place.to_ecef();
            self.noise.make(NoiseKind::HairDryer, here, 0.0);
        }
        self.back_at_counter(peer, at);
        if let Some(player) = self.players.get_mut(&peer)
            && let Panel::Hall { said, .. } | Panel::Shop { said, .. } = &mut player.panel
        {
            words.clone_into(said);
        }
        self.town.halls.note_paid();
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player paid {} for a new look", money_text(cents)),
        );
    }

    fn back_at_counter(&mut self, peer: PeerId, at: FittedAt) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.panel = match at {
            FittedAt::Salon(hall) => Panel::Hall {
                hall,
                asks: None,
                said: String::new(),
            },
            FittedAt::Shop(shop) => Panel::Shop {
                shop,
                said: String::new(),
                page: 0,
                doing: super::AtCounter::Asking,
            },
        };
    }

    /// Has a player look again as they did before they tried something, if they have not paid.
    fn ends_fitting(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(fitting) = player.fitting.take_if(|fitting| !fitting.is_bought) else {
            return;
        };
        player.guise = fitting.worn;
        match fitting.worn {
            Some(guise) => {
                let _ = context.world.insert(player.entity, guise);
            }
            None => {
                context.world.remove::<Guise>(player.entity);
            }
        }
    }

    /// Takes what has not been paid for off whoever has gone away with it.
    pub(in crate::play::server) fn step_fittings(&mut self, context: &mut ServerContext<'_>) {
        let gone: Vec<PeerId> = (self.players.iter())
            .filter(|(_, player)| {
                player.fitting.is_some_and(|fitting| !fitting.is_bought)
                    && !matches!(player.panel, Panel::Fitting { .. })
            })
            .map(|(peer, _)| *peer)
            .collect();
        for peer in gone {
            self.ends_fitting(peer, context);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_pays_for_what_has_changed_and_once_for_each_piece() {
        let rules = HallRules::default();
        let look = Guise::invented(3);
        let other = |of: Guise, feature: Feature| {
            of.with(feature, (of.kind(feature) + 1) % feature.kinds())
        };
        let shop = FittedAt::Shop(0);
        assert_eq!(shop.price_cents(&look, &look, &rules), 0);
        let red = other(look, Feature::TopColor);
        assert_eq!(shop.price_cents(&look, &red, &rules), 2_600);
        let top = other(red, Feature::Top);
        assert_eq!(shop.price_cents(&look, &top, &rules), 2_600);
        let shod = other(top, Feature::Footwear);
        assert_eq!(shop.price_cents(&look, &shod, &rules), 7_400);
        let salon = FittedAt::Salon((ow_geo::TileId::containing(15, 0.0, 0.0), 0));
        assert_eq!(salon.price_cents(&look, &shod, &rules), 0);
        let cut = other(other(look, Feature::Hair), Feature::HairColor);
        assert_eq!(salon.price_cents(&look, &cut, &rules), 8_300);
        assert!(IN_A_SHOP.len() == PAYS && AT_A_SALON.len() < PAYS);
    }
}
