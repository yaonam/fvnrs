use std::sync::Arc;

use eframe::egui::{self, Align, FontId, Galley, TextFormat, Ui, UiBuilder, text::LayoutJob};
use state::schema::widget_schema::WidgetSchema;

use crate::{
    constants::{
        ROUTE_SLOT_CORNER_RADIUS, ROUTE_SLOT_HEIGHT, ROUTE_SLOT_INNER_PADDING, ROUTE_SLOT_PADDING,
        ROUTE_SLOT_TEXT_SIZE, ROUTE_SLOT_WIDTH, WIDGET_BLUR_FILL, WIDGET_BORDER_STROKE,
        WIDGET_HOVERED_BORDER_STROKE, WIDGET_HOVERED_FILL,
    },
    inputs::handle_jump,
    render::blur::blurred_rect_shape,
    screens::game_screen::game_widgets::widget_center,
    ui::FvnrsApp,
};

pub fn draw_route_select(app: &mut FvnrsApp, ui: &mut Ui) -> bool {
    let blurred_tex_id = app.egui_blurred_tex_id;
    let mut core_write = app.engine_core.write();
    let Some(game_state) = core_write.screens.get_game_state_mut() else {
        return false;
    };
    let Some(widget) = &game_state.widget else {
        return false;
    };
    let WidgetSchema::RouteSelect { routes } = widget else {
        return false;
    };

    let viewport = ui.max_rect();
    let text_color = ui.visuals().text_color();
    let wrap_width = ROUTE_SLOT_WIDTH - ROUTE_SLOT_INNER_PADDING.x * 2.0;
    let font_id = FontId::proportional(ROUTE_SLOT_TEXT_SIZE);

    let laid_out: Vec<_> = routes
        .iter()
        .map(|route| {
            let mut job = LayoutJob::single_section(
                route.description.clone(),
                TextFormat {
                    font_id: font_id.clone(),
                    color: text_color,
                    ..Default::default()
                },
            );
            job.halign = Align::Center;
            job.wrap.max_width = wrap_width;
            let galley = ui.painter().layout_job(job);
            let height =
                (galley.size().y + ROUTE_SLOT_INNER_PADDING.y * 2.0).max(ROUTE_SLOT_HEIGHT);
            (route.scene_id, galley, height)
        })
        .collect();

    let spacing_total = laid_out.len().saturating_sub(1) as f32 * ROUTE_SLOT_PADDING;
    let total_height = laid_out.iter().map(|(_, _, h)| *h).sum::<f32>() + spacing_total;
    let rect = egui::Rect::from_center_size(
        widget_center(viewport),
        egui::vec2(ROUTE_SLOT_WIDTH, total_height),
    );

    let mut jump_to_scene: Option<usize> = None;

    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.spacing_mut().item_spacing.y = ROUTE_SLOT_PADDING;

        for (scene_id, galley, height) in laid_out {
            if draw_route_button(ui, blurred_tex_id, viewport, galley, height) {
                jump_to_scene = Some(scene_id);
            }
        }
    });

    if let Some(scene_id) = jump_to_scene {
        drop(core_write);
        handle_jump(app, scene_id);

        return true;
    }

    false
}

/// Returns true if the route button was clicked.
fn draw_route_button(
    ui: &mut Ui,
    blurred_tex_id: egui::TextureId,
    viewport: egui::Rect,
    galley: Arc<Galley>,
    height: f32,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ROUTE_SLOT_WIDTH, height), egui::Sense::click());

    ui.painter().add(blurred_rect_shape(
        blurred_tex_id,
        viewport,
        rect,
        ROUTE_SLOT_CORNER_RADIUS,
    ));

    let (fill, stroke) = if response.hovered() {
        (WIDGET_HOVERED_FILL, WIDGET_HOVERED_BORDER_STROKE)
    } else {
        (WIDGET_BLUR_FILL, WIDGET_BORDER_STROKE)
    };
    ui.painter().rect(
        rect,
        ROUTE_SLOT_CORNER_RADIUS,
        fill,
        stroke,
        egui::StrokeKind::Inside,
    );

    let galley_pos = rect.center() - galley.rect.center().to_vec2();
    ui.painter()
        .galley(galley_pos, galley, ui.visuals().text_color());

    response.clicked()
}
