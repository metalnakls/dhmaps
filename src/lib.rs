use mod_api::{
    CameraPoseEvent, ClientHost, ComputeFovEvent, Flow, Hooks, KeyRegistration, Registrar,
    RegistrationContext, RenderFogEvent, RenderGuiPreEvent, RenderHandEvent,
};
mod camera;
mod sky;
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
    fn client_tick_post(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::ClientTickPostEvent) {
        if !LOADED.load(std::sync::atomic::Ordering::Relaxed) {
            read_settings(host);
        }
    }

    fn setting_changed(&self, host: &mut dyn mod_api::ClientHost, _: &mut mod_api::SettingChangedEvent<'_>) {
        read_settings(host);
    }

    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_setting(mod_api::SettingSpec::range("radius", "dhmaps.setting.radius", 4.0, 8192.0, 1.0, 110.0)).expect("radius");
        r.register_setting(mod_api::SettingSpec::range("pitch", "dhmaps.setting.pitch", 15.0, 89.0, 1.0, 68.0)).expect("pitch");
        r.register_setting(mod_api::SettingSpec::toggle("distant_fog", "dhmaps.setting.distant_fog", true)).expect("distant_fog");

        r.register_setting(mod_api::SettingSpec::toggle("daylight", "dhmaps.setting.daylight", false)).expect("daylight");
        r.register_setting(mod_api::SettingSpec::toggle("clear_weather", "dhmaps.setting.clear_weather", false)).expect("clear_weather");
        r.register_key_mapping(KeyRegistration::new("map", "key.keyboard.m").label("DHMaps"));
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
    fn camera_roll(&self, _: &dyn ClientHost, e: &mut mod_api::CameraRollEvent) {
        e.roll *= 1.0 - weight() as f32;
    }
    fn compute_fov(&self, _: &dyn ClientHost, e: &mut ComputeFovEvent) {
        e.degrees += (70. - e.degrees) * weight() as f32;
    }
    fn render_fog(&self, _: &dyn ClientHost, e: &mut RenderFogEvent<'_>) {
        let w = weight() as f32;
        if w > 0. && DISTANT_FOG.load(std::sync::atomic::Ordering::Relaxed) {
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
    fn sky_environment(&self, host: &dyn ClientHost, e: &mut mod_api::SkyEnvironmentEvent) {
        let blend = weight();
        if blend > 0.0 {
            sky::apply(
                &mut e.day_time, &mut e.rain, &mut e.thunder, blend,
                host.setting_bool("daylight").unwrap_or(false),
                host.setting_bool("clear_weather").unwrap_or(false),
            );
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

static LOADED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn read_settings(host: &dyn mod_api::ClientHost) {
    use std::sync::atomic::Ordering::Relaxed;
    let Some(radius) = host.setting_f64("radius") else { return };
    RADIUS.store(radius.round() as u32, Relaxed);
    PITCH.store(host.setting_f64("pitch").unwrap_or(68.).round() as u32, Relaxed);
    DISTANT_FOG.store(host.setting_bool("distant_fog").unwrap_or(true), Relaxed);
    LOADED.store(true, Relaxed);
}

use std::sync::atomic::{AtomicU32, AtomicBool};
static RADIUS: AtomicU32 = AtomicU32::new(110);
static PITCH: AtomicU32 = AtomicU32::new(68);
static DISTANT_FOG: AtomicBool = AtomicBool::new(true);
pub mod shared;
