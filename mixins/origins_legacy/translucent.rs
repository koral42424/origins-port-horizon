// RETURN on `mobs::render::body_color` (a custom hook: a raw target of the pinned commit). Phantom's
// `translucent`: the hidden Apoli power that dims the body's alpha. The colour is the ABGR vertex tint the
// renderer gives the player model; its high byte is alpha, so lowering it makes the skin see-through without
// touching the RGB or any other mob. The local third-person model is the player `Mob` with id 0.
fn origins_legacy_translucent(value: u32, m: &crate::mobs::Mob) -> u32 {
    use horizon_core::noise::port_origins_legacy_core as oc;
    let Some(origin) = oc::state::host_origin() else {
        return value;
    };
    if m.id != 0 || &*m.kind.id != "minecraft:player" {
        return value;
    }
    oc::translucent_color(value, oc::has_power(&origin, "translucent"))
}
