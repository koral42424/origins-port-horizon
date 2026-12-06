// HEAD on `Game::glider_worn` (a custom hook: a raw target; `LivingEntity.canGlide`). Elytrian's `elytra`
// (`origins:elytra_flight`): the window's own player (single player's owner, or the host) can glide with no
// glider worn. The question starts and keeps a glide (`sync_player_body`) and is asked again for the server's
// copy of the owner (`player_spawn`, the glide event). `wear_glider` finds no piece to wear and does nothing.
fn origins_legacy_glider_worn(game: &crate::game::Game<'_>) -> std::ops::ControlFlow<bool> {
    use crate::game::port_origins_legacy as m;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if !game.native_on(m::ID) {
        return std::ops::ControlFlow::Continue(());
    }
    match oc::state::host_origin() {
        Some(origin) if oc::glides_without_elytra(&origin) => std::ops::ControlFlow::Break(true),
        _ => std::ops::ControlFlow::Continue(()),
    }
}
