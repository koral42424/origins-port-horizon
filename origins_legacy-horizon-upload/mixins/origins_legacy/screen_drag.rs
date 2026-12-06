// A held thumb on the Origins scrollbar (`native_screen_mouse_dragged_pre`, named hook).
fn origins_legacy_screen_drag(
    game: &crate::game::Game<'_>,
    screen: &horizon_client::mod_api::NativeScreenView<'_>,
    button: i32,
    delta: [f32; 2],
    canceled: &mut bool,
) {
    crate::game::port_origins_legacy_gui::drag(game, screen, button, delta, canceled);
}
