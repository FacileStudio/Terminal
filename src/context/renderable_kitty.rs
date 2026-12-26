use super::renderable::RenderableContent;
use terminal_backend::crosswords::Crosswords;
use terminal_backend::event::EventListener;

pub(super) fn sync_kitty_graphics<U: EventListener>(
    content: &mut RenderableContent,
    terminal: &mut Crosswords<U>,
) {
    if !terminal.graphics.kitty_graphics_dirty {
        content.kitty_graphics_dirty = false;
        return;
    }
    content.kitty_virtual_placements = terminal.graphics.kitty_virtual_placements.clone();
    content.kitty_images = terminal.graphics.kitty_images.clone();
    let mut placements: Vec<_> = terminal
        .graphics
        .kitty_placements
        .values()
        .filter(|p| terminal.graphics.kitty_images.contains_key(&p.image_id))
        .cloned()
        .collect();
    placements.sort_by_key(|p| (p.z_index, p.image_id, p.placement_id));
    content.kitty_placements = placements;
    content.atlas_placements = terminal.graphics.atlas_placements.clone();
    content.kitty_graphics_dirty = true;
    terminal.graphics.kitty_graphics_dirty = false;
}
