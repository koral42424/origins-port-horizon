// A guest player started or stopped fall flying (API 222): remembered, so Elytrian's `aerial_combatant`
// can ask whether the player who lands a hit is gliding. The player's data has no such flag to read.
fn origins_legacy_toggle_glide(game: &mut crate::game::Game<'_>, player: u128, gliding: bool) {
    use crate::game::port_origins_legacy as m;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if !game.native_on(m::ID) {
        return;
    }
    oc::state::set_gliding(player, gliding);
}
