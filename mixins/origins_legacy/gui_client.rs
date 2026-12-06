// The two Origins screens, drawn in a native mod screen rather than a Fabric Screen: the original jar's
// choose-origin and view-origin panels, their power text, impact icons, badges, scrollbar and buttons.
// Horizon has no widget tree for a mod's own window, so this module keeps the drawing and hit tests together;
// each hook helper is a thin wrapper around one of the public functions here.
//
// Coordinates are the jar's: a 176x182 panel centred in the window, a 256x256 texture
// (`assets/origins/textures/gui/choose_origin.png`), text starting at guiLeft+18, guiTop+45.

use crate::game::port_origins_legacy as m;
use horizon_client::hud::HudBatch;
use horizon_client::mod_api::NativeScreenView;
use horizon_client::text::Text;
use horizon_core::noise::port_origins_legacy_core as oc;

const PANEL_W: f32 = 176.0;
const PANEL_H: f32 = 182.0;
const TEXT_W: f32 = 128.0;
const WINDOW_SPRITE: &str = "origins:gui/choose_origin";

/// Whether this is our own mod window (every mod's screen reports the id `mod`).
fn ours(game: &crate::game::Game<'_>) -> bool {
    game.native_mod_screen() == Some(m::ID)
}

fn panel(screen: &NativeScreenView<'_>) -> [f32; 2] {
    let left = screen.rect[0] + ((screen.rect[2] - PANEL_W) * 0.5).max(0.0);
    let top = screen.rect[1] + ((screen.rect[3] - PANEL_H) * 0.5).max(0.0);
    [left, top]
}

fn inside(mouse: [f32; 2], rect: [f32; 4]) -> bool {
    mouse[0] >= rect[0] && mouse[0] < rect[0] + rect[2] && mouse[1] >= rect[1] && mouse[1] < rect[1] + rect[3]
}

/// The jar's `Font.split`, approximated with the font metrics Horizon exposes: wrap on spaces, keep newlines.
fn wrap(game: &crate::game::Game<'_>, text: &str, width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if line.is_empty() || game.native_text_width(&candidate) <= width {
                line = candidate;
            } else {
                lines.push(std::mem::replace(&mut line, word.to_owned()));
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}

/// The jar's `Font.substrByWidth`: keep as much of `text` as fits in `max_width`.
fn fit_text(game: &crate::game::Game<'_>, text: &str, max_width: f32) -> String {
    let mut fitted = text.to_owned();
    while !fitted.is_empty() && game.native_text_width(&fitted) > max_width {
        fitted.pop();
    }
    fitted
}

fn centered(game: &crate::game::Game<'_>, batch: &mut HudBatch, text: &str, x: f32, y: f32, rgb: u32) {
    let x = x - game.native_text_width(text) * 0.5;
    game.native_text(batch, text, [x, y], rgb, false);
}

fn button(
    game: &crate::game::Game<'_>,
    batch: &mut HudBatch,
    rect: [f32; 4],
    label: &str,
    mouse: [f32; 2],
    enabled: bool,
) {
    let hovered = enabled && inside(mouse, rect);
    let sprite = if !enabled {
        "gui/sprites/widget/button_disabled"
    } else if hovered {
        "gui/sprites/widget/button_highlighted"
    } else {
        "gui/sprites/widget/button"
    };
    game.native_gui_nine_slice(batch, sprite, rect, 0xFFFFFFFF);
    let color = if enabled { 0xFFFFFF } else { 0xA0A0A0 };
    centered(
        game,
        batch,
        label,
        rect[0] + rect[2] * 0.5,
        rect[1] + (rect[3] - 8.0) * 0.5,
        color,
    );
}

/// The jar clips the scrolling text to a band inside the panel. The description starts higher than the powers.
fn line(
    game: &crate::game::Game<'_>,
    batch: &mut HudBatch,
    text: &str,
    x: f32,
    y: f32,
    color: u32,
    lower: f32,
    upper: f32,
) {
    if y >= lower && y <= upper {
        game.native_text(batch, text, [x, y], color, false);
    }
}

fn origin_for(kind: oc::GuiScreen, index: usize) -> Option<&'static oc::GuiOrigin> {
    match kind {
        oc::GuiScreen::Choose => oc::GUI_ORIGINS.get(index),
        oc::GuiScreen::View => {
            let current = oc::state::host_origin()?;
            oc::GUI_ORIGINS.iter().find(|o| o.id == current)
        }
    }
}

