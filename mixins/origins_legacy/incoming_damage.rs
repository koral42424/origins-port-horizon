// `origins:invulnerability`: Feline takes no fall damage, Blazeborn no fire damage; and the damage taken
// that changes: Elytrian's kinetic damage, Blazeborn's snowballs.
fn origins_legacy_incoming_damage(
    entity: i32,
    causing: i32,
    kind: &str,
    damage_type: &str,
    amount: &mut f32,
    canceled: &mut bool,
) {
    use horizon_core::noise::port_origins_legacy_core as oc;
    if kind != "minecraft:player" {
        return;
    }
    if let Some(origin) = oc::state::origin_of_entity(i64::from(entity)) {
        if oc::invulnerable_to(&origin, damage_type) {
            *canceled = true;
            return;
        }
        *amount += oc::snowball_damage_bonus(&origin, damage_type, *amount);
        // Arachnid's `arthropod`: the blow noted by `attack_entity` (Bane of Arthropods) does its extra damage.
        *amount += oc::arthropod_bonus(&origin, oc::state::take_bane(causing, entity));
        // Merling's `aquatic`: the same for Impaling.
        *amount += oc::aquatic_bonus(&origin, oc::state::take_impaling(causing, entity));
        *amount *= oc::damage_taken_factor(&origin, damage_type);
    }
}
