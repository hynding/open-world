//! Who is together with whom in a session.
//!
//! Every member is in a group, at first alone in one of their own. They come into
//! another's by an invitation: with its letters as they join the session, or by
//! saying yes to someone who is there. The lobby takes what players ask for and
//! tells each of them of their group; the play session takes to a friend whoever
//! is to be with them.

use crate::{Eyes, Members};
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_session::{
    GroupAsk, GroupMark, GroupMember, GroupNews, GroupPlace, HandedGroup, clean_invitation,
    invitation_of,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How often each player is told what is new in their group at most, in seconds.
const TOLD_EVERY_S: f64 = 0.5;
/// How exactly places are told, in radians and in metres: to about a metre, so that
/// nothing is sent of someone who stands still.
const TOLD_TO_RAD: f64 = 1.5e-7;
const TOLD_TO_M: f64 = 1.0;
/// How long someone has to say yes to being asked into a group, in seconds.
const ASKED_FOR_S: f64 = 120.0;
/// How much a player may ask for in a span of time, in seconds.
const MOST_ASKED: usize = 20;
const ASKED_WITHIN_S: f64 = 10.0;
/// Group numbers from here on come from [`Secrets`], and are the group's on every
/// server of a map. Those under it are only this server's.
const SHARED_FROM: u128 = 1 << 64;

/// Numbers that nobody can guess, as a resource of the server's world, for
/// invitations. The host keeps some there: simulation code has no source of its
/// own. While there are none no invitations are given out.
#[derive(Debug, Clone, Default)]
pub struct Secrets(pub Vec<u128>);

/// How many numbers a host should keep in [`Secrets`].
pub const SECRETS_KEPT: usize = 64;

/// The numbers of the devices that a world has kept a player for, as a resource of the
/// server's world. Whoever let them in before need not do it again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KnownDevices(pub Vec<u64>);

/// The groups that players of a world were in when it was kept, by the number of their device, as
/// a resource of the server's world: whoever comes back soon is with their friends again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptGroups(pub Vec<(u64, HandedGroup)>);

/// How long after a server is back somebody is taken into the group they were in, in seconds.
pub(crate) const BACK_WITHIN_S: f64 = 1_800.0;

/// The invitation of the session itself, as a resource of the server's world:
/// everyone who comes with it is in one group. The host puts it in for a session
/// among friends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HouseInvitation(pub String);

/// How a player stands with their group.
#[derive(Debug, Clone, PartialEq)]
struct Own {
    group: u128,
    invitation: String,
    hides: bool,
    /// What they marked, and until when, in seconds.
    mark: Option<(GroupPlace, f64)>,
    /// Who asked them into their group, and until when that holds, in seconds.
    asked_by: Vec<(PeerId, f64)>,
}

impl Own {
    /// The group as another server can know it again.
    fn handed(&self) -> Option<HandedGroup> {
        (self.group >= SHARED_FROM).then(|| HandedGroup {
            number: self.group,
            invitation: self.invitation.clone(),
            hides: self.hides,
        })
    }
}

/// Who is together with whom, as a resource of the server's world.
#[derive(Debug, Clone, Default)]
pub struct Groups {
    of: BTreeMap<PeerId, Own>,
    /// Those who left the session, by their device's number, and until when they are
    /// back in their group if they return, in seconds.
    gone: BTreeMap<u64, (Own, f64)>,
    /// The number of the group of the house.
    house: Option<u128>,
    /// The devices that have been let in.
    known: BTreeSet<u64>,
    /// Who came with whose invitation and is to start beside them.
    beside: BTreeMap<PeerId, PeerId>,
    /// Who asked to be taken to whom.
    going: Vec<(PeerId, PeerId)>,
    /// Those in a member's group whom nobody keeps away, by the name they go by.
    friends: BTreeMap<PeerId, Vec<(PeerId, String)>>,
    told: BTreeMap<PeerId, GroupNews>,
    told_s: Option<f64>,
    asked: BTreeMap<PeerId, VecDeque<f64>>,
    /// The last number given to a group for want of a secret one.
    counted: u128,
}

/// What an invitation is good for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Invited {
    /// Into the group of the house.
    ByHouse,
    /// Into the group of a member.
    By(PeerId),
}

fn is_same(one: &str, other: &str) -> bool {
    !one.is_empty() && one == other
}

impl Groups {
    fn number(&mut self, secrets: &mut Secrets) -> u128 {
        secrets.0.pop().map_or_else(
            || {
                self.counted += 1;
                self.counted
            },
            |secret| secret | SHARED_FROM,
        )
    }

