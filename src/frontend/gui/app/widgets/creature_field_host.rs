//! The game's side of the creature field: builds the renderer's
//! `CreatureFieldView` from live `AppCore` state. Kept out of
//! creature_field.rs so the renderer itself imports no application state.

use super::super::WidgetRenderSettings;
use super::creature_field::CreatureFieldView;
use crate::core::AppCore;

impl<'a> CreatureFieldView<'a> {
    /// The game's view: per-window options come from the layout def named
    /// `window_name` (shared with the TUI), everything else from live state.
    pub(in crate::frontend::gui) fn from_app_core(
        app_core: &'a AppCore,
        window_name: &str,
        settings: &'a WidgetRenderSettings,
    ) -> Self {
        let (show_grid, show_order) = match app_core
            .layout
            .windows
            .iter()
            .find(|w| w.name() == window_name)
        {
            Some(crate::config::WindowDef::CreatureField { data, .. }) => {
                (data.show_grid, data.show_order)
            }
            _ => (true, false),
        };
        let game_state = &app_core.game_state;
        // Server "now" (unix seconds) for this frame. A computed instant,
        // not a stored copy of the clock offset — that has exactly one
        // owner (`MessageProcessor`, enforced by tests/architecture.rs).
        let now_server = chrono::Utc::now().timestamp() + app_core.server_time_offset();
        let gameobj = app_core.gameobj_data_cached();
        Self {
            field: &app_core.creature_field,
            creatures: &game_state.room_creatures,
            current_target: &game_state.target_list.current_target,
            eval_condition: Box::new(move |cond, flags| {
                crate::core::conditions::eval_condition_for_creature(
                    cond, game_state, now_server, gameobj, flags,
                )
            }),
            effect_severity: Box::new(move |exist, name| {
                game_state.creature_effect_severity(exist, name)
            }),
            show_grid,
            show_order,
            creature_art: settings.creature_art.as_ref(),
            scene: settings.scene.as_deref(),
        }
    }
}
