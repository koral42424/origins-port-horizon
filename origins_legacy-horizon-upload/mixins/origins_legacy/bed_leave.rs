// A player left their bed: an Avian lays an egg (lay_eggs), handed over by the server's tick.
fn origins_legacy_bed_leave(game: &crate::game::Game<'_>, player: u128) {
    crate::game::port_origins_legacy_game::on_bed_leave(game, player);
}
