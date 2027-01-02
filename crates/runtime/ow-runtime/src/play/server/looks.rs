//! How players look: as they asked to, for everybody to see.

use super::{PERSON_COLOR, PlayServer};
use crate::ServerContext;
use crate::guises::GuiseAsks;
use ow_port_net::PeerId;
use ow_session::{Appearance, Feature, Guise, StandIn};

impl PlayServer {
    /// Has a player look like the person with a number, or like themselves for 0.
    pub(super) fn looks_like_somebody(
        &mut self,
        peer: PeerId,
        somebody: u64,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let was_somebody = std::mem::replace(&mut player.somebody, somebody) != 0;
        if somebody != 0 {
            player.guise = Some(look_of(somebody));
        } else if was_somebody {
            player.guise = None;
        }
        match player.guise {
            Some(guise) => {
                let _ = context.world.insert(player.entity, guise);
            }
            None => {
                context.world.remove::<Guise>(player.entity);
            }
        }
    }

    /// Has each player look as they last asked to.
    pub(super) fn step_looks(&mut self, context: &mut ServerContext<'_>) {
        let asks = context
            .world
            .resource_mut::<GuiseAsks>()
            .map(|asks| std::mem::take(&mut asks.0))
            .unwrap_or_default();
        // Nobody is a character that the world has not.
        let characters = self.mods.characters();
        for (peer, ask) in asks {
            // Somebody may ask before they are out in the world. All are as tall: what they
            // step on and hold on to is measured for that.
            self.guises
                .insert(peer, ask.guise.map(|guise| as_it_can_be(guise, characters)));
        }
        for (peer, player) in &mut self.players {
            let Some(guise) = self.guises.remove(peer) else {
                continue;
            };
            // Whoever goes on as somebody else looks like them, and not as they did, until they
            // choose another look.
            let is_first = !std::mem::replace(&mut player.has_asked_look, true);
            let somebody = player.somebody;
            let guise = if is_first && somebody != 0 {
                Some(look_of(somebody))
            } else {
                player.somebody = 0;
                guise
            };
            player.guise = guise;
            // What they bought is theirs now, and what they had on to try is off.
            player.fitting = None;
            match guise {
                Some(guise) => {
                    let _ = context.world.insert(player.entity, guise);
                }
                None => {
                    context.world.remove::<Guise>(player.entity);
                }
            }
            // What they stand about in changes at once.
            let color = own_color(player.guise.as_ref());
            if player.painted.is_none()
                && player
                    .inventory
                    .worn_at(ow_inventory::WornAt::Body, &self.town.catalogue)
                    .is_none()
                && let Some(Appearance::Figure {
                    kind: StandIn::Person,
                    color: worn,
                    ..
                }) = context.world.get_mut::<Appearance>(player.entity)
            {
                *worn = color;
            }
        }
    }
}

/// How the person with a number looks, as tall as all players are.
pub(crate) fn look_of(somebody: u64) -> Guise {
    let person = ow_agents::identity(somebody);
    super::town::guises::guise_of(&person).of_usual_height()
}

/// How somebody can look who asks for a guise, in a world with so many characters: as tall as
/// all others, and like a character only if there is that one.
fn as_it_can_be(guise: Guise, characters: usize) -> Guise {
    let figure = guise.figure();
    let figure = figure.filter(|number| usize::from(*number) < characters);
    guise.of_usual_height().as_figure(figure)
}

/// The colour of what a player who looks so wears of their own.
pub(crate) fn own_color(guise: Option<&Guise>) -> [f32; 4] {
    let chosen = guise.and_then(Guise::top_color);
    chosen.map_or(PERSON_COLOR, |[red, green, blue]| [red, green, blue, 1.0])
}

/// Whether a colour is one that a player wears of their own, rather than paint or what they
/// bought.
pub(crate) fn is_own_color(color: [f32; 4]) -> bool {
    let any = Guise::invented(0);
    (0..Feature::TopColor.kinds())
        .any(|kind| own_color(Some(&any.with(Feature::TopColor, kind))) == color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_is_a_character_that_is_not_there() {
        let asked = Guise::invented(4).as_figure(Some(2));
        assert_eq!(as_it_can_be(asked, 3).figure(), Some(2));
        assert_eq!(
            as_it_can_be(asked, 2),
            asked.as_figure(None).of_usual_height()
        );
    }
}
