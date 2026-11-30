use eframe::egui::{self, FontId, Frame, Ui};
use state::schema::widget_schema::WidgetSchema;

use crate::{
    constants::{
        CONTROLS_ROW_HEIGHT, HUD_HEIGHT_RATIO, LARGE_BUTTON_FONT_SIZE, WIDGET_BLUR_FILL,
        WIDGET_BORDER_STROKE, WIDGET_PANEL_CORNER_RADIUS, WIDGET_PANEL_MARGIN, WIDGET_PANEL_SHADOW,
    },
    render::blur::blurred_rect_shape,
    ui::FvnrsApp,
};

mod coffee_dilution;
mod multiple_choice;
mod route_select;

#[derive(Clone, Copy)]
enum WidgetKind {
    RouteSelect,
    MultipleChoice,
    CoffeeDilution,
}

pub(crate) fn draw_game_widgets(app: &mut FvnrsApp, ui: &mut egui::Ui) -> bool {
    let widget = {
        let core_read = app.engine_core.read();
        let Some(game_state) = core_read.screens.get_game_state() else {
            return false;
        };
        let Some(widget) = &game_state.widget else {
            return false;
        };
        match widget {
            WidgetSchema::RouteSelect { .. } => WidgetKind::RouteSelect,
            WidgetSchema::MultipleChoice { .. } => WidgetKind::MultipleChoice,
            WidgetSchema::CoffeeDilution { .. } => WidgetKind::CoffeeDilution,
        }
    };

    match widget {
        WidgetKind::RouteSelect => route_select::draw_route_select(app, ui),
        WidgetKind::MultipleChoice => multiple_choice::draw_multiple_choice(app, ui),
        WidgetKind::CoffeeDilution => coffee_dilution::draw_coffee_dilution(app, ui),
    }
}

pub(super) fn widget_center(viewport: egui::Rect) -> egui::Pos2 {
    egui::pos2(
        viewport.center().x,
        (viewport.height() * (1.0 - HUD_HEIGHT_RATIO) - CONTROLS_ROW_HEIGHT) / 2.0,
    )
}

pub(super) fn submit_button_size(ui: &Ui) -> egui::Vec2 {
    let galley = ui.painter().layout_no_wrap(
        "Submit".to_string(),
        FontId::proportional(LARGE_BUTTON_FONT_SIZE),
        ui.visuals().text_color(),
    );
    let padding = ui.spacing().button_padding * 2.0;
    egui::vec2(
        (galley.size().x + padding.x).max(ui.spacing().interact_size.x),
        (galley.size().y + padding.y).max(ui.spacing().interact_size.y),
    )
}

/// Draws `add_contents` inside a centered panel with a blurred game backdrop and darkened frame.
pub(super) fn draw_centered_blurred_panel<R>(
    ui: &mut egui::Ui,
    blurred_tex_id: egui::TextureId,
    estimated_size: egui::Vec2,
    max_width: f32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let viewport = ui.max_rect();
    let center = widget_center(viewport);
    let size_id = egui::Id::new((
        "centered_blurred_panel_size",
        estimated_size.x.to_bits(),
        estimated_size.y.to_bits(),
    ));
    let panel_size = ui
        .ctx()
        .data(|d| d.get_temp::<egui::Vec2>(size_id))
        .unwrap_or(estimated_size);
    let effective_max_width = max_width.max(panel_size.x);

    let min = egui::pos2(
        (center.x - panel_size.x / 2.0).max(viewport.left()),
        (center.y - panel_size.y / 2.0).max(viewport.top()),
    );
    let scope_rect = egui::Rect::from_min_size(
        min,
        egui::vec2(
            effective_max_width.min(viewport.right() - min.x),
            (viewport.bottom() - min.y).max(panel_size.y),
        ),
    );

    ui.scope_builder(egui::UiBuilder::new().max_rect(scope_rect), |ui| {
        let blur_idx = ui.painter().add(egui::Shape::Noop);

        let frame = Frame::default()
            .fill(WIDGET_BLUR_FILL)
            .corner_radius(WIDGET_PANEL_CORNER_RADIUS)
            .stroke(WIDGET_BORDER_STROKE)
            .inner_margin(WIDGET_PANEL_MARGIN)
            .shadow(WIDGET_PANEL_SHADOW);

        let resp = frame.show(ui, |ui| {
            ui.set_max_width(max_width - WIDGET_PANEL_MARGIN * 2.0);
            add_contents(ui)
        });

        let actual_size = resp.response.rect.size();
        if (actual_size - panel_size).abs().max_elem() > 1.0 {
            ui.ctx().data_mut(|d| d.insert_temp(size_id, actual_size));
            ui.ctx().request_repaint();
        }

        ui.painter().set(
            blur_idx,
            blurred_rect_shape(
                blurred_tex_id,
                viewport,
                resp.response.rect,
                WIDGET_PANEL_CORNER_RADIUS,
            ),
        );

        resp.inner
    })
    .inner
}
