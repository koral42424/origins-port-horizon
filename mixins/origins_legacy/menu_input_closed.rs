// A server menu with input slots closed (`native_menu_input_closed`): when it is a Shulk's shulker screen, what is in its
// slots is saved and the rest goes back to the player. Server-side; the player's own helpers may see nothing here, so
// the answer is given through `slots`.
fn origins_legacy_menu_input_closed(
    game: &mut crate::game::Game<'_>,
    uuid: u128,
    window: i32,
    slots: &mut Vec<Option<ItemStack>>,
) {
    use crate::game::port_origins_legacy as m;
    if !game.native_on(m::ID) {
        return;
    }
    crate::game::port_origins_legacy_game::on_menu_input_closed(game, uuid, window, slots);
}
