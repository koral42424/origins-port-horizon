// A click on the Origins screen (`native_screen_mouse_button_pressed_pre`, named hook).
fn origins_legacy_screen_press(
    game: &crate::game::Game<'_>,
    screen: &horizon_client::mod_api::NativeScreenView<'_>,
    button: i32,
    canceled: &mut bool,
) {
    crate::game::port_origins_legacy_gui::press(game, screen, button, canceled);
}
