use eframe::egui::{self, Align, Rect, Ui};
use state::{
    game_state::GameState,
    screens::{OverlayScreenType, SplashType},
};

use crate::{
    animation_player::process_animations,
    constants::MENUS_TOP_OFFSET,
    render::buttons::menu_button_click,
    screens::shared::{controls_rect, draw_menu_controls_with_layout, padded_ui},
    ui::FvnrsApp,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MainMenuAlignment {
    #[default]
    Left,
    Center,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MainMenuConfig {
    pub alignment: MainMenuAlignment,
    pub top_offset: Option<f32>,
    pub width: Option<f32>,
    pub spacing: Option<f32>,
}

impl MainMenuConfig {
    pub fn centered() -> Self {
        Self {
            alignment: MainMenuAlignment::Center,
            ..Default::default()
        }
    }

    pub fn with_top_offset(mut self, top_offset: f32) -> Self {
        self.top_offset = Some(top_offset);
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn with_spacing(mut self, spacing: f32) -> Self {
        self.spacing = Some(spacing);
        self
    }
}

// TODO: Optimize locks
pub(crate) fn draw_main_menu_screen(
    app: &mut FvnrsApp,
    ui: &mut egui::Ui,
    frame: &mut eframe::Frame,
) {
    // Process animations
    let mut core_write = app.engine_core.write();
    let (playable, animation_indices, animation_timestamps_ms) = core_write.get_animation_parts();
    let (render_anim, _) =
        process_animations(ui, playable, animation_indices, animation_timestamps_ms);
    drop(core_write);

    // Draw the images
    if render_anim {
        log::info!("Rendering Main Menu!");
        app.render_textures(frame);
    }
    let image_response = ui.add(
        // Make image clickable
        egui::Image::new((app.egui_game_tex_id, ui.max_rect().size())).sense(egui::Sense::click()),
    );
    let overlay_open = app.engine_core.read().screens.overlay_screen.is_open;
    if !overlay_open && image_response.secondary_clicked() {
        // Open menu
        app.engine_core.write().screens.open_menu();
    }

    // Draw controls
    if !overlay_open {
        let config = app.main_menu_config;
        ui.scope_builder(egui::UiBuilder::new().max_rect(ui.clip_rect()), |ui| {
            let mut padded_ui = padded_ui(ui);
            let padded_rect = padded_ui.clip_rect();
            let base_rect = controls_rect(&padded_ui);
            let width = config.width.unwrap_or_else(|| base_rect.width());
            let (controls_rect, align) = match config.alignment {
                MainMenuAlignment::Left => (
                    Rect::from_min_size(base_rect.min, egui::vec2(width, base_rect.height())),
                    Align::LEFT,
                ),
                MainMenuAlignment::Center => (
                    Rect::from_min_size(
                        egui::pos2(padded_rect.center().x - width / 2.0, padded_rect.top()),
                        egui::vec2(width, padded_rect.height()),
                    ),
                    Align::Center,
                ),
            };
            draw_controls(
                app,
                &mut padded_ui,
                controls_rect,
                config.top_offset.unwrap_or(MENUS_TOP_OFFSET),
                align,
                config.spacing,
            );
        });
    }

    // Handle audio
    let mut core_write = app.engine_core.write();
    let (channel, audio_sources_cache, settings) = core_write.get_audio_parts();
    app.audio
        .handle_audio(channel, audio_sources_cache, settings, ui.ctx());
}

fn draw_controls(
    app: &mut FvnrsApp,
    ui: &mut Ui,
    viewport: Rect,
    top_offset: f32,
    align: Align,
    spacing: Option<f32>,
) {
    draw_menu_controls_with_layout(app, ui, viewport, top_offset, align, spacing, |app, ui| {
        if menu_button_click(ui, "Start") {
            let mut core_write = app.engine_core.write();

            core_write.screens.set_splash(SplashType::Loading);
            core_write.screens.set_game_state(GameState::default());
            core_write.load_scene(app.start_scene);
            core_write.session.start_session();
        }
        if menu_button_click(ui, "Saves") {
            let mut core_write = app.engine_core.write();
            core_write
                .screens
                .set_overlay_screen(OverlayScreenType::Saves);
        }
        if menu_button_click(ui, "Settings") {
            let mut core_write = app.engine_core.write();
            core_write
                .screens
                .set_overlay_screen(OverlayScreenType::Settings);
        }
        if menu_button_click(ui, "About") {
            let mut core_write = app.engine_core.write();
            core_write
                .screens
                .set_overlay_screen(OverlayScreenType::About);
        }
    });
}
