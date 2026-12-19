// Server snapshots are map geometry only. Never insert into the play world.
use std::collections::HashMap;
pub type Tiles = HashMap<(i32, i32), Box<[(i32, u32); 256]>>;
pub fn column(tiles: &Tiles, x: i32, z: i32) -> Option<(i32, u32)> {
    let value = tiles.get(&(x >> 4, z >> 4))?[((z & 15) * 16 + (x & 15)) as usize];
    (value.1 != 0).then_some(value)
}
pub fn geometry(
    tiles: &Tiles,
    center: (i32, i32),
    live: impl Fn((i32, i32)) -> bool,
    mut face: impl FnMut([[i32; 3]; 4], u32),
) {
    for (&key, cells) in tiles {
        if live(key) || key.0.abs_diff(center.0) > 8 || key.1.abs_diff(center.1) > 8 {
            continue;
        }
        for (i, &(y, color)) in cells.iter().enumerate() {
            if color == 0 {
                continue;
            }
            let x = key.0 * 16 + (i as i32 & 15);
            let z = key.1 * 16 + (i as i32 >> 4);
            let top = [[x, y, z], [x, y, z + 1], [x + 1, y, z + 1], [x + 1, y, z]];
            // Merge flat runs so level ground takes sixteen top quads per chunk.
            if i % 16 == 0 || cells[i - 1] != (y, color) {
                let mut end = i + 1;
                while end % 16 != 0 && cells[end] == (y, color) {
                    end += 1;
                }
                let mut strip = top;
                strip[2][0] = x + (end - i) as i32;
                strip[3][0] = strip[2][0];
                face(strip, color);
            }
            for (k, (dx, dz)) in [(-1, 0), (0, 1), (1, 0), (0, -1)].into_iter().enumerate() {
                let (u, v) = ((x & 15) + dx, (z & 15) + dz);
                let adjacent = if (0..16).contains(&u) && (0..16).contains(&v) {
                    let cell = cells[(v * 16 + u) as usize];
                    (cell.1 != 0).then_some(cell)
                } else {
                    column(tiles, x + dx, z + dz)
                };
                let Some((lower, _)) = adjacent else {
                    continue;
                };
                if lower >= y {
                    continue;
                }
                let a = top[k];
                let b = top[(k + 1) % 4];
                let side = 0xff000000 | ((color & 0xfcfcfc) >> 2) * 3;
                face([b, a, [a[0], lower, a[2]], [b[0], lower, b[2]]], side);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_coordinates_and_boundaries() {
        let mut tiles = Tiles::new();
        let mut a = Box::new([(0, 0); 256]);
        a[15] = (65, 0xff00ff00);
        let mut b = Box::new([(0, 0); 256]);
        b[0] = (60, 0xffffffff);
        tiles.insert((-1, 0), a);
        tiles.insert((0, 0), b);
        assert_eq!(column(&tiles, -1, 0).unwrap().0, 65);
        assert_eq!(column(&tiles, -2, 0), None);
        let mut faces = Vec::new();
        geometry(&tiles, (0, 0), |_| false, |q, _| faces.push(q));
        assert_eq!(faces.len(), 3);
        assert!(faces.iter().any(|q| q[0][1] == 65 && q[2][1] == 60));
    }
    #[test]
    fn flat_ground_is_batched() {
        let tiles = Tiles::from([((0, 0), Box::new([(64, 0xffffffff); 256]))]);
        let mut count = 0;
        geometry(
            &tiles,
            (0, 0),
            |_| false,
            |q, _| {
                count += 1;
                assert_eq!(q[2][0] - q[0][0], 16)
            },
        );
        assert_eq!(count, 16);
    }
    #[test]
    fn live_and_distant_chunks_are_skipped() {
        let tiles = Tiles::from([((0, 0), Box::new([(64, 0xffffffff); 256]))]);
        geometry(&tiles, (0, 0), |_| true, |_, _| panic!());
        geometry(&tiles, (10, 0), |_| false, |_, _| panic!());
    }
}
