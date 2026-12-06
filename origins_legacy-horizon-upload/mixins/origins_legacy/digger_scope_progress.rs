// HEAD on `Game::destroy_progress` (a custom hook: a raw target): the same note for the dig's progress, which
// divides by 30 with the right tool and by 100 without.
fn origins_legacy_digger_scope_progress(game: &crate::game::Game<'_>) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    oc::state::set_strong_digger(game.native_on(m::ID) && g::digger_has_power(game, "strong_arms"));
}
