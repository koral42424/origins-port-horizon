// Draws the Origins mod's own screen (`native_screen_render_post`, named hook).
fn origins_legacy_screen_render(
    game: &crate::game::Game<'_>,
    batch: &mut horizon_client::hud::HudBatch,
    screen: &horizon_client::mod_api::NativeScreenView<'_>,
) {
    crate::game::port_origins_legacy_gui::draw(game, batch, screen);
}
