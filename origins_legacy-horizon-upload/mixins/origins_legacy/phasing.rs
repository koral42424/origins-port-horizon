// HEAD (cancellable) on `MotionWorld::no_player_collision` (a custom hook: a raw target; `Level.noCollision`).
// Phantom's `phasing`: while phantomized, every block/entity collision query for the window's own player reports
// "clear", so the player can walk through solid material. Obsidian and bedrock keep their collision (the jar's
// `origins:unphasable` tag), checked over the candidate box before the query is cancelled.
fn origins_legacy_phasing(
    this: &mut MotionWorld<'_, '_, '_>,
    bounds: Aabb,
) -> std::ops::ControlFlow<Result<bool>> {
    use horizon_core::noise::port_origins_legacy_core as oc;

    let Some(origin) = oc::state::host_origin() else {
        return std::ops::ControlFlow::Continue(());
    };
    // The down condition belongs to the movement hook, which resolves the vertical part separately. This query
    // is only used for edge back-off, so a phantomized Phantom's body box is clear whatever its vertical speed.
    if !oc::phasing_active(
        Some(&origin),
        oc::host_is_phantomized(),
        false,
        this.player.shift_key_down,
    ) {
        return std::ops::ControlFlow::Continue(());
    }
    // The box is player-sized; the small clamp also stops a pathological sweep from turning this into a
    // world-wide scan.
    let lo = bounds.min_position();
    let hi = bounds.max_position();
    let (x0, y0, z0) = (lo.x.floor() as i32, lo.y.floor() as i32, lo.z.floor() as i32);
    let x1 = ((hi.x.floor() as i32).min(x0.saturating_add(4))).max(x0);
    let y1 = ((hi.y.floor() as i32).min(y0.saturating_add(4))).max(y0);
    let z1 = ((hi.z.floor() as i32).min(z0.saturating_add(4))).max(z0);
    for y in y0..=y1 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let state = this.scene.block(x, y, z);
                let Some(facts) = this.assets.registry.state(state) else {
                    continue;
                };
                if matches!(facts.name.as_str(), "minecraft:obsidian" | "minecraft:bedrock") {
                    return std::ops::ControlFlow::Continue(());
                }
            }
        }
    }
    std::ops::ControlFlow::Break(Ok(true))
}
