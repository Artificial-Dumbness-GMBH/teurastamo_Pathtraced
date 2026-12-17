use bevy::prelude::*;

use crate::szene::SzeneBox;

const MAX_BLATT_BOXEN: usize = 4;
const MAX_BAUM_TIEFE: u32 = 22;

pub struct BvhErgebnis {
    pub nodes: Vec<[f32; 4]>,
    pub node_count: u32,
}

#[inline]
fn berechne_aabb(boxen: &[SzeneBox]) -> (Vec3, Vec3) {
    let mut bmin = Vec3::splat(f32::INFINITY);
    let mut bmax = Vec3::splat(f32::NEG_INFINITY);
    for b in boxen {
        bmin = bmin.min(b.min);
        bmax = bmax.max(b.max);
    }
    (bmin, bmax)
}

#[inline]
fn box_zentrum(b: &SzeneBox) -> Vec3 {
    0.5 * (b.min + b.max)
}

fn baue_rekursiv(
    slice: &mut [SzeneBox],
    base_idx: u32,
    node_idx: usize,
    nodes: &mut Vec<[f32; 4]>,
    tiefe: u32,
) {
    let (bmin, bmax) = berechne_aabb(slice);
    let anzahl = slice.len() as u32;

    if slice.len() <= MAX_BLATT_BOXEN || tiefe >= MAX_BAUM_TIEFE {
        nodes[node_idx * 2] = [bmin.x, bmin.y, bmin.z, f32::from_bits(base_idx)];
        nodes[node_idx * 2 + 1] = [bmax.x, bmax.y, bmax.z, f32::from_bits(anzahl)];
        return;
    }

    let mut cmin = Vec3::splat(f32::INFINITY);
    let mut cmax = Vec3::splat(f32::NEG_INFINITY);
    for b in slice.iter() {
        let c = box_zentrum(b);
        cmin = cmin.min(c);
        cmax = cmax.max(c);
    }
    let ext = cmax - cmin;
    let achse = if ext.x >= ext.y && ext.x >= ext.z {
        0
    } else if ext.y >= ext.x && ext.y >= ext.z {
        1
    } else {
        2
    };

    let split_pos = 0.5 * (cmin[achse] + cmax[achse]);
    let mut i = 0usize;
    let mut j = slice.len();
    while i < j {
        let c = box_zentrum(&slice[i])[achse];
        if c < split_pos {
            i += 1;
        } else {
            j -= 1;
            slice.swap(i, j);
        }
    }

    let mut mid = i;
    if mid == 0 || mid == slice.len() {
        mid = slice.len() / 2;
        slice.select_nth_unstable_by(mid, |a, b| {
            let ca = box_zentrum(a)[achse];
            let cb = box_zentrum(b)[achse];
            ca.total_cmp(&cb)
        });
    }

    let left_idx = (nodes.len() / 2) as u32;
    // Zwei benachbarte Kind-Knoten (left_idx und left_idx + 1) reservieren
    nodes.extend_from_slice(&[[0.0; 4]; 4]);

    // Interner Knoten: count == 0u kodiert Verzweigung auf [left_idx, left_idx + 1]
    nodes[node_idx * 2] = [bmin.x, bmin.y, bmin.z, f32::from_bits(left_idx)];
    nodes[node_idx * 2 + 1] = [bmax.x, bmax.y, bmax.z, f32::from_bits(0u32)];

    let (links, rechts) = slice.split_at_mut(mid);
    baue_rekursiv(links, base_idx, left_idx as usize, nodes, tiefe + 1);
    baue_rekursiv(
        rechts,
        base_idx + mid as u32,
        (left_idx + 1) as usize,
        nodes,
        tiefe + 1,
    );
}

