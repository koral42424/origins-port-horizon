// A player's respawn point is about to change (`player_spawn_point_set`): remembered, so a Blazeborn who set a
// bed or a respawn anchor respawns there and not in the Nether (`nether_spawn`).
fn origins_legacy_spawn_point_set(player: u128, cause: &str) {
    crate::game::port_origins_legacy_game::on_spawn_point_set(player, cause);
}
