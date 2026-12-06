// `/origin ...` typed in chat by the window's own player, before the server's commands see it. It is taken
// when a world is open on this machine (single player, or the host of a world); a window on someone else's
// server leaves it to that server's `/origin` (the guests' commands).
fn origins_legacy_client_command(game: &mut crate::game::Game<'_>, command: &str, ran: &mut bool) {
    use crate::game::port_origins_legacy as m;
    use crate::game::port_origins_legacy_game as g;
    use horizon_core::noise::port_origins_legacy_core as oc;
    if !game.native_on(m::ID) {
        return;
    }
    let Some(parsed) = oc::parse_command(command) else {
        return;
    };
    if game.native_world_dir().is_none() {
        return;
    }
    // The owner of a single player world is a guest of its server (the window joins it through memory): the server's
    // own `/origin inventory` still opens the shulker menu for them. The two Origins screens are drawn by this
    // window, though, so their commands are taken here rather than left to the server's vanilla menus.
    if let Ok(cmd) = &parsed {
        if matches!(cmd, oc::Command::Inventory(_)) && oc::state::owner_is_guest() {
            return;
        }
        if matches!(cmd, oc::Command::Gui | oc::Command::View) {
            *ran = true;
            let screen = match cmd {
                oc::Command::View => oc::GuiScreen::View,
                _ => oc::GuiScreen::Choose,
            };
            oc::state::queue_gui_open(screen);
            return;
        }
    }
    *ran = true;
    let lines = match parsed {
        Err(usage) => vec![usage],
        Ok(cmd) => g::run_host_command(game, &cmd),
    };
    for line in lines {
        game.native_chat(&oc::plain_text(&line));
    }
}