    fn alone(&mut self, secrets: &mut Secrets) -> Own {
        Own {
            group: self.number(secrets),
            invitation: secrets.0.pop().map(invitation_of).unwrap_or_default(),
            hides: false,
            mark: None,
            asked_by: Vec::new(),
        }
    }

    /// What an invitation is good for now, if it is one.
    pub(crate) fn invited(&self, invitation: &str, house: &str) -> Option<Invited> {
        let invitation = clean_invitation(invitation)?;
        if is_same(house, &invitation) {
            return Some(Invited::ByHouse);
        }
        self.of
            .iter()
            .find(|(_, own)| is_same(&own.invitation, &invitation))
            .map(|(peer, _)| Invited::By(*peer))
    }

    /// Lets the devices in that were in this world on an earlier day.
    pub(crate) fn know(&mut self, devices: KnownDevices) {
        self.known.extend(devices.0);
    }

    /// Whether a device has been let in before.
    pub(crate) fn knows(&self, token: u64) -> bool {
        token != 0 && self.known.contains(&token)
    }

    /// Lets a device in from now on, as another server of the map vouches for it, with
    /// the group its player was in there.
    pub(crate) fn expect(&mut self, token: u64, group: Option<HandedGroup>, until_s: f64) {
        self.known.insert(token);
        if let Some(group) = group {
            let own = Own {
                group: group.number,
                invitation: clean_invitation(&group.invitation).unwrap_or_default(),
                hides: group.hides,
                mark: None,
                asked_by: Vec::new(),
            };
            self.gone.insert(token, (own, until_s));
        }
    }

    /// Takes in a member who has just joined, with what they were invited by.
    pub(crate) fn enter(
        &mut self,
        peer: PeerId,
        token: u64,
        invited: Option<Invited>,
        secrets: &mut Secrets,
        now_s: f64,
    ) {
        if token != 0 {
            self.known.insert(token);
        }
        self.gone.retain(|_, (_, until_s)| *until_s >= now_s);
        let back = self.gone.remove(&token).map(|(own, _)| own);
        let is_back = back.is_some();
        let mut own = back.unwrap_or_else(|| self.alone(secrets));
        match invited {
            Some(Invited::ByHouse) => {
                let house = match self.house {
                    Some(house) => house,
                    None => self.number(secrets),
                };
                self.house = Some(house);
                if !is_back {
                    let friend = self.of.iter().find(|(_, own)| own.group == house);
                    if let Some((friend, _)) = friend {
                        self.beside.insert(peer, *friend);
                    }
                }
                own.group = house;
            }
            Some(Invited::By(friend)) => {
                if let Some(theirs) = self.of.get(&friend) {
                    own.group = theirs.group;
                    if !is_back {
                        self.beside.insert(peer, friend);
                    }
                }
            }
            None => {}
        }
        self.of.insert(peer, own);
        self.told_s = None;
    }

    /// Takes out a member who has gone. Their place in the group is kept until
    /// `until_s` for whoever has a number to be known by.
    pub(crate) fn exit(&mut self, peer: PeerId, token: u64, until_s: Option<f64>) {
        let own = self.of.remove(&peer);
        if let (Some(mut own), Some(until_s), true) = (own, until_s, token != 0) {
            own.mark = None;
            own.asked_by.clear();
            self.gone.insert(token, (own, until_s));
        }
        for own in self.of.values_mut() {
            own.asked_by.retain(|(by, _)| *by != peer);
        }
        self.beside.remove(&peer);
        self.beside.retain(|_, friend| *friend != peer);
        self.told.remove(&peer);
        self.asked.remove(&peer);
        self.told_s = None;
    }

    /// Forgets that a device was let in.
    pub(crate) fn turn_away(&mut self, token: u64) {
        self.known.remove(&token);
        self.gone.remove(&token);
    }

    /// Whether two members are in one group.
    pub fn are_together(&self, one: PeerId, other: PeerId) -> bool {
        match (self.of.get(&one), self.of.get(&other)) {
            (Some(one), Some(other)) => one.group == other.group,
            _ => false,
        }
    }

    /// Whether a member does not say where they are.
    pub(crate) fn hides(&self, peer: PeerId) -> bool {
        self.of.get(&peer).is_some_and(|own| own.hides)
    }

