// A player's hit on a mob: Blazeborn's `burning_wrath` (+3 while on fire, read from the player's data, `Fire`)
// and Elytrian's `aerial_combatant` (+100% while fall flying, from the `entity_toggle_glide` hook).
// `causing` is the player's entity id.
fn origins_legacy_incoming_damage_v2(game: &mut crate::game::Game<'_>, causing: i32, amount: &mut f32) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if causing <= 0 || !game.native_on(m::ID) {
        return;
    }
    let Some(origin) = oc::state::origin_of_entity(i64::from(causing)) else {
        return;
    };
    if oc::has_power(&origin, "burning_wrath") {
        *amount += oc::burning_wrath_bonus(&origin, g::entity_on_fire(game, causing));
    }
    if oc::has_power(&origin, "aerial_combatant") {
        if let Some(uuid) = g::uuid_of_entity(game, causing) {
            *amount *= oc::aerial_combatant_factor(&origin, oc::state::is_gliding(uuid));
        }
    }
}
