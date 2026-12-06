// HEAD (cancellable) on `sculk::Game::entity_motion_events` (a custom hook: a raw target; `Entity.move`'s emission of
// footsteps, swimming, landing and splashes). Feline's `velvet_paws` (`origins:prevent_game_event`, `minecraft:step`): a
// player whose origin has it makes none of those vibrations, so a sculk sensor does not hear them and a warden is not drawn.
// (It also silences landing and splashing, which the original keeps: the one function emits all four.) `who` says a
// player is moving, not which, so the place `at` is matched to the marked players.
fn origins_legacy_velvet_paws(who: Who, at: [f64; 3]) -> std::ops::ControlFlow<()> {
    use horizon_core::noise::port_origins_legacy_core as oc;
    if matches!(who, Who::Player) && oc::state::marked_near(at, oc::MARK_VELVET) {
        std::ops::ControlFlow::Break(())
    } else {
        std::ops::ControlFlow::Continue(())
    }
}
