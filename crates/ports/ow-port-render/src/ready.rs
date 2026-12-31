//! Meshes made ready for the renderer ahead of time.

use crate::MeshData;
use std::any::Any;
use std::fmt;

/// A mesh that has been laid out for a renderer and only has to be handed over.
///
/// To check and pack a large mesh takes milliseconds, which a frame does not have. A job does
/// that beside the frame, with the [`MeshPacker`] of the renderer it is for.
pub struct ReadyMesh {
    bytes: u64,
    made: Made,
}

enum Made {
    /// The mesh as it was, and how far each vertex may be moved, in metres.
    Plain(Box<(MeshData, f32)>),
    /// What an adapter has made of it, which nobody else looks into.
    Own(Box<dyn Any + Send>),
}

/// Makes a mesh ready whose vertices may each be moved so far along any axis, in metres. It
/// holds nothing of the renderer and works on any thread.
pub type MeshPacker = fn(MeshData, f32) -> ReadyMesh;

impl ReadyMesh {
    /// The mesh as it is, for a renderer that does all there is to do as it takes it, and for
    /// one that is unsound: whoever takes it says why.
    pub fn plain(mesh: MeshData, within_m: f32) -> Self {
        Self {
            bytes: mesh.packed_bytes(within_m),
            made: Made::Plain(Box::new((mesh, within_m))),
        }
    }

    /// What an adapter made of a mesh that takes `bytes` of graphics memory.
    pub fn own<T: Any + Send>(bytes: u64, made: T) -> Self {
        Self {
            bytes,
            made: Made::Own(Box::new(made)),
        }
    }

    /// How many bytes of graphics memory it takes.
    pub fn bytes(&self) -> u64 {
        self.bytes
    }

    /// The mesh and how far each vertex may be moved, or itself when an adapter made something
    /// of its own of it.
    pub fn into_plain(self) -> Result<(MeshData, f32), Self> {
        match self.made {
            Made::Plain(plain) => Ok(*plain),
            made @ Made::Own(_) => Err(Self { made, ..self }),
        }
    }

    /// What an adapter made of it, or itself when that was another adapter or none.
    pub fn into_own<T: Any>(self) -> Result<T, Self> {
        let bytes = self.bytes;
        match self.made {
            Made::Own(made) => made.downcast::<T>().map(|made| *made).map_err(|made| Self {
                bytes,
                made: Made::Own(made),
            }),
            made @ Made::Plain(_) => Err(Self { bytes, made }),
        }
    }
}

impl fmt::Debug for ReadyMesh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadyMesh")
            .field("bytes", &self.bytes)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_own_adapter_looks_into_a_ready_mesh() {
        let own = ReadyMesh::own(12, "packed");
        assert_eq!(own.bytes(), 12);
        let own = own.into_plain().unwrap_err().into_own::<u8>().unwrap_err();
        assert_eq!(own.into_own::<&str>().unwrap(), "packed");
    }

    #[test]
    fn a_plain_one_is_the_mesh_as_it_was() {
        let mesh = MeshData {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            indices: vec![0, 1, 2],
            ..MeshData::default()
        };
        let ready = ReadyMesh::plain(mesh.clone(), 0.01);
        assert_eq!(ready.bytes(), mesh.packed_bytes(0.01));
        let ready = ready.into_own::<&str>().unwrap_err();
        assert_eq!(ready.into_plain().unwrap(), (mesh, 0.01));
    }
}
