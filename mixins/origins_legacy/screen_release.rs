// The end of a click or a scrollbar drag on the Origins screen (`native_screen_mouse_button_released_pre`).
fn origins_legacy_screen_release(
    game: &crate::game::Game<'_>,
    screen: &horizon_client::mod_api::NativeScreenView<'_>,
    canceled: &mut bool,
) {
    crate::game::port_origins_legacy_gui::release(game, screen, canceled);
}
