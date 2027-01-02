//! Working out what each client is told, for several of them at the same time.
//!
//! What one client is told depends on the world as it is and on what that client was told
//! before, and on no other client. On a server with many players this is one of the longest
//! parts of a step, so it is shared out among the processors there are.

use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_session::{PeerView, Snapshot, ViewRules};

/// So many clients are worth a thread of their own: below this the thread costs more than it
/// saves.
const WORTH_A_THREAD: usize = 4;

/// The most threads that work at it together, the one that asks among them.
const MOST_THREADS: usize = 4;

/// Somebody who is to be told of the world now.
pub(crate) struct Listener<'a> {
    /// Whom it goes to.
    pub(crate) peer: PeerId,
    /// How often and how much they are told.
    pub(crate) rules: ViewRules,
    /// Where their eyes are, in Earth-centred metres.
    pub(crate) eye: Option<DVec3>,
    /// What they have been told.
    pub(crate) view: &'a mut PeerView,
}

/// What somebody is to be sent, ready for the line.
pub(crate) struct Told {
    /// Whom it goes to.
    pub(crate) peer: PeerId,
    /// The updates, in the order they are to be sent.
    pub(crate) updates: Vec<Vec<u8>>,
}

/// What each of `listeners` is to be sent of `snapshot`, in the same order, where the server
/// takes `tick_hz` steps a second and no update is to have more than `max_bytes`.
pub(crate) fn tell_each(
    snapshot: &Snapshot,
    tick_hz: f64,
    max_bytes: usize,
    mut listeners: Vec<Listener<'_>>,
) -> Vec<Told> {
    let tell = |listener: &mut Listener<'_>| Told {
        peer: listener.peer,
        updates: (listener.view)
            .updates(snapshot, listener.eye, &listener.rules, tick_hz, max_bytes)
            .iter()
            .map(|update| update.encode())
            .collect(),
    };
    let threads = threads_for(listeners.len());
    if threads < 2 {
        return listeners.iter_mut().map(tell).collect();
    }
    let share = listeners.len().div_ceil(threads);
    let mut shares = listeners.chunks_mut(share);
    let own = shares.next().unwrap_or_default();
    std::thread::scope(|scope| {
        // Where no thread can be had, its share is done here.
        let others: Vec<_> = shares
            .map(|share| {
                let (give, take) = std::sync::mpsc::channel::<&mut [Listener<'_>]>();
                let work = move || {
                    let share = take.recv().unwrap_or_default();
                    share.iter_mut().map(tell).collect::<Vec<Told>>()
                };
                let thread = std::thread::Builder::new().spawn_scoped(scope, work);
                (thread.ok(), give.send(share).err().map(|unsent| unsent.0))
            })
            .collect();
        let mut told: Vec<Told> = own.iter_mut().map(tell).collect();
        for (thread, share) in others {
            if let Some(share) = share {
                told.extend(share.iter_mut().map(tell));
            } else if let Some(thread) = thread {
                match thread.join() {
                    Ok(theirs) => told.extend(theirs),
                    Err(problem) => std::panic::resume_unwind(problem),
                }
            }
        }
        told
    })
}

/// How many threads are to share the work for so many clients.
fn threads_for(listeners: usize) -> usize {
    let wanted = (listeners / WORTH_A_THREAD).min(MOST_THREADS);
    if wanted < 2 {
        return 1;
    }
    let there_are = std::thread::available_parallelism().map_or(1, usize::from);
    wanted.min(there_are)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::{Quat, Transform, Vec3};
    use ow_session::{Appearance, NetId, ReplicatedEntity, StandIn};

    /// So many things in a row, and how far they have moved by a tick.
    fn world(tick: u64) -> Snapshot {
        let thing = |index: u64| ReplicatedEntity {
            id: NetId(index),
            transform: Transform {
                translation: DVec3::new(index as f64 * 3.0, 0.0, tick as f64 * 0.1),
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
            },
            appearance: Appearance::Figure {
                kind: StandIn::Person,
                size: Vec3::ONE,
                color: [0.5, 0.5, 0.5, 1.0],
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            guise: None,
        };
        Snapshot {
            tick,
            entities: (1..400).map(thing).collect(),
        }
    }

    #[test]
    fn many_are_told_the_same_together_as_each_alone() {
        let peers = 1..=13;
        let mut together: Vec<PeerView> = peers.clone().map(|_| PeerView::new()).collect();
        let mut alone: Vec<PeerView> = peers.map(|_| PeerView::new()).collect();
        let rules = ViewRules::default();
        let eye = |index: usize| Some(DVec3::new(index as f64 * 40.0, 0.0, 0.0));
        for tick in [2, 4, 6, 8] {
            let snapshot = world(tick);
            let listeners = together
                .iter_mut()
                .enumerate()
                .map(|(index, view)| Listener {
                    peer: PeerId(index as u64),
                    rules,
                    eye: eye(index),
                    view,
                });
            let told = tell_each(&snapshot, 30.0, 1_100, listeners.collect());
            assert_eq!(told.len(), alone.len());
            for (index, (told, view)) in told.iter().zip(&mut alone).enumerate() {
                let updates = view.updates(&snapshot, eye(index), &rules, 30.0, 1_100);
                let updates: Vec<Vec<u8>> = updates.iter().map(|it| it.encode()).collect();
                assert_eq!(told.peer, PeerId(index as u64));
                assert!(
                    !updates.is_empty() && told.updates == updates,
                    "player {index}"
                );
            }
        }
    }

    #[test]
    fn a_few_are_told_on_one_thread() {
        assert_eq!((threads_for(0), threads_for(7)), (1, 1));
        assert!(threads_for(64) <= MOST_THREADS);
    }
}
