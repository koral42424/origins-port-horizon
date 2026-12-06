// The selection menu closed (picked, escaped, or another menu came): it is no longer the player's.
fn origins_legacy_menu_closed(uuid: u128, window: i32) {
    use horizon_core::noise::port_origins_legacy_core as oc;
    if oc::state::menu_window(uuid) == Some(window) {
        oc::state::menu_closed(uuid);
    }
}