    /// The others in a member's group.
    pub fn with(&self, peer: PeerId) -> impl Iterator<Item = PeerId> + '_ {
        let group = self.of.get(&peer).map(|own| own.group);
        self.of
            .iter()
            .filter(move |(other, own)| **other != peer && Some(own.group) == group)
            .map(|(other, _)| *other)
    }

    /// The others in each member's group, but for those who keep each other away, by the
    /// name they go by. It is as new as what members were last told.
    pub fn friends(&self) -> &BTreeMap<PeerId, Vec<(PeerId, String)>> {
        &self.friends
    }

    /// What a neighbouring server is told of a member's group as it takes them over.
    pub fn handed(&self, peer: PeerId) -> Option<HandedGroup> {
        self.of.get(&peer).and_then(Own::handed)
    }

    /// The same of somebody who left not long ago, by the number of their device.
    pub fn handed_of_gone(&self, token: u64) -> Option<HandedGroup> {
        self.gone.get(&token).and_then(|(own, _)| own.handed())
    }

    /// Whom a member who has just joined is to start beside, once.
    pub fn take_beside(&mut self, peer: PeerId) -> Option<PeerId> {
        self.beside.remove(&peer)
    }

    /// Whom a member is to start beside.
    pub(crate) fn beside(&self, peer: PeerId) -> Option<PeerId> {
        self.beside.get(&peer).copied()
    }

    /// Who asked to be taken to whom since this was last called.
    pub fn take_going(&mut self) -> Vec<(PeerId, PeerId)> {
        std::mem::take(&mut self.going)
    }

    /// Does what a member asks for, and gives words for them where there is something
    /// to say. `blocks` says whether either of two members keeps the other away.
    pub(crate) fn ask(
        &mut self,
        peer: PeerId,
        ask: GroupAsk,
        members: &Members,
        secrets: &mut Secrets,
        (now_s, mark_s): (f64, f64),
        blocks: &dyn Fn(PeerId, PeerId) -> bool,
    ) -> Option<String> {
        let asked = self.asked.entry(peer).or_default();
        while asked.front().is_some_and(|at| now_s - at > ASKED_WITHIN_S) {
            asked.pop_front();
        }
        if asked.len() >= MOST_ASKED {
            return None;
        }
        asked.push_back(now_s);
        self.told_s = None;
        let of_name = |name: &str| {
            members
                .iter()
                .find(|(other, member)| *other != peer && member.name == name)
                .map(|(other, _)| other)
        };
        let nobody = |name: &str| Some(format!("Nobody here is called {name}."));
        match ask {
            GroupAsk::Invite(name) => {
                let Some(other) = of_name(&name) else {
                    return nobody(&name);
                };
                if self.are_together(peer, other) {
                    return Some(format!("{name} is in your group."));
                }
                // Whoever has blocked them is left in peace, and nobody is told so.
                if let Some(theirs) = self.of.get_mut(&other)
                    && !blocks(peer, other)
                {
                    theirs.asked_by.retain(|(by, _)| *by != peer);
                    theirs.asked_by.push((peer, now_s + ASKED_FOR_S));
                }
                Some(format!("{name} is asked into your group."))
            }
            GroupAsk::Join(name) => {
                let Some(other) = of_name(&name) else {
                    return nobody(&name);
                };
                let own = self.of.get(&peer)?;
                if !own.asked_by.iter().any(|(by, _)| *by == other) {
                    return Some(format!("{name} has not asked you into a group."));
                }
                let group = self.of.get(&other)?.group;
                let own = self.of.get_mut(&peer)?;
                own.asked_by.retain(|(by, _)| *by != other);
                own.group = group;
                own.mark = None;
                None
            }
            GroupAsk::Leave => {
                let mut alone = self.alone(secrets);
                let own = self.of.get_mut(&peer)?;
                alone.asked_by = std::mem::take(&mut own.asked_by);
                alone.hides = own.hides;
                *own = alone;
                None
            }
            GroupAsk::Renew => {
                let invitation = secrets.0.pop().map(invitation_of).unwrap_or_default();
                self.of.get_mut(&peer)?.invitation = invitation;
                None
            }
            GroupAsk::Hide(hides) => {
                self.of.get_mut(&peer)?.hides = hides;
                None
            }
            GroupAsk::Mark(place) => {
                self.of.get_mut(&peer)?.mark = place.map(|place| (place, now_s + mark_s));
                None
            }
            GroupAsk::GoTo(name) => {
                let Some(other) = of_name(&name) else {
                    return nobody(&name);
                };
                if !self.are_together(peer, other) || blocks(peer, other) {
                    return Some(format!("{name} is not in your group."));
                }
                if self.of.get(&other).is_some_and(|own| own.hides) {
                    return Some(format!("{name} does not say where they are."));
                }
                self.going.push((peer, other));
                None
            }
        }
    }

    /// What there is to tell whom, twice a second and as soon as a group changes:
    /// each member of their own group, when it is not what they were last told.
    pub(crate) fn news(
        &mut self,
        members: &Members,
        eyes: Option<&Eyes>,
        now_s: f64,
        blocks: &dyn Fn(PeerId, PeerId) -> bool,
    ) -> Vec<(PeerId, GroupNews)> {
        if self.told_s.is_some_and(|told| now_s - told < TOLD_EVERY_S) {
            return Vec::new();
        }
        self.told_s = Some(now_s);
        for own in self.of.values_mut() {
            own.mark = own.mark.filter(|(_, until_s)| *until_s > now_s);
            own.asked_by.retain(|(_, until_s)| *until_s > now_s);
        }
        let mut news = Vec::new();
        let mut friends = BTreeMap::new();
        for (peer, own) in &self.of {
            let name_of = |peer: PeerId| members.of(peer).map(|member| member.name.clone());
            // Whoever has blocked someone is neither seen by them nor sees them.
            let shown: Vec<(PeerId, &Own)> = self
                .with(*peer)
                .filter(|other| !blocks(*peer, *other))
                .filter_map(|other| Some((other, self.of.get(&other)?)))
                .collect();
            if !shown.is_empty() {
                let named = shown
                    .iter()
                    .filter_map(|(other, _)| Some((*other, name_of(*other)?)));
                friends.insert(*peer, named.collect());
            }
            let told = GroupNews {
                invitation: own.invitation.clone(),
                hides: own.hides,
                members: shown
                    .iter()
                    .filter_map(|(other, theirs)| {
                        Some(GroupMember {
                            name: name_of(*other)?,
                            figure: eyes.and_then(|eyes| eyes.figure_of(*other)),
                            at: eyes.filter(|_| !theirs.hides).and_then(|eyes| {
                                Some((told_place(eyes.of(*other)?), eyes.doing(*other)?))
                            }),
                        })
                    })
                    .collect(),
                marks: std::iter::once((*peer, own))
                    .chain(shown.iter().copied())
                    .filter_map(|(other, theirs)| {
                        Some(GroupMark {
                            by: name_of(other)?,
                            at: theirs.mark?.0,
                        })
                    })
                    .collect(),
                asked_by: own
                    .asked_by
                    .iter()
                    .filter_map(|(by, _)| name_of(*by))
                    .collect(),
            };
            if self.told.get(peer) != Some(&told) {
                news.push((*peer, told));
            }
        }
        self.friends = friends;
        for (peer, told) in &news {
            self.told.insert(*peer, told.clone());
        }
        news
    }
}

