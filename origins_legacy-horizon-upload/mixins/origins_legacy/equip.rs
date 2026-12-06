// Elytrian's `light_armor` (`origins:restrict_armor`): a piece above the limits is taken off again (`on_equip`
// only hears, so it cannot be refused) and goes back to the inventory.
fn origins_legacy_equip(game: &mut crate::game::Game<'_>, slot: &str, new: Option<&ItemStack>) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    if !game.native_on(m::ID) {
        return;
    }
    g::on_equip(game, slot, new);
}
