use super::Game;
use horizon_client::hud::HudBatch;
use mod_api::ScreenView;
use mod_dhmaps::{Orbit, state};
const ID: &str = "dhmaps";
fn player(g: &Game<'_>) -> Option<[f64; 3]> {
    g.native_player().map(|p| [p.x, p.y, p.z])
}
fn binding(g: &Game<'_>) -> String {
    g.mod_key(ID, "map")
        .map(|k| k.0)
        .unwrap_or_else(|| "key.keyboard.m".into())
}
fn diorama_key(g: &Game<'_>) -> String {
    g.mod_key("diorama", "map")
        .map(|v| v.0)
        .unwrap_or_else(|| "key.keyboard.k".into())
}
fn size(g: &Game<'_>) -> Option<[f32; 2]> {
    let m = Game::gui_metrics(
        g.native_physical_window_size()?,
        g.settings.gui_scale_inputs(),
    );
    Some([m.width, m.height])
}
fn own(g: &Game<'_>, s: &ScreenView<'_>) -> bool {
    s.id == "mod" && g.mod_screen() == Some(ID)
}
pub(super) fn key(g: &mut Game<'_>, key: &str, press: bool) {
    if press
        && g.on(ID)
        && g.playing()
        && key == binding(g)
        && let Some(p) = player(g)
        && g.mod_screen_open(ID)
    {
        state(|m| *m = Some(Orbit::new(p)));
    }
}
type Pin = ([f64; 3], u32, String, usize, u64);
thread_local! {static PINS:std::cell::RefCell<Vec<Pin>>=const{std::cell::RefCell::new(Vec::new())};}
fn read_pins(g: &Game<'_>) -> Vec<Pin> {
    if !g.on("diorama") {
        return vec![];
    }
    let clean = |s: &str| {
        s.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                    c
                } else {
                    '_'
                }
            })
            .collect::<String>()
    };
    let world = if let Some(r) = &g.remote {
        format!("mp_{}", clean(&r.session.address))
    } else if let Some(n) = g.save.root.file_name() {
        format!("sp_{}", clean(&n.to_string_lossy()))
    } else {
        return vec![];
    };
    let path = g
        .native_data_dir("diorama")
        .join("maps")
        .join(world)
        .join("waypoints.txt");
    let Ok(data) = std::fs::read_to_string(path) else {
        return vec![];
    };
    data.lines()
        .enumerate()
        .filter_map(|(index, l)| {
            let v: Vec<_> = l.split('\t').collect();
            if v.len() != 10 || v[7] != g.dim.id() || v[5] == "0" {
                return None;
            }
            Some((
                [
                    v[1].parse::<i32>().ok()? as f64 + 0.5,
                    v[2].parse::<i32>().ok()? as f64,
                    v[3].parse::<i32>().ok()? as f64 + 0.5,
                ],
                u32::from_str_radix(v[4], 16).ok()?,
                v[9].into(),
                index,
                v[6].parse().ok()?,
            ))
        })
        .collect()
}
pub(super) fn level_unload(_: &mut Game<'_>, _: &str) {
    state(|m| *m = None);
    PINS.with_borrow_mut(Vec::clear);
}
pub(super) fn frame(g: &mut Game<'_>, dt: std::time::Duration) {
    let open = g.mod_screen() == Some(ID);
    if !g.on(ID) || player(g).is_none() {
        level_unload(g, "");
        if open {
            g.mod_screen_close(ID);
        }
        return;
    }
    let mut next = None;
    let mut done = false;
    state(|m| {
        if let Some(o) = m {
            if !open {
                o.closing = true
            }
            if o.pins_dirty {
                PINS.with_borrow_mut(|v| *v = read_pins(g));
                o.pins_dirty = false;
            }
            if open && g.focused && !o.closing && o.drag.is_none() {
                let held = |key: &str| f64::from(u8::from(g.is_key_down(g.settings.keys.get(key))));
                let dx = held("key.right") - held("key.left");
                let dy = held("key.forward") - held("key.back");
                if dx != 0. || dy != 0. {
                    let [right, _, forward] = o.axes();
                    let step = dt.as_secs_f64().min(0.05) * o.radius / dx.hypot(dy);
                    let horizontal = forward[0].hypot(forward[2]).max(0.001);
                    for i in [0, 2] {
                        o.center[i] += step * (dx * right[i] + dy * forward[i] / horizontal);
                    }
                }
            }
            o.step(dt.as_secs_f64());
            if o.closing && o.mix <= 0. {
                next = o.switch.take();
                *m = None;
                done = true
            }
        }
    });
    if done && open {
        g.mod_screen_close(ID);
    }
    if let Some(cmd) = next {
        if cmd == "map" {
            let k = diorama_key(g);
            g.native_input_key(&k, None, 0, mod_api::KeyAction::Press, 0);
            g.native_input_key(&k, None, 0, mod_api::KeyAction::Release, 0);
        } else {
            g.native_command(&cmd, &mut false);
        }
    }
}
fn pick(g: &Game<'_>, o: &Orbit, p: [f32; 2], sz: [f32; 2]) -> Option<[i32; 3]> {
    let mut y = o.center[1];
    for _ in 0..8 {
        let hit = o.plane(p, sz, y)?;
        let (x, z) = (hit[0].floor() as i32, hit[2].floor() as i32);
        g.world.chunks.get(&(x >> 4, z >> 4))?;
        let h = g.rain_height(x, z);
        if (y - h as f64).abs() < 0.5 {
            return Some([x, h, z]);
        }
        y = h as f64;
    }
    None
}
pub(super) fn screen_draw(g: &Game<'_>, b: &mut HudBatch, s: &ScreenView<'_>) {
    if !own(g, s) {
        return;
    }
    let size = [b.width, b.height];
    state(|m| {
        if let Some(o) = m {
            if o.mix < 0.8 {
                return;
            }
            let mut label = |pos: [f32; 2], text: &str, color: u32| {
                let width = HudBatch::text_width(&g.gui.atlas, text);
                let [x, y] = [pos[0] - width * 0.5, pos[1]];
                if x + width < 0. || x > size[0] || y < 0. || y > size[1] {
                    return;
                }
                g.native_fill(b, [x - 3., y - 2., width + 6., 12.], 0xb010141a);
                g.native_text(b, text, [x, y], color, true);
            };
            let hover = pick(g, o, s.mouse, size)
                .map(|[x, y, z]| format!("{x}  {y}  {z}"))
                .unwrap_or_else(|| format!("X {:.0}   Z {:.0}", o.center[0], o.center[2]));
            label([size[0] * 0.5, 10.], &hover, 0xffffffff);
            if let Some(pos) = player(g).and_then(|p| o.project(p, size)) {
                label(pos, "You", 0xff80ffab)
            }
            PINS.with_borrow(|pins| {
                for (at, color, name, _, _) in pins {
                    if let Some(p) = o.project(*at, size) {
                        label(p, name, *color | 0xff000000)
                    }
                }
            });
            if let Some(at) = o.pin.and_then(|p| o.project(p.map(f64::from), size)) {
                label(at, "Pin", 0xffffcc55)
            }
            label(
                [size[0] * 0.5, size[1] - 17.],
                "Click a pin to edit or delete   Right click to add   Space to reset",
                0xffffffff,
            );
        }
    });
}
pub(super) fn screen_press(g: &Game<'_>, s: &ScreenView<'_>, button: i32, c: &mut bool) {
    if !own(g, s) {
        return;
    }
    *c = true;
    state(|m| {
        if let Some(o) = m {
            o.drag = Some(button);
            o.start = s.mouse;
            o.moved = false
        }
    })
}
pub(super) fn screen_drag(g: &Game<'_>, s: &ScreenView<'_>, d: [f32; 2], c: &mut bool) {
    if !own(g, s) {
        return;
    }
    *c = true;
    let Some(sz) = size(g) else { return };
    state(|m| {
        if let Some(o) = m {
            if (s.mouse[0] - o.start[0]).hypot(s.mouse[1] - o.start[1]) > 2. {
                o.moved = true
            }
            match o.drag {
                Some(0) => {
                    if let (Some(a), Some(b)) = (
                        o.plane([s.mouse[0] - d[0], s.mouse[1] - d[1]], sz, o.center[1]),
                        o.plane(s.mouse, sz, o.center[1]),
                    ) {
                        for i in [0, 2] {
                            o.center[i] += a[i] - b[i]
                        }
                    }
                }
                Some(_) => {
                    o.yaw = (o.yaw + d[0] as f64 * 0.5).rem_euclid(360.);
                    o.pitch = (o.pitch + d[1] as f64 * 0.4).clamp(15., 89.9)
                }
                None => {}
            }
        }
    })
}
pub(super) fn screen_release(g: &Game<'_>, s: &ScreenView<'_>, button: i32, c: &mut bool) {
    if !own(g, s) {
        return;
    }
    *c = true;
    state(|m| {
        if let Some(o) = m {
            if o.drag.take() == Some(button) && !o.moved {
                if matches!(button, 0 | 1)
                    && g.on("diorama")
                    && let Some(sz) = size(g)
                {
                    let hit = PINS.with_borrow(|pins| {
                        pins.iter().rev().find_map(|(at, _, name, index, created)| {
                            let [x, y] = o.project(*at, sz)?;
                            let half = HudBatch::text_width(&g.gui.atlas, name) * 0.5 + 3.;
                            ((s.mouse[0] - x).abs() <= half
                                && (y - 2.0..=y + 10.0).contains(&s.mouse[1]))
                            .then_some((*index, *created))
                        })
                    });
                    if let Some((index, created)) = hit {
                        o.switch = Some(format!("diorama waypoint edit {index} {created}"));
                        o.closing = true;
                        return;
                    }
                }
                o.pin = size(g).and_then(|sz| pick(g, o, s.mouse, sz));
                if button == 1
                    && g.on("diorama")
                    && let Some([x, y, z]) = o.pin
                {
                    o.switch = Some(format!(
                        "diorama waypoint add {x} {y} {z} 1 \"{}\" \"P\" Pin {x}, {z}",
                        g.dim.id()
                    ));
                    o.closing = true
                }
            }
        }
    })
}
pub(super) fn screen_scroll(g: &Game<'_>, s: &ScreenView<'_>, scroll: [f64; 2], c: &mut bool) {
    if !own(g, s) {
        return;
    }
    *c = true;
    if let Some(sz) = size(g) {
        state(|m| {
            if let Some(o) = m {
                o.zoom(scroll[1], s.mouse, sz)
            }
        })
    }
}
pub(super) fn screen_key(g: &Game<'_>, s: &ScreenView<'_>, key: &str, c: &mut bool) {
    if !own(g, s) {
        return;
    }
    state(|m| {
        if let Some(o) = m {
            match key {
                "key.keyboard.escape" => o.closing = true,
                k if k == binding(g) => o.closing = true,
                "key.keyboard.space" => {
                    if let Some(p) = player(g) {
                        let mix = o.mix;
                        *o = Orbit::new(p);
                        o.mix = mix
                    }
                }
                k if g.on("diorama") && (k == diorama_key(g) || k == "key.keyboard.u") => {
                    o.closing = true;
                    o.switch = Some(
                        if key == diorama_key(g) {
                            "map"
                        } else {
                            "diorama waypoint list"
                        }
                        .into(),
                    )
                }
                _ => return,
            }
            *c = true;
        }
    })
}