/// A place in the Earth's frame, in metres, as it is told.
fn told_place(at_m: ow_math::DVec3) -> GroupPlace {
    let place = Geodetic::from_ecef(at_m);
    let to = |value: f64, step: f64| (value / step).round() * step;
    GroupPlace {
        latitude_rad: to(place.latitude_rad, TOLD_TO_RAD),
        longitude_rad: to(place.longitude_rad, TOLD_TO_RAD),
        height_m: to(place.height_m, TOLD_TO_M) as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Member;
    use ow_session::PlayerActivity;

    const ANN: PeerId = PeerId(1);
    const BO: PeerId = PeerId(2);
    const CY: PeerId = PeerId(3);

    fn members() -> Members {
        Members::of_these([(ANN, "Ann"), (BO, "Bo"), (CY, "Cy")].map(|(peer, name)| {
            (
                peer,
                Member {
                    name: name.to_owned(),
                    token: peer.0 * 100,
                    handed: false,
                },
            )
        }))
    }

    fn eyes() -> Eyes {
        let mut eyes = Eyes::default();
        for (peer, latitude) in [(ANN, 34.01), (BO, 34.02), (CY, 34.03)] {
            let at = Geodetic::from_degrees(latitude, -118.49, 20.0).to_ecef();
            eyes.set(peer, at, None);
            eyes.set_doing(peer, Some(PlayerActivity::OnFoot));
        }
        eyes
    }

    struct Session {
        groups: Groups,
        secrets: Secrets,
        now_s: f64,
        blocked: bool,
    }

    impl Session {
        /// Three who came by themselves.
        fn new() -> Self {
            let mut session = Self {
                groups: Groups::default(),
                secrets: Secrets((1..200).map(|number| number * 0x1234_5678_9abc).collect()),
                now_s: 0.0,
                blocked: false,
            };
            for peer in [ANN, BO, CY] {
                session.enter(peer, "", "");
            }
            session
        }

        fn enter(&mut self, peer: PeerId, invitation: &str, house: &str) {
            let invited = self.groups.invited(invitation, house);
            let secrets = &mut self.secrets;
            self.groups
                .enter(peer, peer.0 * 100, invited, secrets, self.now_s);
        }

        fn ask(&mut self, peer: PeerId, ask: GroupAsk) -> Option<String> {
            let blocked = self.blocked;
            self.groups.ask(
                peer,
                ask,
                &members(),
                &mut self.secrets,
                (self.now_s, 60.0),
                &|_, _| blocked,
            )
        }

        fn told(&mut self, peer: PeerId) -> GroupNews {
            let blocked = self.blocked;
            self.now_s += TOLD_EVERY_S;
            self.groups
                .news(&members(), Some(&eyes()), self.now_s, &|_, _| blocked);
            self.groups.told[&peer].clone()
        }

        fn names(&mut self, peer: PeerId) -> Vec<String> {
            let told = self.told(peer);
            told.members.into_iter().map(|member| member.name).collect()
        }
    }

    #[test]
    fn nobody_is_told_of_strangers() {
        let mut session = Session::new();
        for peer in [ANN, BO, CY] {
            assert!(session.names(peer).is_empty());
        }
    }

    #[test]
    fn whoever_comes_with_an_invitation_is_in_the_group_and_starts_beside_the_friend() {
        let mut session = Session::new();
        let invitation = session.told(ANN).invitation;
        session.groups.exit(BO, 200, None);
        session.enter(BO, &invitation.to_uppercase(), "");
        assert_eq!(session.groups.take_beside(BO), Some(ANN));
        assert_eq!(session.groups.take_beside(BO), None);
        assert_eq!(session.names(ANN), ["Bo"]);
        assert_eq!(session.names(BO), ["Ann"]);
        assert!(session.names(CY).is_empty());
        let told = session.told(BO);
        let (place, activity) = told.members[0].at.unwrap();
        assert_eq!(activity, PlayerActivity::OnFoot);
        assert!((place.latitude_rad.to_degrees() - 34.01).abs() < 1e-5);
    }

    #[test]
    fn an_invitation_is_good_for_nothing_once_withdrawn_or_its_giver_has_left() {
        let mut session = Session::new();
        for ends in [
            |session: &mut Session| drop(session.ask(ANN, GroupAsk::Renew)),
            |session: &mut Session| drop(session.ask(ANN, GroupAsk::Leave)),
            |session: &mut Session| session.groups.exit(ANN, 100, Some(1e9)),
        ] {
            let invitation = session.told(ANN).invitation;
            assert_eq!(
                session.groups.invited(&invitation, ""),
                Some(Invited::By(ANN))
            );
            ends(&mut session);
            assert_eq!(session.groups.invited(&invitation, ""), None);
        }
        // It is good again when they are back.
        session.enter(ANN, "", "");
        let invitation = session.told(ANN).invitation;
        assert!(session.groups.invited(&invitation, "").is_some());
        assert_eq!(session.groups.invited("", ""), None);
    }

    #[test]
    fn someone_here_is_asked_in_and_says_yes() {
        let mut session = Session::new();
        // Nobody is put in a group they were not asked into.
        assert!(session.ask(BO, GroupAsk::Join("Ann".to_owned())).is_some());
        assert!(session.names(ANN).is_empty());
        session.ask(ANN, GroupAsk::Invite("Bo".to_owned()));
        assert_eq!(session.told(BO).asked_by, ["Ann"]);
        assert!(session.names(ANN).is_empty(), "not before Bo says yes");
        session.ask(BO, GroupAsk::Join("Ann".to_owned()));
        assert_eq!(session.names(ANN), ["Bo"]);
        assert!(session.told(BO).asked_by.is_empty());
        session.ask(BO, GroupAsk::Leave);
        assert!(session.names(ANN).is_empty());
    }

    #[test]
    fn being_asked_ends_and_whoever_blocks_is_not_asked() {
        let mut session = Session::new();
        session.ask(ANN, GroupAsk::Invite("Bo".to_owned()));
        session.now_s += ASKED_FOR_S;
        assert!(session.told(BO).asked_by.is_empty());
        session.blocked = true;
        session.ask(ANN, GroupAsk::Invite("Bo".to_owned()));
        assert!(session.told(BO).asked_by.is_empty());
    }

    #[test]
    fn whoever_hides_is_in_the_group_and_nowhere() {
        let mut session = Session::new();
        session.ask(ANN, GroupAsk::Invite("Bo".to_owned()));
        session.ask(BO, GroupAsk::Join("Ann".to_owned()));
        assert_eq!(session.ask(ANN, GroupAsk::GoTo("Bo".to_owned())), None);
        assert_eq!(session.groups.take_going(), [(ANN, BO)]);
        session.ask(BO, GroupAsk::Hide(true));
        let told = session.told(ANN);
        assert_eq!((told.members.len(), told.members[0].at), (1, None));
        assert!(session.ask(ANN, GroupAsk::GoTo("Bo".to_owned())).is_some());
        assert!(session.ask(ANN, GroupAsk::GoTo("Cy".to_owned())).is_some());
        assert!(session.groups.take_going().is_empty());
        assert!(session.told(BO).hides);
        // Those who block each other are not told of each other.
        session.ask(BO, GroupAsk::Hide(false));
        session.blocked = true;
        assert!(session.names(ANN).is_empty());
    }

    #[test]
    fn a_mark_is_the_groups_and_wears_off() {
        let mut session = Session::new();
        session.ask(ANN, GroupAsk::Invite("Bo".to_owned()));
        session.ask(BO, GroupAsk::Join("Ann".to_owned()));
        let at = told_place(Geodetic::from_degrees(34.0, -118.5, 3.0).to_ecef());
        session.ask(ANN, GroupAsk::Mark(Some(at)));
        for peer in [ANN, BO] {
            assert_eq!(session.told(peer).marks.len(), 1);
        }
        assert!(session.told(CY).marks.is_empty());
        session.now_s += 60.0;
        assert!(session.told(BO).marks.is_empty());
    }

    #[test]
    fn whoever_comes_back_is_with_their_friends_and_not_beside_them() {
        let mut session = Session::new();
        session.ask(ANN, GroupAsk::Invite("Bo".to_owned()));
        session.ask(BO, GroupAsk::Join("Ann".to_owned()));
        let invitation = session.told(ANN).invitation;
        session.groups.exit(BO, 200, Some(session.now_s + 60.0));
        assert!(session.names(ANN).is_empty());
        session.enter(BO, &invitation, "");
        assert_eq!(session.names(ANN), ["Bo"]);
        assert_eq!(session.groups.take_beside(BO), None);
        assert!(session.groups.knows(200));
        session.groups.turn_away(200);
        assert!(!session.groups.knows(200));
    }

    #[test]
    fn everyone_who_comes_by_the_house_is_together() {
        let house = invitation_of(99);
        let mut session = Session::new();
        for peer in [ANN, BO] {
            session.groups.exit(peer, peer.0 * 100, None);
            session.enter(peer, &house, &house);
        }
        assert_eq!(session.groups.take_beside(ANN), None, "the first");
        assert_eq!(session.groups.take_beside(BO), Some(ANN));
        assert_eq!(session.names(ANN), ["Bo"]);
    }

    #[test]
    fn a_group_goes_from_server_to_server() {
        let mut here = Session::new();
        here.ask(ANN, GroupAsk::Invite("Bo".to_owned()));
        here.ask(BO, GroupAsk::Join("Ann".to_owned()));
        let mut there = Session::new();
        for peer in [ANN, BO] {
            there.groups.exit(peer, 0, None);
            let handed = here.groups.handed(peer);
            assert!(handed.is_some());
            there.groups.expect(peer.0 * 100, handed, 60.0);
            there.enter(peer, "", "");
        }
        assert_eq!(there.names(ANN), ["Bo"]);
        // Without secret numbers two servers could take two groups for one.
        here.secrets.0.clear();
        here.ask(ANN, GroupAsk::Leave);
        assert_eq!(here.groups.handed(ANN), None);
        assert_eq!(here.told(ANN).invitation, "");
    }

    #[test]
    fn asking_without_end_is_not_answered() {
        let mut session = Session::new();
        for _ in 0..MOST_ASKED {
            session.ask(ANN, GroupAsk::Renew);
        }
        let kept = session.secrets.0.len();
        session.ask(ANN, GroupAsk::Renew);
        assert_eq!(session.secrets.0.len(), kept);
        session.now_s += ASKED_WITHIN_S + 1.0;
        session.ask(ANN, GroupAsk::Renew);
        assert_eq!(session.secrets.0.len(), kept - 1);
    }
}
