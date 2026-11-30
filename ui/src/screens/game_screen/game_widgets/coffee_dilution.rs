use eframe::egui::{self, FontId, Grid, RichText, Slider, TextStyle, Ui};
use state::schema::widget_schema::{CoffeeDilutionSchema, WidgetSchema};

use crate::{
    constants::{
        DILUTION_GRID_SPACING, DILUTION_INPUT_TEXT_SIZE, DILUTION_SECTION_TEXT_SIZE,
        LARGE_BUTTON_FONT_SIZE, ROUTE_SLOT_PADDING, WIDGET_PANEL_MARGIN, WIDGET_SUBMIT_SPACE,
        WIDGET_WIDTH_TOLERANCE,
    },
    inputs::handle_jump,
    screens::game_screen::game_widgets::{draw_centered_blurred_panel, submit_button_size},
    ui::FvnrsApp,
};

pub fn draw_coffee_dilution(app: &mut FvnrsApp, ui: &mut Ui) -> bool {
    let blurred_tex_id = app.egui_blurred_tex_id;
    let mut core_write = app.engine_core.write();
    let Some(game_state) = core_write.screens.get_game_state_mut() else {
        return false;
    };
    let Some(widget) = &mut game_state.widget else {
        return false;
    };
    let WidgetSchema::CoffeeDilution(d) = widget else {
        return false;
    };

    let estimated_size = estimate_panel_size(ui);
    let max_width = estimated_size.x + WIDGET_WIDTH_TOLERANCE;
    let mut needs_render = false;
    let mut jump_to_scene: Option<usize> = None;

    draw_centered_blurred_panel(
        ui,
        blurred_tex_id,
        estimated_size,
        max_width,
        |ui| {
            ui.spacing_mut().item_spacing.y = ROUTE_SLOT_PADDING;

            needs_render |= draw_dilution_form(ui, d);

            ui.add_space(WIDGET_SUBMIT_SPACE);
            if ui.vertical_centered(|ui| draw_submit_button(ui)).inner {
                let pass = {
                    if d.r1 == 0 && d.r2 == 0 {
                        false
                    } else {
                        let c_diluted =
                            1.5 * (d.c1 * d.r1 + d.c2 * d.r2) as f32 / (d.r1 + d.r2) as f32;
                        let s_diluted =
                            0.75 * (d.s1 * d.r1 + d.s2 * d.r2) as f32 / (d.r1 + d.r2) as f32;

                        c_diluted == d.c_target as f32 && s_diluted == d.s_target as f32
                    }
                };
                if pass {
                    jump_to_scene = Some(d.pass_scene_id);
                } else {
                    jump_to_scene = Some(d.fail_scene_id);
                }
            }
        },
    );

    if let Some(scene_id) = jump_to_scene {
        drop(core_write);
        handle_jump(app, scene_id);

        return true;
    }

    needs_render
}

/// Returns true if the route button was clicked.
fn draw_dilution_form(ui: &mut Ui, d: &mut CoffeeDilutionSchema) -> bool {
    let section_font = FontId::proportional(DILUTION_SECTION_TEXT_SIZE);
    let input_font = FontId::proportional(DILUTION_INPUT_TEXT_SIZE);

    let s = ui.style_mut();
    // Slider value text
    s.text_styles.insert(TextStyle::Button, input_font.clone());

    ui.horizontal_top(|ui| {
        Grid::new("game_widget_coffee_dilution_cs_grid").show(ui, |ui| {
            ui.label("");
            ui.label(RichText::new("Cup 1").font(section_font.clone()));
            ui.label(RichText::new("Cup 2").font(section_font.clone()));

            ui.end_row();

            ui.label(RichText::new("Cream (1.5)").font(input_font.clone()));
            ui.add(Slider::new(&mut d.c1, 0..=5).step_by(1.0));
            ui.add(Slider::new(&mut d.c2, 0..=5).step_by(1.0));

            ui.end_row();

            ui.label(RichText::new("Sugar (0.75)").font(input_font.clone()));
            ui.add(Slider::new(&mut d.s1, 0..=5).step_by(1.0));
            ui.add(Slider::new(&mut d.s2, 0..=5).step_by(1.0));
        });

        ui.add_space(DILUTION_GRID_SPACING);

        Grid::new("game_widget_coffee_dilution_r_grid").show(ui, |ui| {
            ui.label("");
            ui.label(RichText::new("Ratio").font(section_font.clone()));

            ui.end_row();

            ui.label(RichText::new("Cup 1").font(input_font.clone()));
            ui.add(Slider::new(&mut d.r1, 1..=5).step_by(1.0));

            ui.end_row();

            ui.label(RichText::new("Cup 2").font(input_font.clone()));
            ui.add(Slider::new(&mut d.r2, 1..=5).step_by(1.0));
        });
    });

    false
}

fn draw_submit_button(ui: &mut Ui) -> bool {
    ui.button(RichText::new("Submit").font(FontId::proportional(LARGE_BUTTON_FONT_SIZE)))
        .clicked()
}

fn estimate_panel_size(ui: &Ui) -> egui::Vec2 {
    let section_font = FontId::proportional(DILUTION_SECTION_TEXT_SIZE);
    let input_font = FontId::proportional(DILUTION_INPUT_TEXT_SIZE);
    let text_color = ui.visuals().text_color();
    let spacing = ui.spacing();

    let label_galley =
        ui.painter()
            .layout_no_wrap("Sugar (0.75)".to_string(), input_font, text_color);
    let section_galley =
        ui.painter()
            .layout_no_wrap("Cup 1".to_string(), section_font, text_color);

    let slider_col_w =
        spacing.slider_width + spacing.item_spacing.x + spacing.interact_size.x;
    let col_w = section_galley.size().x.max(slider_col_w);
    let grid1_w = label_galley.size().x + spacing.item_spacing.x * 2.0 + col_w * 2.0;
    let grid2_w = label_galley.size().x + spacing.item_spacing.x + col_w;
    let forms_w = grid1_w + DILUTION_GRID_SPACING + spacing.item_spacing.x * 2.0 + grid2_w;

    let row0_h = section_galley.size().y.max(spacing.interact_size.y);
    let input_row_h = label_galley.size().y.max(spacing.interact_size.y);
    let grids_h = row0_h + input_row_h * 2.0 + ROUTE_SLOT_PADDING * 2.0;

    let submit_size = submit_button_size(ui);
    egui::vec2(
        forms_w.max(submit_size.x) + WIDGET_PANEL_MARGIN * 2.0,
        grids_h
            + ROUTE_SLOT_PADDING
            + WIDGET_SUBMIT_SPACE
            + submit_size.y
            + WIDGET_PANEL_MARGIN * 2.0,
    )
}
