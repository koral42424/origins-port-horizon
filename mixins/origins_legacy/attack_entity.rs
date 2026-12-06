// Arachnid's `arthropod`: a player attacks `entity`. The damage hook that follows does not see the attacker's weapon,
// so the Bane of Arthropods level is read here, before the damage, and noted for it.
fn origins_legacy_attack_entity(game: &mut crate::game::Game<'_>, entity: i32, kind: &str) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    if game.native_on(m::ID) {
        g::on_attack_entity(game, entity, kind);
    }
}
