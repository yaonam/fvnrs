use eframe::egui::{Align, Layout, Pos2, Rect, Ui, UiBuilder};

use crate::{
    constants::{BUTTON_PADDING, EDGE_PADDING, MENUS_TOP_OFFSET, OVERLAY_H_DIVIDER},
    ui::FvnrsApp,
};

pub(crate) fn padded_ui(ui: &mut Ui) -> Ui {
    let mut padded_ui = ui.new_child(UiBuilder::new().max_rect(Rect::from_center_size(
        ui.max_rect().center(),
        ui.max_rect().size() * (1.0 - 2.0 * EDGE_PADDING),
    )));
    padded_ui.set_clip_rect(padded_ui.max_rect());

    padded_ui
}

pub(crate) fn controls_rect(padded_ui: &Ui) -> Rect {
    let clip_rect = padded_ui.clip_rect();
    let div_x = clip_rect.width() * OVERLAY_H_DIVIDER + clip_rect.left();
    let div_bot: Pos2 = [div_x, clip_rect.bottom()].into();
    Rect::from_two_pos(clip_rect.left_top(), div_bot)
}

pub(crate) fn draw_menu_controls(
    app: &mut FvnrsApp,
    ui: &mut Ui,
    viewport: Rect,
    ctrl_fn: fn(&mut FvnrsApp, &mut Ui),
) {
    draw_menu_controls_with_layout(
        app,
        ui,
        viewport,
        MENUS_TOP_OFFSET,
        Align::LEFT,
        None,
        ctrl_fn,
    );
}

pub(crate) fn draw_menu_controls_with_layout(
    app: &mut FvnrsApp,
    ui: &mut Ui,
    viewport: Rect,
    top_offset: f32,
    align: Align,
    spacing: Option<f32>,
    ctrl_fn: fn(&mut FvnrsApp, &mut Ui),
) {
    ui.style_mut().spacing.button_padding = BUTTON_PADDING;
    if let Some(spacing) = spacing {
        ui.style_mut().spacing.item_spacing.y = spacing;
    }

    ui.scope_builder(
        UiBuilder::new().max_rect(viewport).layout(
            Layout::top_down(align).with_cross_justify(true), // Expand buttons horizontally
        ),
        |ui| {
            ui.set_min_size(viewport.size());
            ui.set_max_size(viewport.size());

            ui.add_space(top_offset);

            ctrl_fn(app, ui);
        },
    );
}
