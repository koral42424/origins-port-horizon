// Once a tick for every player: keeps the entity id -> origin table the id-only hooks read
// (breathing, damage) in step with each player's choice.
fn origins_legacy_player_tick(game: &mut crate::game::Game<'_>) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if !game.native_on(m::ID) {
        return;
    }
    let Some(player) = game.native_acting_player() else {
        // Not a guest: the window's own player (single player, or the host). Their origin is read for the world.
        g::owner_sync(game);
        g::host_sync(game);
        g::mark_owner(game);
        oc::state::set_owner_air(None);
        return;
    };
    // The window predicts its own air without the breathing hook; give it the server's value after the guest's
    // breathing tick. Only the owner is published: a guest's window has its own process. `hub_owner` is out of reach
    // here (`tick_lan` takes the hub out of the game for the players' turn), so ask the shared state, which
    // `owner_sync` fills from the hub before it.
    if g::is_integrated(game) && oc::state::is_owner(player.uuid) {
        oc::state::set_owner_air(game.player.as_ref().map(|p| p.air));
    }
    g::sync_entity(game, player.entity_id, player.uuid);
    g::mark_player(game, player.uuid, player.position);
}
