// Map-only presentation. The world clock and weather remain authoritative.
pub(super) fn apply(
    time: &mut i64,
    rain: &mut f32,
    thunder: &mut f32,
    weight: f64,
    daylight: bool,
    clear: bool,
) {
    if daylight {
        let delta = (6000 - time.rem_euclid(24000) + 12000).rem_euclid(24000) - 12000;
        *time = time.saturating_add((delta as f64 * weight).round() as i64);
    }
    if clear {
        let remaining = 1.0 - weight as f32;
        *rain *= remaining;
        *thunder *= remaining;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_and_weather_are_independent() {
        for t in [0, 6000, 18000, 47999, -400] {
            for daylight in [false, true] {
                for clear in [false, true] {
                    let mut sky = (t, 0.8, 0.4);
                    apply(&mut sky.0, &mut sky.1, &mut sky.2, 1.0, daylight, clear);
                    assert_eq!(sky.0.rem_euclid(24000), if daylight { 6000 } else { t.rem_euclid(24000) });
                    assert_eq!((sky.1, sky.2), if clear { (0., 0.) } else { (0.8, 0.4) });
                }
            }
        }
    }

    #[test]
    fn orbit_fade_uses_the_short_path_across_midnight() {
        let mut sky = (23000, 0.8, 0.4);
        apply(&mut sky.0, &mut sky.1, &mut sky.2, 0., true, true);
        assert_eq!(sky, (23000, 0.8, 0.4));
        apply(&mut sky.0, &mut sky.1, &mut sky.2, 0.5, true, true);
        assert_eq!(sky, (26500, 0.4, 0.2));
    }
}
