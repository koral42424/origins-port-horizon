// A guest's client started or stopped sprinting: kept for the jump (sprint_jump).
fn origins_legacy_sprint(player: u128, sprinting: bool) {
    crate::game::port_origins_legacy_game::on_sprint(player, sprinting);
}
