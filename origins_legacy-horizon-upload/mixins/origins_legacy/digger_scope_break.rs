// HEAD on `Game::break_block_as_player` (a custom hook: a raw target). Notes whether this player's dig is
// Shulk's `strong_arms`, for the question "is this tool right for the block?" asked below, which has no player.
fn origins_legacy_digger_scope_break(game: &crate::game::Game<'_>) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    oc::state::set_strong_digger(game.native_on(m::ID) && g::digger_has_power(game, "strong_arms"));
}
