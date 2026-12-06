// A guest jumped from the ground: a sprinting Feline's jump is higher (sprint_jump).
fn origins_legacy_jump(game: &mut crate::game::Game<'_>, player: u128) {
    crate::game::port_origins_legacy_game::on_jump(game, player);
}
