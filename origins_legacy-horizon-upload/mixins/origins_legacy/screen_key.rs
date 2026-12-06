// A key while the Origins screen is open (`native_screen_key_pressed_pre`, named hook). Escape is queued as a
// close so the next tick restores the game's input capture along with the screen state; other keys are left alone.
fn origins_legacy_screen_key(
    game: &crate::game::Game<'_>,
    screen: &horizon_client::mod_api::NativeScreenView<'_>,
    key: &str,
) {
    crate::game::port_origins_legacy_gui::key(game, screen, key);
}
