use mod_api::{
    CameraPoseEvent, ClientHost, ComputeFovEvent, Flow, Hooks, KeyRegistration, Registrar,
    RegistrationContext, RenderFogEvent, RenderGuiPreEvent, RenderHandEvent, SkyEnvironmentEvent,
};
mod camera;
pub use camera::Orbit;
thread_local! { static MAP:std::cell::RefCell<Option<Orbit>>=const{std::cell::RefCell::new(None)}; }
pub fn state<T>(f: impl FnOnce(&mut Option<Orbit>) -> T) -> T {
    MAP.with_borrow_mut(f)
}
fn weight() -> f64 {
    state(|m| m.as_ref().map_or(0., Orbit::weight))
}
#[derive(Default)]
struct DHMaps;
#[mod_api::horizon_mod]
impl Hooks for DHMaps {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_key_mapping(KeyRegistration::new("map", "key.keyboard.k").label("DHMaps"));
    }
    fn camera_pose(&self, _: &dyn ClientHost, e: &mut CameraPoseEvent<'_>) {
        state(|m| {
            if let Some(o) = m {
                let k = o.weight();
                for (v, t) in e.position.iter_mut().zip(o.eye()) {
                    *v += (t - *v) * k
                }
                e.yaw += ((o.yaw as f32 - e.yaw + 180.).rem_euclid(360.) - 180.) * k as f32;
                e.pitch += (o.pitch as f32 - e.pitch) * k as f32;
            }
        })
    }
    fn compute_fov(&self, _: &dyn ClientHost, e: &mut ComputeFovEvent) {
        e.degrees += (70. - e.degrees) * weight() as f32;
    }
    fn render_fog(&self, _: &dyn ClientHost, e: &mut RenderFogEvent<'_>) {
        let w = weight() as f32;
        if w > 0. {
            let f = &mut e.fog;
            for (x, y) in [
                (&mut f.environmental_start, &mut f.environmental_end),
                (&mut f.render_distance_start, &mut f.render_distance_end),
            ] {
                *x += (48000. - *x) * w;
                *y += (50000. - *y) * w
            }
        }
    }
    fn sky_environment(&self, _: &dyn ClientHost, e: &mut SkyEnvironmentEvent) {
        let k = weight();
        if k > 0. {
            let t = e.day_time.rem_euclid(24000);
            e.day_time +=
                (((6000 - t + 12000).rem_euclid(24000) - 12000) as f64 * k).round() as i64;
            e.rain *= 1. - k as f32;
            e.thunder *= 1. - k as f32;
        }
    }
    fn render_hand(&self, _: &dyn ClientHost, _: &mut RenderHandEvent<'_, '_>) -> Flow {
        if weight() > 0. {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn render_gui_pre(&self, _: &dyn ClientHost, _: &mut RenderGuiPreEvent) -> Flow {
        if weight() > 0. {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}