/// Called by `screen_render_post`: draw the whole screen over the world.
pub fn draw(game: &crate::game::Game<'_>, batch: &mut HudBatch, screen: &NativeScreenView<'_>) {
    if !ours(game) {
        return;
    }
    let kind = oc::state::gui_screen();
    let [left, top] = panel(screen);
    let mouse = screen.mouse;
    game.native_draw_menu_background(batch, screen.rect, true);

    let index = oc::state::gui_index();
    let scroll = oc::state::gui_scroll();
    let mut tooltips: Vec<([f32; 4], String)> = Vec::new();
    let mut y = top + 45.0 - scroll as f32;

    // The jar draws the scrollable content first, then lays the framed window texture over it. The centre of
    // that texture is transparent, so the text shows through while its border covers anything outside.
    if let Some(origin) = origin_for(kind, index) {
        if origin.random {
            let mut lines = origin.description.split('\n');
            if let Some(first) = lines.next() {
                for text in wrap(game, first, TEXT_W) {
                    line(game, batch, &text, left + 20.0, y - 6.0, 0xCCCCCC, top + 27.0, top + 167.0);
                    y += 12.0;
                }
            }
            y += 2.0;
            for name in lines {
                if !name.is_empty() {
                    line(game, batch, name, left + 20.0, y, 0xCCCCCC, top + 21.0, top + 167.0);
                    y += 12.0;
                }
            }
            y += 14.0;
        } else {
            for text in wrap(game, origin.description, TEXT_W) {
                line(game, batch, &text, left + 20.0, y - 6.0, 0xCCCCCC, top + 27.0, top + 167.0);
                y += 12.0;
            }
            for power in origin.powers {
                let name = fit_text(game, power.name, TEXT_W);
                line(game, batch, &name, left + 18.0, y, 0xFFFFFF, top + 21.0, top + 167.0);
                let (sprite, tooltip) = oc::gui_badge(power.badge);
                if !sprite.is_empty() {
                    let badge_x = left + 18.0 + game.native_text_width(&name) + 4.0;
                    game.native_sprite(batch, sprite, [0.0, 0.0, 9.0, 9.0], [badge_x, y - 1.0, 9.0, 9.0]);
                    tooltips.push(([badge_x, y - 1.0, 9.0, 9.0], tooltip.to_owned()));
                }
                for text in wrap(game, power.description, TEXT_W) {
                    y += 12.0;
                    line(game, batch, &text, left + 20.0, y, 0xCCCCCC, top + 21.0, top + 167.0);
                }
                y += 14.0;
            }
        }
    }
    let max_scroll = (y + scroll as f32 - (top + 162.0)).max(0.0) as i32;
    oc::state::set_gui_max_scroll(max_scroll);

    if !game.native_sprite(
        batch,
        WINDOW_SPRITE,
        [0.0, 0.0, PANEL_W, PANEL_H],
        [left, top, PANEL_W, PANEL_H],
    ) {
        game.native_fill(batch, [left, top, PANEL_W, PANEL_H], 0xFFC6C6C6);
    }

    if let Some(origin) = origin_for(kind, index) {
        if !game.native_item(batch, origin.icon, [left + 15.0, top + 15.0], 16.0) && origin.random {
            game.native_item(batch, "minecraft:ender_eye", [left + 15.0, top + 15.0], 16.0);
        }
        let name = fit_text(game, origin.name, 140.0);
        game.native_text(batch, &name, [left + 39.0, top + 19.0], 0xFFFFFF, false);
        for i in 0..3 {
            let src_x = if (i as u8) < origin.impact {
                176.0 + (origin.impact as f32) * 8.0
            } else {
                176.0
            };
            game.native_sprite(
                batch,
                WINDOW_SPRITE,
                [src_x, 16.0, 8.0, 8.0],
                [left + 128.0 + i as f32 * 10.0, top + 19.0, 8.0, 8.0],
            );
        }
        tooltips.push((
            [left + 128.0, top + 19.0, 30.0, 8.0],
            format!("Impact: {}", oc::gui_impact_name(origin.impact)),
        ));
    }

    if max_scroll > 0 {
        game.native_sprite(
            batch,
            WINDOW_SPRITE,
            [188.0, 24.0, 8.0, 134.0],
            [left + 155.0, top + 35.0, 8.0, 134.0],
        );
        let thumb = 36.0 + scroll_ratio() * 105.0;
        let thumb_rect = [left + 156.0, top + thumb, 6.0, 27.0];
        let src_x = if oc::state::gui_dragging() || inside(mouse, thumb_rect) {
            182.0
        } else {
            176.0
        };
        game.native_sprite(batch, WINDOW_SPRITE, [src_x, 24.0, 6.0, 27.0], thumb_rect);
    }

    match kind {
        oc::GuiScreen::Choose => {
            if oc::GUI_ORIGINS.len() > 1 {
                let y = screen.rect[1] + screen.rect[3] * 0.5 - 10.0;
                button(game, batch, [left - 40.0, y, 20.0, 20.0], "<", mouse, true);
                button(game, batch, [left + 196.0, y, 20.0, 20.0], ">", mouse, true);
            }
            button(game, batch, [left + 38.0, top + 187.0, 100.0, 20.0], "Select", mouse, true);
        }
        oc::GuiScreen::View => {
            let has_origin = origin_for(kind, index).is_some();
            button(
                game,
                batch,
                [left + 38.0, top + 142.0, 100.0, 20.0],
                "Choose",
                mouse,
                has_origin,
            );
            button(game, batch, [left + 38.0, top + 187.0, 100.0, 20.0], "Close", mouse, true);
        }
    }

    let title = match kind {
        oc::GuiScreen::Choose => "Choose your Origin.",
        oc::GuiScreen::View => "This is your Origin.",
    };
    centered(game, batch, title, left + PANEL_W * 0.5, top - 15.0, 0xFFFFFF);

    for ([x, y, w, h], text) in tooltips {
        if inside(mouse, [x, y, w, h]) {
            game.native_gui_tooltip(batch, &[Text::legacy(&text)], [mouse[0] + 2.0, mouse[1] + 12.0]);
        }
    }
}

