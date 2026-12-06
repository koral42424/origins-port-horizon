// HEAD (cancellable) on `<MotionWorld as EntityMoveWorld>::collide`, the collision resolution that actually
// moves the player (`resolve_world_movement`). `no_player_collision` is only queried by edge back-off, so the
// original `phasing` hook could not walk through a wall. As in the jar, obsidian and bedrock stay solid and
// falling through a floor needs sneaking.
fn origins_legacy_phasing_collide(
    this: &mut MotionWorld<'_, '_, '_>,
    movement: Vec3,
) -> std::ops::ControlFlow<Result<Vec3>> {
    use horizon_core::noise::port_origins_legacy_core as oc;

    let Some(origin) = oc::state::host_origin() else {
        return std::ops::ControlFlow::Continue(());
    };
    let form = oc::host_is_phantomized();
    let sneaking = this.player.shift_key_down;
    let falling = !this.player.ground.on_ground && this.player.velocity.y < 0.0;
    if !oc::phasing_active(Some(&origin), form, falling, sneaking) {
        return std::ops::ControlFlow::Continue(());
    }
    // Check the box swept by this move for the jar's `origins:unphasable` blocks.
    let at = this.player.bounds();
    let to = at.move_by(movement);
    let (a, b) = (at.min_position(), to.min_position());
    let (c, d) = (at.max_position(), to.max_position());
    let lo = Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z));
    let hi = Vec3::new(c.x.max(d.x), c.y.max(d.y), c.z.max(d.z));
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
    // Walking phases only the horizontal part: the vertical part still goes through the engine's own collision,
    // so floors stay solid and the ground flag is set normally. Sneaking is the jar's `phase_down_condition`,
    // and upward steps are never blocked by it, so those two cases use the whole vector.
    let resolved = if sneaking || movement.y > 0.0 {
        movement
    } else {
        let Ok(step_height) = this.player.attribute("minecraft:step_height") else {
            return std::ops::ControlFlow::Continue(());
        };
        let Ok(vertical) = world_movement::resolve_world_movement(
            &mut this.movement_collisions(),
            MovementRequest {
                entity: EntityIdentity(0),
                context: this.context(),
                bounds: this.player.bounds(),
                movement: Vec3::new(0.0, movement.y, 0.0),
                max_step: step_height as f32,
                on_ground: this.player.ground.on_ground,
                candidate_budget: 1_000_000,
            },
        ) else {
            return std::ops::ControlFlow::Continue(());
        };
        Vec3::new(movement.x, vertical.y, movement.z)
    };
    std::ops::ControlFlow::Break(Ok(resolved))
}
