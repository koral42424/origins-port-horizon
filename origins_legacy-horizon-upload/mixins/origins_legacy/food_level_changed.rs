// A player's food level changed: a Shulk loses 60% more of it than the game took (more_exhaustion).
fn origins_legacy_food_level_changed(game: &crate::game::Game<'_>, player: u128, from: i32, to: &mut i32) {
    crate::game::port_origins_legacy_game::on_food_level_changed(game, player, from, to);
}
