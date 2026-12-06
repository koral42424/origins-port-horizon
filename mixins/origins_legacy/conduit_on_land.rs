// ConduitBlockEntity.applyEffects just ran: a Merling on land within reach gets conduit power too (conduit_power_on_land).
// Raw target of commit 8a1e413: a private method of the game, patched at its return.
fn origins_legacy_conduit_on_land(game: &mut crate::game::Game<'_>, pos: [i32; 3], frames: usize) {
    crate::game::port_origins_legacy_game::conduit_power_on_land(game, pos, frames);
}