/// Baut eine kompakte binaere BVH ueber die uebergebenen Boxen und sortiert `boxen` passend um.
/// Jeder Knoten belegt 2 x `vec4<f32>`:
/// - `min_p.w = bitcast<f32>(left_or_first)`
/// - `max_p.w = bitcast<f32>(count)` (`count == 0` -> interner Knoten mit Kindern `left` & `left + 1`)
pub fn baue_bvh(boxen: &mut [SzeneBox]) -> BvhErgebnis {
    if boxen.is_empty() {
        return BvhErgebnis {
            nodes: vec![[0.0; 4]; 2],
            node_count: 0,
        };
    }

    let mut nodes = Vec::with_capacity(boxen.len() * 4);
    nodes.extend_from_slice(&[[0.0; 4]; 2]);
    baue_rekursiv(boxen, 0, 0, &mut nodes, 0);
    let node_count = (nodes.len() / 2) as u32;
    BvhErgebnis { nodes, node_count }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_box(min: Vec3, max: Vec3) -> SzeneBox {
        SzeneBox {
            min,
            max,
            farbe: LinearRgba::WHITE,
            roughness: 0.5,
            metallic: 0.0,
            emissive: 0.0,
        }
    }

    fn intersect_aabb(ro: Vec3, inv_rd: Vec3, bmin: Vec3, bmax: Vec3, t_max: f32) -> (f32, f32) {
        let t0 = (bmin - ro) * inv_rd;
        let t1 = (bmax - ro) * inv_rd;
        let tsmaller = t0.min(t1);
        let tbigger = t0.max(t1);
        let tmin = tsmaller.x.max(tsmaller.y).max(tsmaller.z).max(0.001);
        let tmax = tbigger.x.min(tbigger.y).min(tbigger.z).min(t_max);
        (tmin, tmax)
    }

    fn intersect_node_dist(ro: Vec3, inv_rd: Vec3, bmin: Vec3, bmax: Vec3, t_max: f32) -> f32 {
        let (tmin, tmax) = intersect_aabb(ro, inv_rd, bmin, bmax, t_max);
        if tmin <= tmax { tmin } else { 1e30 }
    }

    fn trace_bvh_cpu(
        boxen: &[SzeneBox],
        nodes: &[[f32; 4]],
        ro: Vec3,
        rd: Vec3,
        max_t: f32,
    ) -> (f32, Option<usize>) {
        let safe_rd = Vec3::new(
            if rd.x.abs() < 1e-6 { 1e-6 } else { rd.x },
            if rd.y.abs() < 1e-6 { 1e-6 } else { rd.y },
            if rd.z.abs() < 1e-6 { 1e-6 } else { rd.z },
        );
        let inv_rd = 1.0 / safe_rd;
        let mut best_t = max_t;
        let mut best_idx = None;

        let mut stack = [0u32; 28];
        let mut sp = 1usize;

        while sp > 0 {
            sp -= 1;
            let idx = stack[sp] as usize;
            let n0 = nodes[idx * 2];
            let n1 = nodes[idx * 2 + 1];
            let bmin = Vec3::new(n0[0], n0[1], n0[2]);
            let bmax = Vec3::new(n1[0], n1[1], n1[2]);
            if intersect_node_dist(ro, inv_rd, bmin, bmax, best_t) >= 1e29 {
                continue;
            }
            let first_or_left = n0[3].to_bits();
            let count = n1[3].to_bits();
            if count > 0 {
                let start = first_or_left as usize;
                let end = (start + count as usize).min(boxen.len());
                for (bi, b) in boxen[start..end].iter().enumerate() {
                    let (tmin, tmax) = intersect_aabb(ro, inv_rd, b.min, b.max, best_t);
                    if tmin <= tmax {
                        best_t = tmin;
                        best_idx = Some(start + bi);
                    }
                }
            } else {
                let l = first_or_left as usize;
                let r = l + 1;
                let l0 = nodes[l * 2];
                let l1 = nodes[l * 2 + 1];
                let r0 = nodes[r * 2];
                let r1 = nodes[r * 2 + 1];
                let tl = intersect_node_dist(
                    ro,
                    inv_rd,
                    Vec3::new(l0[0], l0[1], l0[2]),
                    Vec3::new(l1[0], l1[1], l1[2]),
                    best_t,
                );
                let tr = intersect_node_dist(
                    ro,
                    inv_rd,
                    Vec3::new(r0[0], r0[1], r0[2]),
                    Vec3::new(r1[0], r1[1], r1[2]),
                    best_t,
                );
                if tl < tr {
                    if tr < 1e29 && sp < stack.len() {
                        stack[sp] = r as u32;
                        sp += 1;
                    }
                    if tl < 1e29 && sp < stack.len() {
                        stack[sp] = l as u32;
                        sp += 1;
                    }
                } else {
                    if tl < 1e29 && sp < stack.len() {
                        stack[sp] = l as u32;
                        sp += 1;
                    }
                    if tr < 1e29 && sp < stack.len() {
                        stack[sp] = r as u32;
                        sp += 1;
                    }
                }
            }
        }
        (best_t, best_idx)
    }

    #[test]
    fn test_bvh_trifft_identisch_zu_bruteforce() {
        let mut seed = 0x1234_5678u32;
        let mut next_f = || -> f32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ((seed >> 8) as f32) / ((1u32 << 24) as f32)
        };

        let mut boxen = Vec::with_capacity(140);
        for _ in 0..140 {
            let cx = (next_f() - 0.5) * 40.0;
            let cy = next_f() * 12.0;
            let cz = (next_f() - 0.5) * 40.0;
            let sx = 0.3 + next_f() * 2.0;
            let sy = 0.3 + next_f() * 2.0;
            let sz = 0.3 + next_f() * 2.0;
            boxen.push(test_box(
                Vec3::new(cx - sx, cy, cz - sz),
                Vec3::new(cx + sx, cy + sy, cz + sz),
            ));
        }

        let bvh = baue_bvh(&mut boxen);
        assert!(bvh.node_count > 1);

        for _ in 0..300 {
            let ro = Vec3::new(
                (next_f() - 0.5) * 50.0,
                0.5 + next_f() * 15.0,
                (next_f() - 0.5) * 50.0,
            );
            let rd = Vec3::new(next_f() - 0.5, (next_f() - 0.5) * 0.5, next_f() - 0.5).normalize();

            let safe_rd = Vec3::new(
                if rd.x.abs() < 1e-6 { 1e-6 } else { rd.x },
                if rd.y.abs() < 1e-6 { 1e-6 } else { rd.y },
                if rd.z.abs() < 1e-6 { 1e-6 } else { rd.z },
            );
            let inv_rd = 1.0 / safe_rd;

            let mut brute_t = 200.0f32;
            let mut brute_idx = None;
            for (i, b) in boxen.iter().enumerate() {
                let (tmin, tmax) = intersect_aabb(ro, inv_rd, b.min, b.max, brute_t);
                if tmin <= tmax {
                    brute_t = tmin;
                    brute_idx = Some(i);
                }
            }

            let (bvh_t, bvh_idx) = trace_bvh_cpu(&boxen, &bvh.nodes, ro, rd, 200.0);
            assert!(
                (bvh_t - brute_t).abs() < 1e-4,
                "Abweichung bei t: bvh={bvh_t}, brute={brute_t}"
            );
            assert_eq!(bvh_idx, brute_idx);
        }
    }
}
