use eframe::egui::{self, Checkbox, FontId, RichText, Ui};
use state::schema::widget_schema::{MultipleChoiceSchema, WidgetSchema};

use crate::{
    constants::{
        LARGE_BUTTON_FONT_SIZE, ROUTE_SLOT_PADDING, ROUTE_SLOT_TEXT_SIZE, ROUTE_SLOT_WIDTH,
        WIDGET_PANEL_MARGIN, WIDGET_SUBMIT_SPACE, WIDGET_WIDTH_TOLERANCE,
    },
    inputs::handle_jump,
    screens::game_screen::game_widgets::{draw_centered_blurred_panel, submit_button_size},
    ui::FvnrsApp,
};

pub fn draw_multiple_choice(app: &mut FvnrsApp, ui: &mut Ui) -> bool {
    let blurred_tex_id = app.egui_blurred_tex_id;
    let mut core_write = app.engine_core.write();
    let Some(game_state) = core_write.screens.get_game_state_mut() else {
        return false;
    };
    let Some(widget) = &mut game_state.widget else {
        return false;
    };
    let WidgetSchema::MultipleChoice {
        choices,
        max_weight,
        points_threshold,
        pass_scene_id,
        fail_scene_id,
    } = widget
    else {
        return false;
    };

    let estimated_size = estimate_panel_size(ui, choices);
    let max_width = (estimated_size.x + WIDGET_WIDTH_TOLERANCE).min(ROUTE_SLOT_WIDTH);

    let mut needs_render = false;
    let mut jump_to_scene: Option<usize> = None;

    draw_centered_blurred_panel(ui, blurred_tex_id, estimated_size, max_width, |ui| {
        ui.spacing_mut().item_spacing.y = ROUTE_SLOT_PADDING;

        // Check if at max weight
        let weight_sum = choices
            .iter()
            .map(|c| if c.selected { c.weight } else { 0 })
            .sum::<usize>();
        let at_max_weight = weight_sum >= *max_weight;

        for choice in choices.iter_mut() {
            needs_render |= draw_choice_button(ui, choice, at_max_weight);
        }

        ui.add_space(WIDGET_SUBMIT_SPACE);
        if ui.vertical_centered(|ui| draw_submit_button(ui)).inner {
            let points_sum = choices
                .iter()
                .map(|c| if c.selected { c.points } else { 0 })
                .sum::<usize>();
            let at_points_threshold = points_sum >= *points_threshold;
            if at_points_threshold {
                jump_to_scene = Some(*pass_scene_id);
            } else {
                jump_to_scene = Some(*fail_scene_id);
            }
        }
    });

    if let Some(scene_id) = jump_to_scene {
        drop(core_write);
        handle_jump(app, scene_id);

        return true;
    }

    needs_render
}

/// Returns true if the route button was clicked.
fn draw_choice_button(ui: &mut Ui, choice: &mut MultipleChoiceSchema, at_max_weight: bool) -> bool {
    if at_max_weight && !choice.selected {
        ui.add_enabled(
            false,
            Checkbox::new(
                &mut choice.selected,
                RichText::new(&choice.description)
                    .font(egui::FontId::proportional(ROUTE_SLOT_TEXT_SIZE)),
            ),
        );
        false
    } else {
        ui.checkbox(
            &mut choice.selected,
            RichText::new(&choice.description)
                .font(egui::FontId::proportional(ROUTE_SLOT_TEXT_SIZE)),
        )
        .clicked()
    }
}

fn draw_submit_button(ui: &mut Ui) -> bool {
    ui.button(RichText::new("Submit").font(FontId::proportional(LARGE_BUTTON_FONT_SIZE)))
        .clicked()
}

fn estimate_panel_size(ui: &Ui, choices: &[MultipleChoiceSchema]) -> egui::Vec2 {
    let max_content_width = ROUTE_SLOT_WIDTH - WIDGET_PANEL_MARGIN * 2.0;
    let spacing = ui.spacing();
    let checkbox_overhead_x = spacing.icon_width + spacing.icon_spacing;
    let text_wrap_width = max_content_width - checkbox_overhead_x;
    let font_id = FontId::proportional(ROUTE_SLOT_TEXT_SIZE);
    let text_color = ui.visuals().text_color();

    let mut max_row_w = 0.0_f32;
    let mut choices_height = 0.0_f32;
    for choice in choices {
        let galley = ui.painter().layout(
            choice.description.clone(),
            font_id.clone(),
            text_color,
            text_wrap_width,
        );
        max_row_w = max_row_w.max(galley.size().x + checkbox_overhead_x);
        choices_height += galley
            .size()
            .y
            .max(spacing.icon_width)
            .max(spacing.interact_size.y);
    }
    choices_height += choices.len().saturating_sub(1) as f32 * ROUTE_SLOT_PADDING;

    let submit_size = submit_button_size(ui);
    egui::vec2(
        max_row_w.max(submit_size.x).min(max_content_width) + WIDGET_PANEL_MARGIN * 2.0,
        choices_height
            + ROUTE_SLOT_PADDING
            + WIDGET_SUBMIT_SPACE
            + submit_size.y
            + WIDGET_PANEL_MARGIN * 2.0,
    )
}
