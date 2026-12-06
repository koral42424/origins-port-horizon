// Avian's `fresh_air` (`origins:prevent_sleep`): a bed below the origin's height refuses the sleep, the way
// vanilla's own refusals do (no message; the original's text `origins.avian_sleep_fail` is not shown).
fn origins_legacy_can_sleep(
    game: &mut crate::game::Game<'_>,
    player: u128,
    pos: [i32; 3],
    problem: &mut Option<String>,
) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if !game.native_on(m::ID) {
        return;
    }
    if let Some(origin) = g::origin_of(game, player) {
        if oc::prevents_sleep(&origin, pos[1]) {
            *problem = Some("other_problem".to_owned());
        }
    }
}
