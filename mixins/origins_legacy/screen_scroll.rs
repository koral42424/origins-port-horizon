// The wheel over the Origins screen (`native_screen_mouse_scrolled_pre`, named hook).
fn origins_legacy_screen_scroll(
    game: &crate::game::Game<'_>,
    screen: &horizon_client::mod_api::NativeScreenView<'_>,
    scroll: [f64; 2],
    canceled: &mut bool,
) {
    crate::game::port_origins_legacy_gui::scroll(game, screen, scroll, canceled);
}
