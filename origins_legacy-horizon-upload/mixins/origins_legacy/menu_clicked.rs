// A click in the origin selection menu: the icon in the slot is the player's origin.
fn origins_legacy_menu_clicked(game: &mut crate::game::Game<'_>, uuid: u128, window: i32, slot: i32) {
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if oc::state::menu_window(uuid) != Some(window) {
        return;
    }
    if let Some(origin) = oc::origin_in_slot(slot) {
        g::choose_from_menu(game, uuid, origin);
    }
}
