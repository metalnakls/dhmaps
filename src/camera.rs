#[derive(Clone, Debug)]
pub struct Orbit {
    pub center: [f64; 3],
    pub yaw: f64,
    pub pitch: f64,
    pub radius: f64,
    pub mix: f64,
    pub closing: bool,
    pub drag: Option<i32>,
    pub start: [f32; 2],
    pub moved: bool,
    pub switch: Option<String>,
    pub pin: Option<[i32; 3]>,
    pub pins_dirty: bool,
}
impl Orbit {
    pub fn new(center: [f64; 3]) -> Self {
        Self {
            center,
            yaw: 180.,
            pitch: crate::PITCH.load(std::sync::atomic::Ordering::Relaxed) as f64,
            radius: crate::RADIUS.load(std::sync::atomic::Ordering::Relaxed) as f64,
            mix: 0.,
            closing: false,
            drag: None,
            start: [0.; 2],
            moved: false,
            switch: None,
            pin: None,
            pins_dirty: true,
        }
    }
    pub fn step(&mut self, seconds: f64) {
        self.mix =
            (self.mix + seconds.min(0.08) * if self.closing { -2.45 } else { 1.8 }).clamp(0., 1.);
    }
    pub fn weight(&self) -> f64 {
        self.mix * self.mix * (3. - 2. * self.mix)
    }
    pub fn axes(&self) -> [[f64; 3]; 3] {
        let (s, c) = self.yaw.to_radians().sin_cos();
        let (a, b) = self.pitch.to_radians().sin_cos();
        [[-c, 0., -s], [-s * a, b, c * a], [-s * b, -a, c * b]]
    }
    pub fn eye(&self) -> [f64; 3] {
        let f = self.axes()[2];
        std::array::from_fn(|i| self.center[i] - self.radius * f[i])
    }
    pub fn ray(&self, mouse: [f32; 2], size: [f32; 2]) -> [f64; 3] {
        let [right, up, forward] = self.axes();
        let scale = (35_f64.to_radians()).tan() * 2. / size[1].max(1.) as f64;
        std::array::from_fn(|i| {
            forward[i]
                + scale
                    * ((mouse[0] - size[0] * 0.5) as f64 * right[i]
                        - (mouse[1] - size[1] * 0.5) as f64 * up[i])
        })
    }
    pub fn plane(&self, mouse: [f32; 2], size: [f32; 2], y: f64) -> Option<[f64; 3]> {
        let d = self.ray(mouse, size);
        let e = self.eye();
        if d[1] >= -0.001 {
            return None;
        }
        let t = (y - e[1]) / d[1];
        (0.0..=65536.)
            .contains(&t)
            .then(|| std::array::from_fn(|i| e[i] + t * d[i]))
    }
    pub fn project(&self, p: [f64; 3], size: [f32; 2]) -> Option<[f32; 2]> {
        let e = self.eye();
        let [x, y, z] = self
            .axes()
            .map(|a| (0..3).map(|i| (p[i] - e[i]) * a[i]).sum::<f64>());
        if z <= 0.01 {
            return None;
        }
        let k = size[1] as f64 * 0.5 / (35_f64.to_radians().tan() * z);
        Some([
            size[0] * 0.5 + (x * k) as f32,
            size[1] * 0.5 - (y * k) as f32,
        ])
    }
    pub fn zoom(&mut self, steps: f64, p: [f32; 2], size: [f32; 2]) {
        let anchor = self.plane(p, size, self.center[1]);
        self.radius = (self.radius * (-0.18 * steps).exp()).clamp(4., 8192.);
        if let (Some(a), Some(b)) = (anchor, self.plane(p, size, self.center[1])) {
            for i in [0, 2] {
                self.center[i] += a[i] - b[i]
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let size = [900., 500.];
        let p = [275., 178.];
        for angle in [0., 90., 180., -37.] {
            let mut o = Orbit::new([-201., 1058., 34.]);
            o.yaw = angle;
            let a = o.plane(p, size, 1058.).unwrap();
            o.zoom(3., p, size);
            for (v, w) in o.project(a, size).unwrap().into_iter().zip(p) {
                assert!((v - w).abs() < 0.001)
            }
        }
    }
    #[test]
    fn reversible() {
        let mut o = Orbit::new([0.; 3]);
        for _ in 0..70 {
            o.step(0.01)
        }
        assert_eq!(o.weight(), 1.);
        o.closing = true;
        for _ in 0..50 {
            o.step(0.01)
        }
        assert_eq!(o.weight(), 0.)
    }
}
