//! The trees of a tile drawn again: when one has come down, lost a limb, burns, has grown, or has
//! other leaves with the season. All the trees of a busy tile take some 50 ms of a page to make, so
//! a job makes them, some in each step.

use super::{BuiltLayer, CHANGED_PRIORITY, DrawnBuilt, Part, away_m, felled_in, look_of, trees_of};
use crate::earth::split_mesh::{Cutting, Packing, ReadySurfaces};
use crate::earth::tiles::TileInbox;
use crate::ports::ClientPorts;
use crate::steps::{self, Rest, Step};
use ow_built::{Building, BuiltMesh, BuiltTile, Tree, TreeLook, add_trees_look};
use ow_geo::{Geodetic, TileId};
use ow_math::DVec3;
use ow_port_render::MeshPacker;
use ow_port_task::TaskId;
use std::sync::Arc;

/// How many trees are made in one step: a few milliseconds of a page.
const TREES_AT_A_TIME: usize = 40;

/// The trees of a tile as they have been made, and what they were made from.
struct MadeTrees {
    trees: Arc<Vec<Tree>>,
    felled: Vec<(u32, TreeLook)>,
    near: bool,
    day: f64,
    ready: ReadySurfaces<Part>,
}

/// Makes the mesh of the trees of a tile, as they look from among them or from further off, and
/// on a day of the year.
pub(super) fn grow(
    id: TileId,
    (trees, buildings): (Arc<Vec<Tree>>, Arc<Vec<Building>>),
    felled: Vec<(u32, TreeLook)>,
    (near, day): (bool, f64),
) -> Step<BuiltMesh> {
    if !near {
        return Step::more(move || {
            Step::Done(trees_of(id, (&trees, &buildings), &felled, (near, day)))
        });
    }
    let mut tile = BuiltTile::empty(id);
    tile.trees = trees.to_vec();
    tile.buildings = buildings.to_vec();
    let mesh = BuiltMesh::new(&tile);
    grow_on(tile, mesh, (felled, day), 0)
}

fn grow_on(
    tile: BuiltTile,
    mut mesh: BuiltMesh,
    (felled, day): (Vec<(u32, TreeLook)>, f64),
    from: usize,
) -> Step<BuiltMesh> {
    if from >= tile.trees.len() {
        return Step::Done(mesh);
    }
    Step::more(move || {
        let to = from + TREES_AT_A_TIME;
        let look = |index| look_of(&felled, index);
        add_trees_look(&mut mesh, &tile, &look, day, from..to);
        grow_on(tile, mesh, (felled, day), to)
    })
}

impl DrawnBuilt {
    fn replanted(
        &self,
        id: TileId,
        felled: Vec<(u32, TreeLook)>,
        packer: MeshPacker,
    ) -> Rest<MadeTrees> {
        let (trees, buildings) = (Arc::clone(&self.trees), Arc::clone(&self.buildings));
        let (near, day) = (self.near, self.day);
        Box::new(move || {
            let from = (Arc::clone(&trees), buildings);
            grow(id, from, felled.clone(), (near, day)).then(move |mesh| {
                let cut = vec![(Part::Trees, Cutting::of(mesh, Vec::new()))];
                Packing::of(packer, id.level).ready_all(cut, move |ready| {
                    Step::Done(MadeTrees {
                        trees,
                        felled,
                        near,
                        day,
                        ready,
                    })
                })
            })
        })
    }

    /// Whether trees that have been made are those it has now.
    fn has_still(&self, made: &MadeTrees) -> bool {
        Arc::ptr_eq(&self.trees, &made.trees) && self.near == made.near && self.day == made.day
    }
}

impl BuiltLayer {
    /// Draws the trees again of the tiles where they look otherwise than they are drawn, the
    /// nearest to `eye` first, in Earth-centred metres. Those of one tile are made at a time, and
    /// its old ones stay until then.
    pub fn plant_again(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox, eye: DVec3) {
        if self.planting.is_none() {
            self.planting = self.next_planting(ports, eye);
        }
        let Some((wanted, job)) = self.planting else {
            return;
        };
        inbox.collect_jobs(ports);
        let Some(((), output)) = inbox.take_job(|id| (id == job).then_some(())) else {
            return;
        };
        self.planting = None;
        let mut made: Option<MadeTrees> = steps::outcome(output);
        self.tiles.rework(|content, id, drawn, shown| {
            if id != wanted {
                return;
            }
            // A job that failed is not begun again, and the old trees stay. What has changed
            // meanwhile is made the next time round.
            let Some(made) = made.take() else {
                drawn.replant = false;
                return;
            };
            if !drawn.has_still(&made) {
                return;
            }
            for (part, pieces) in made.ready {
                let _ = content.redraw_pieces(ports.render.as_mut(), part, pieces, drawn, shown);
            }
            drawn.replant = made.felled != felled_in(&content.damage, id);
            drawn.felled = made.felled;
        });
    }

    fn next_planting(&mut self, ports: &mut ClientPorts, eye: DVec3) -> Option<(TileId, TaskId)> {
        let eye = Geodetic::from_ecef(eye);
        let packer = ports.render.mesh_packer();
        let nearest = (self.tiles.held())
            .filter(|(_, drawn, _)| drawn.replant)
            .map(|(id, _, shown)| (id, !shown, away_m(id, eye)))
            .min_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)))?;
        let mut make = None;
        self.tiles.rework(|content, id, drawn, _| {
            if id == nearest.0 {
                make = Some(drawn.replanted(id, felled_in(&content.damage, id), packer));
            }
        });
        let job = steps::spawn(ports.task.as_mut(), CHANGED_PRIORITY, make?);
        Some((nearest.0, job))
    }
}
