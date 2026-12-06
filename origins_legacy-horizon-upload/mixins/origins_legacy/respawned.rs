// A player respawned (`player_respawned`, a server hook): a Blazeborn without a bed or respawn anchor is sent
// to the Nether again (`nether_spawn`). A hook cannot run a command or move a player to another level itself:
// it queues them for the server's tick.
fn origins_legacy_respawned(game: &mut crate::game::Game<'_>, player: u128, name: &str) {
    use crate::game::port_origins_legacy as m;
    if !game.native_on(m::ID) {
        return;
    }
    crate::game::port_origins_legacy_game::on_respawned(game, player, name);
}
