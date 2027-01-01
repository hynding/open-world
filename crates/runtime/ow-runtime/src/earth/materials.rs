//! Materials that a layer makes when it first has something to show.

use ow_port_render::{MaterialDesc, MaterialHandle, RenderPort};

/// The material in `kept`, made from `desc` the first time. Nothing when the renderer cannot
/// make it, and then it is asked again next time.
pub(super) fn once(
    kept: &mut Option<MaterialHandle>,
    render: &mut dyn RenderPort,
    desc: MaterialDesc,
) -> Option<MaterialHandle> {
    if kept.is_none() {
        *kept = render.create_material(desc).ok();
    }
    *kept
}
