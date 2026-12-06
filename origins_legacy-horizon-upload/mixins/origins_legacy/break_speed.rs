// A custom hook: `native_break_speed` (NeoForge's PlayerEvent.BreakSpeed) is not in Horizon's hook catalog, so
// the bundle attaches to the function itself. It runs wherever a dig is worked out, for the digger of that
// Game: single player's own player, or each guest on a host (the helpers read them). Shulk's and Feline's
// stone, Merling's water.
fn origins_legacy_break_speed(
    game: &crate::game::Game<'_>,
    pos: [i32; 3],
    state: horizon_world::registry::BlockStateId,
    original: f32,
    speed: &mut f32,
) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if !game.native_on(m::ID) {
        return;
    }
    let Some(origin) = g::digger_origin(game) else {
        return;
    };
    let context = g::break_context(game, pos, state, original);
    *speed = oc::break_speed(&origin, *speed, &context);
}
