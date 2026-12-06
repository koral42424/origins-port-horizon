// HEAD on `mobs::hostile::register` (a custom hook: a raw target). Feline's `scare_creepers`: a creeper keeps away from a
// player whose origin has the power, as it does from a cat (`AvoidEntityGoal`, 6 blocks, walking 1.0 and running 1.2). The
// goal asks, of the player the mob world shows it, whether it is one of the marked: the view has no identity, only a place.
fn origins_legacy_creeper_scare(m: &mut Mob) {
    use horizon_core::noise::port_origins_legacy_core as oc;
    if m.species() == Species::Creeper {
        m.ai.goals.add(
            3,
            AvoidEntity::new(Avoid::Player, 6.0, 1.0, 1.2).player_when(|_m, player| {
                oc::state::marked_near([player.position.x, player.position.y, player.position.z], oc::MARK_SCARE)
            }),
        );
    }
}