/// The hit boxes are the same as `draw`'s. The mouse hooks are read-only, so they queue state for the next tick.
pub fn press(game: &crate::game::Game<'_>, screen: &NativeScreenView<'_>, button: i32, canceled: &mut bool) {
    if !ours(game) || button != 0 {
        return;
    }
    *canceled = true;
    let mouse = screen.mouse;
    let [left, top] = panel(screen);
    let kind = oc::state::gui_screen();

    if oc::state::gui_max_scroll() > 0
        && inside(mouse, [left + 156.0, top + 36.0 + scroll_ratio() * 105.0, 6.0, 27.0])
    {
        oc::state::start_gui_drag(mouse[1]);
        return;
    }

    match kind {
        oc::GuiScreen::Choose => {
            let y = screen.rect[1] + screen.rect[3] * 0.5 - 10.0;
            if inside(mouse, [left - 40.0, y, 20.0, 20.0]) {
                oc::state::step_gui_index(-1);
            } else if inside(mouse, [left + 196.0, y, 20.0, 20.0]) {
                oc::state::step_gui_index(1);
            } else if inside(mouse, [left + 38.0, top + 187.0, 100.0, 20.0]) {
                let index = oc::state::gui_index();
                if let Some(origin) = oc::GUI_ORIGINS.get(index) {
                    let id = if origin.random {
                        oc::gui_random_origin()
                    } else {
                        origin.id
                    };
                    oc::state::queue_gui_choice(id.to_owned());
                }
            }
        }
        oc::GuiScreen::View => {
            if inside(mouse, [left + 38.0, top + 142.0, 100.0, 20.0]) && origin_for(kind, 0).is_some() {
                oc::state::queue_gui_open(oc::GuiScreen::Choose);
            } else if inside(mouse, [left + 38.0, top + 187.0, 100.0, 20.0]) {
                oc::state::queue_gui_close();
            }
        }
    }
}

fn scroll_ratio() -> f32 {
    let max = oc::state::gui_max_scroll().max(1) as f32;
    (oc::state::gui_scroll().max(0) as f32 / max).clamp(0.0, 1.0)
}

pub fn release(game: &crate::game::Game<'_>, _screen: &NativeScreenView<'_>, canceled: &mut bool) {
    if !ours(game) {
        return;
    }
    *canceled = true;
    oc::state::end_gui_drag();
}

pub fn drag(
    game: &crate::game::Game<'_>,
    screen: &NativeScreenView<'_>,
    _button: i32,
    _delta: [f32; 2],
    canceled: &mut bool,
) {
    if !ours(game) || !oc::state::gui_dragging() {
        return;
    }
    *canceled = true;
    oc::state::drag_gui_to(screen.mouse[1]);
}

pub fn scroll(
    game: &crate::game::Game<'_>,
    _screen: &NativeScreenView<'_>,
    scroll: [f64; 2],
    canceled: &mut bool,
) {
    if !ours(game) {
        return;
    }
    *canceled = true;
    oc::state::scroll_gui(-(scroll[1] as i32) * 4);
}

pub fn key(game: &crate::game::Game<'_>, screen: &NativeScreenView<'_>, key: &str) {
    if !ours(game) || screen.id != "mod" {
        return;
    }
    if key == "key.keyboard.escape" {
        oc::state::queue_gui_close();
    }
}
