struct RtParams {
    cam_pos: vec4<f32>,
    cam_forward: vec4<f32>,
    cam_right: vec4<f32>,
    cam_up: vec4<f32>,          // w = tan(fov_y / 2)
    sun_dir: vec4<f32>,         // w = tag_faktor (0..1)
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    prev_view_proj: mat4x4<f32>,
    jitter_and_planes: vec4<f32>, // x = jitter_x, y = jitter_y, z = near_z, w = far_z
    dims: vec4<u32>,            // x = render_w, y = render_h, z = frame_idx, w = mode (1=RT, 2=PT)
    counts: vec4<u32>,          // x = total_boxes, y = reset_history, z = static_boxes, w = bvh_nodes
};

struct GpuBox {
    min_p: vec4<f32>,
    max_p: vec4<f32>,
    albedo: vec4<f32>,
};

@group(0) @binding(0) var out_color: texture_storage_2d<rgba16float, write>;
@group(0) @binding(1) var out_depth: texture_storage_2d<r32float, write>;
@group(0) @binding(2) var out_motion: texture_storage_2d<rg16float, write>;
@group(0) @binding(3) var<storage, read_write> accum_buf: array<vec4<f32>>;
@group(0) @binding(4) var<uniform> params: RtParams;
@group(0) @binding(5) var<storage, read> boxes_raw: array<vec4<f32>>;
@group(0) @binding(6) var out_normal: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var out_albedo: texture_storage_2d<rgba16float, write>;
@group(0) @binding(8) var<storage, read_write> radiance_cache: array<vec4<f32>>;
@group(0) @binding(9) var<storage, read> bvh_nodes: array<vec4<f32>>;

const PI: f32 = 3.14159265;
const INF: f32 = 1e20;
const RC_MASK: u32 = 65535u;

fn rc_slot(p: vec3<f32>, n: vec3<f32>) -> u32 {
    let cell = vec3<i32>(floor(p * 1.53846));
    var face = 0u;
    if (abs(n.x) >= abs(n.y) && abs(n.x) >= abs(n.z)) {
        face = select(1u, 0u, n.x >= 0.0);
    } else if (abs(n.y) >= abs(n.x) && abs(n.y) >= abs(n.z)) {
        face = select(3u, 2u, n.y >= 0.0);
    } else {
        face = select(5u, 4u, n.z >= 0.0);
    }
    var h = bitcast<u32>(cell.x) * 73856093u
        ^ bitcast<u32>(cell.y) * 19349663u
        ^ bitcast<u32>(cell.z) * 83492791u
        ^ (face * 2654435761u);
    h ^= h >> 16u;
    h *= 0x7feb352du;
    h ^= h >> 15u;
    return h & RC_MASK;
}

fn rc_query(p: vec3<f32>, n: vec3<f32>) -> vec4<f32> {
    let c = radiance_cache[rc_slot(p, n)];
    return vec4<f32>(max(c.rgb, vec3<f32>(0.0)), c.w);
}

fn rc_update(p: vec3<f32>, n: vec3<f32>, irr: vec3<f32>, reset: bool) {
    let slot = rc_slot(p, n);
    let clamped = clamp(irr, vec3<f32>(0.0), vec3<f32>(12.0));
    let prev = radiance_cache[slot];
    let count = select(min(prev.w + 1.0, 48.0), 1.0, reset || prev.w < 0.5);
    let alpha = select(max(0.06, 1.0 / count), 1.0, reset || prev.w < 0.5);
    radiance_cache[slot] = vec4<f32>(mix(prev.rgb, clamped, alpha), count);
}

fn load_box(idx: u32) -> GpuBox {
    let base = idx * 3u;
    return GpuBox(boxes_raw[base], boxes_raw[base + 1u], boxes_raw[base + 2u]);
}

fn pcg_next(state: ptr<function, u32>) -> u32 {
    let old = *state;
    *state = old * 747796405u + 2891336453u;
    let word = ((old >> ((old >> 28u) + 4u)) ^ old) * 277803737u;
    return (word >> 22u) ^ word;
}

fn rand01(state: ptr<function, u32>) -> f32 {
    return f32(pcg_next(state)) * (1.0 / 4294967296.0);
}

fn cosine_hemisphere(n: vec3<f32>, state: ptr<function, u32>) -> vec3<f32> {
    let u1 = rand01(state);
    let u2 = rand01(state);
    let r = sqrt(u1);
    let phi = 2.0 * PI * u2;
    let x = r * cos(phi);
    let y = r * sin(phi);
    let z = sqrt(max(0.0, 1.0 - u1));
    let up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.99);
    let tangent = normalize(cross(up, n));
    let bitangent = cross(n, tangent);
    return normalize(tangent * x + bitangent * y + n * z);
}

fn random_in_unit_sphere(state: ptr<function, u32>) -> vec3<f32> {
    let u1 = rand01(state) * 2.0 - 1.0;
    let phi = rand01(state) * 2.0 * PI;
    let r = sqrt(max(0.0, 1.0 - u1 * u1));
    return vec3<f32>(r * cos(phi), u1, r * sin(phi));
}

struct HitInfo {
    t: f32,
    normal: vec3<f32>,
    box_idx: i32, // -1 = sky, -2 = analytic ground plane (y = 0)
};

fn intersect_aabb(ro: vec3<f32>, inv_rd: vec3<f32>, bmin: vec3<f32>, bmax: vec3<f32>, t_max: f32) -> vec2<f32> {
    let t0 = (bmin - ro) * inv_rd;
    let t1 = (bmax - ro) * inv_rd;
    let tsmaller = min(t0, t1);
    let tbigger = max(t0, t1);
    let tmin = max(max(tsmaller.x, tsmaller.y), max(tsmaller.z, 0.001));
    let tmax = min(min(tbigger.x, tbigger.y), min(tbigger.z, t_max));
    return vec2<f32>(tmin, tmax);
}

fn intersect_aabb_dist(ro: vec3<f32>, inv_rd: vec3<f32>, bmin: vec3<f32>, bmax: vec3<f32>, t_max: f32) -> f32 {
    let span = intersect_aabb(ro, inv_rd, bmin, bmax, t_max);
    return select(1e30, span.x, span.x <= span.y);
}

fn test_box_hit(ro: vec3<f32>, rd: vec3<f32>, inv_rd: vec3<f32>, idx: u32, best: ptr<function, HitInfo>) {
    let b = load_box(idx);
    let span = intersect_aabb(ro, inv_rd, b.min_p.xyz, b.max_p.xyz, (*best).t);
    if (span.x <= span.y) {
        (*best).t = span.x;
        (*best).box_idx = i32(idx);
        let p = ro + rd * span.x;
        let center = 0.5 * (b.min_p.xyz + b.max_p.xyz);
        let half_ext = max(0.5 * (b.max_p.xyz - b.min_p.xyz), vec3<f32>(1e-4));
        let rel = (p - center) / half_ext;
        let ax = abs(rel.x);
        let ay = abs(rel.y);
        let az = abs(rel.z);
        if (ax >= ay && ax >= az) {
            (*best).normal = vec3<f32>(sign(rel.x), 0.0, 0.0);
        } else if (ay >= ax && ay >= az) {
            (*best).normal = vec3<f32>(0.0, sign(rel.y), 0.0);
        } else {
            (*best).normal = vec3<f32>(0.0, 0.0, sign(rel.z));
        }
    }
}

fn trace_scene(ro: vec3<f32>, rd: vec3<f32>, max_dist: f32) -> HitInfo {
    var best = HitInfo(max_dist, vec3<f32>(0.0, 1.0, 0.0), -1);

    // Analytische Bodenebene y = 0.0 (bis Highway & Berge)
    if (rd.y < -1e-5 && ro.y > 0.001) {
        let tg = -ro.y / rd.y;
        if (tg > 0.001 && tg < best.t) {
            let gp = ro + rd * tg;
            if (abs(gp.x) <= 145.0 && abs(gp.z) <= 145.0) {
                best.t = tg;
                best.normal = vec3<f32>(0.0, 1.0, 0.0);
                best.box_idx = -2;
            }
        }
    }

    let safe_rd = vec3<f32>(
        select(rd.x, 1e-6, abs(rd.x) < 1e-6),
        select(rd.y, 1e-6, abs(rd.y) < 1e-6),
        select(rd.z, 1e-6, abs(rd.z) < 1e-6),
    );
    let inv_rd = 1.0 / safe_rd;

    let total_n = params.counts.x;
    let static_n = min(params.counts.z, total_n);
    let bvh_n = params.counts.w;

    if (bvh_n > 0u && static_n > 0u) {
        var stack: array<u32, 28>;
        var sp = 1u;
        stack[0] = 0u;
        while (sp > 0u) {
            sp = sp - 1u;
            let n_idx = stack[sp];
            let n0 = bvh_nodes[n_idx * 2u];
            let n1 = bvh_nodes[n_idx * 2u + 1u];
            if (intersect_aabb_dist(ro, inv_rd, n0.xyz, n1.xyz, best.t) >= 1e29) {
                continue;
            }
            let first_or_left = bitcast<u32>(n0.w);
            let count = bitcast<u32>(n1.w);
            if (count > 0u) {
                let end_i = min(first_or_left + count, static_n);
                for (var bi = first_or_left; bi < end_i; bi = bi + 1u) {
                    test_box_hit(ro, rd, inv_rd, bi, &best);
                }
            } else {
                let l = first_or_left;
                let r = l + 1u;
                let l0 = bvh_nodes[l * 2u];
                let l1 = bvh_nodes[l * 2u + 1u];
                let r0 = bvh_nodes[r * 2u];
                let r1 = bvh_nodes[r * 2u + 1u];
                let tl = intersect_aabb_dist(ro, inv_rd, l0.xyz, l1.xyz, best.t);
                let tr = intersect_aabb_dist(ro, inv_rd, r0.xyz, r1.xyz, best.t);
                if (tl < tr) {
                    if (tr < 1e29 && sp < 28u) { stack[sp] = r; sp = sp + 1u; }
                    if (tl < 1e29 && sp < 28u) { stack[sp] = l; sp = sp + 1u; }
                } else {
                    if (tl < 1e29 && sp < 28u) { stack[sp] = l; sp = sp + 1u; }
                    if (tr < 1e29 && sp < 28u) { stack[sp] = r; sp = sp + 1u; }
                }
            }
        }
        for (var i = static_n; i < total_n; i = i + 1u) {
            test_box_hit(ro, rd, inv_rd, i, &best);
        }
    } else {
        for (var i = 0u; i < total_n; i = i + 1u) {
            test_box_hit(ro, rd, inv_rd, i, &best);
        }
    }
    return best;
}

fn occluded(ro: vec3<f32>, rd: vec3<f32>, max_dist: f32) -> bool {
    let safe_rd = vec3<f32>(
        select(rd.x, 1e-6, abs(rd.x) < 1e-6),
        select(rd.y, 1e-6, abs(rd.y) < 1e-6),
        select(rd.z, 1e-6, abs(rd.z) < 1e-6),
    );
    let inv_rd = 1.0 / safe_rd;
    let total_n = params.counts.x;
    let static_n = min(params.counts.z, total_n);
    let bvh_n = params.counts.w;

    if (bvh_n > 0u && static_n > 0u) {
        var stack: array<u32, 28>;
        var sp = 1u;
        stack[0] = 0u;
        while (sp > 0u) {
            sp = sp - 1u;
            let n_idx = stack[sp];
            let n0 = bvh_nodes[n_idx * 2u];
            let n1 = bvh_nodes[n_idx * 2u + 1u];
            if (intersect_aabb_dist(ro, inv_rd, n0.xyz, n1.xyz, max_dist) >= 1e29) {
                continue;
            }
            let first_or_left = bitcast<u32>(n0.w);
            let count = bitcast<u32>(n1.w);
            if (count > 0u) {
                let end_i = min(first_or_left + count, static_n);
                for (var bi = first_or_left; bi < end_i; bi = bi + 1u) {
                    let b = load_box(bi);
                    let span = intersect_aabb(ro, inv_rd, b.min_p.xyz, b.max_p.xyz, max_dist);
                    if (span.x <= span.y) {
                        return true;
                    }
                }
            } else {
                let l = first_or_left;
                let r = l + 1u;
                if (sp < 28u) { stack[sp] = r; sp = sp + 1u; }
                if (sp < 28u) { stack[sp] = l; sp = sp + 1u; }
            }
        }
        for (var i = static_n; i < total_n; i = i + 1u) {
            let b = load_box(i);
            let span = intersect_aabb(ro, inv_rd, b.min_p.xyz, b.max_p.xyz, max_dist);
            if (span.x <= span.y) {
                return true;
            }
        }
        return false;
    }

    for (var i = 0u; i < total_n; i = i + 1u) {
        let b = load_box(i);
        let span = intersect_aabb(ro, inv_rd, b.min_p.xyz, b.max_p.xyz, max_dist);
        if (span.x <= span.y) {
            return true;
        }
    }
    return false;
}

fn eval_sky(rd: vec3<f32>, sun_disc_on: bool) -> vec3<f32> {
    let t = pow(clamp(rd.y, 0.0, 1.0), 0.55);
    var sky = mix(params.sky_horizon.rgb, params.sky_top.rgb, t);
    let sun_dir = normalize(params.sun_dir.xyz);
    let tag = clamp(params.sun_dir.w, 0.0, 1.0);
    let cos_s = max(dot(rd, sun_dir), 0.0);
    sky += vec3<f32>(1.0, 0.9, 0.72) * pow(cos_s, 24.0) * 0.45 * tag;
    if (sun_disc_on && cos_s > 0.9985) {
        sky += vec3<f32>(10.0, 8.8, 7.0) * tag;
    }
    return sky;
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

fn distribution_ggx(ndoth: f32, roughness: f32) -> f32 {
    let a = max(roughness * roughness, 0.002);
    let a2 = a * a;
    let denom = ndoth * ndoth * (a2 - 1.0) + 1.0;
    return a2 / max(PI * denom * denom, 1e-6);
}

fn geometry_schlick_ggx(ndotv: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    return ndotv / max(ndotv * (1.0 - k) + k, 1e-5);
}

fn geometry_smith(ndotv: f32, ndotl: f32, roughness: f32) -> f32 {
    return geometry_schlick_ggx(ndotv, roughness) * geometry_schlick_ggx(ndotl, roughness);
}

fn eval_pbr_direct(
    n: vec3<f32>,
    v: vec3<f32>,
    l: vec3<f32>,
    albedo: vec3<f32>,
    roughness: f32,
    metallic: f32,
) -> vec3<f32> {
    let ndotl = max(dot(n, l), 0.0);
    if (ndotl <= 0.0) {
        return vec3<f32>(0.0);
    }
    let ndotv = max(dot(n, v), 1e-4);
    let h = normalize(v + l);
    let ndoth = max(dot(n, h), 0.0);
    let vdoth = max(dot(v, h), 0.0);

    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let f = fresnel_schlick(vdoth, f0);
    let d = distribution_ggx(ndoth, roughness);
    let g = geometry_smith(ndotv, ndotl, roughness);
    let spec = min((d * g * f) / max(4.0 * ndotv * ndotl, 1e-4) * PI, vec3<f32>(18.0));
    let kd = (vec3<f32>(1.0) - f) * (1.0 - metallic);
    return (kd * albedo + spec) * ndotl;
}

fn sample_ggx_half_vector(n: vec3<f32>, roughness: f32, rng: ptr<function, u32>) -> vec3<f32> {
    let u1 = rand01(rng);
    let u2 = rand01(rng);
    let a = max(roughness * roughness, 0.002);
    let a2 = a * a;
    let phi = 2.0 * PI * u1;
    let cos_theta = sqrt(max(0.0, (1.0 - u2) / max(1.0 + (a2 - 1.0) * u2, 1e-5)));
    let sin_theta = sqrt(max(0.0, 1.0 - cos_theta * cos_theta));
    let h_local = vec3<f32>(cos(phi) * sin_theta, sin(phi) * sin_theta, cos_theta);

    let up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(n.y) > 0.99);
    let tangent = normalize(cross(up, n));
    let bitangent = cross(n, tangent);
    return normalize(tangent * h_local.x + bitangent * h_local.y + n * h_local.z);
}

fn perturb_pbr_normal_and_roughness(
    p: vec3<f32>,
    n_geo: vec3<f32>,
    v: vec3<f32>,
    roughness: f32,
    metallic: f32,
) -> vec4<f32> {
    var t1 = vec3<f32>(1.0, 0.0, 0.0);
    var t2 = vec3<f32>(0.0, 1.0, 0.0);
    var uv = p.xy;
    if (abs(n_geo.x) > 0.5) {
        t1 = vec3<f32>(0.0, 0.0, 1.0);
        t2 = vec3<f32>(0.0, 1.0, 0.0);
        uv = p.zy;
    } else if (abs(n_geo.y) > 0.5) {
        t1 = vec3<f32>(1.0, 0.0, 0.0);
        t2 = vec3<f32>(0.0, 0.0, 1.0);
        uv = p.xz;
    }

    var du = 0.0;
    var dv = 0.0;
    var r_var = 0.0;

    if (metallic > 0.45) {
        // Gebuerstetes Metall (feine Schlieren + dezente Rauheitsmodulation)
        du = sin(uv.x * 14.0 + uv.y * 52.0) * 0.015;
        dv = cos(uv.y * 96.0) * 0.032 + sin(uv.y * 28.0) * 0.015;
        r_var = sin(uv.y * 42.0) * 0.035;
    } else if (roughness < 0.38) {
        // Kacheln / glatte Oberflaechen: feine Fugen + dezente Glasur-Welligkeit
        let fx = fract(uv.x * 2.5);
        let fy = fract(uv.y * 2.5);
        let seam_x = select(0.0, 1.0, fx < 0.04 || fx > 0.96);
        let seam_y = select(0.0, 1.0, fy < 0.04 || fy > 0.96);
        du = cos(uv.x * 18.0) * sin(uv.y * 16.0) * 0.022 + (fx - 0.5) * seam_x * 0.09;
        dv = sin(uv.x * 16.0) * cos(uv.y * 18.0) * 0.022 + (fy - 0.5) * seam_y * 0.09;
        r_var = max(seam_x, seam_y) * 0.22 + sin(uv.x * 9.0 + uv.y * 11.0) * 0.02;
    } else {
        // Putz, Holz, Hof & Naturboden: mehrfrequente Mikrostruktur
        du = cos(uv.x * 21.0) * sin(uv.y * 19.0) * 0.055 + cos(uv.x * 53.0 + uv.y * 47.0) * 0.032;
        dv = sin(uv.x * 19.0) * cos(uv.y * 23.0) * 0.055 + sin(uv.x * 47.0 - uv.y * 59.0) * 0.032;
        r_var = sin(uv.x * 13.0 - uv.y * 17.0) * 0.055;
    }

    var n = normalize(n_geo + t1 * du + t2 * dv);
    if (dot(n, v) <= 0.02) {
        let blend = clamp((0.025 - dot(n, v)) / max(dot(n_geo, v) - dot(n, v), 1e-4), 0.0, 1.0);
        n = normalize(mix(n, n_geo, blend));
    }
    return vec4<f32>(n, clamp(roughness + r_var, 0.04, 1.0));
}

fn eval_clinic_point_lights(
    hit_p: vec3<f32>,
    n_geo: vec3<f32>,
    n: vec3<f32>,
    v: vec3<f32>,
    albedo: vec3<f32>,
    roughness: f32,
    metallic: f32,
) -> vec3<f32> {
    let positions = array<vec3<f32>, 4>(
        vec3<f32>(0.0, 4.7, -11.2),
        vec3<f32>(0.0, 4.7, -16.5),
        vec3<f32>(-8.0, 4.7, -23.2),
        vec3<f32>(8.0, 4.7, -23.2),
    );
    let colors = array<vec3<f32>, 4>(
        vec3<f32>(1.0, 0.90, 0.74) * 2.6,
        vec3<f32>(1.0, 0.92, 0.80) * 1.9,
        vec3<f32>(0.96, 0.98, 1.0) * 3.2,
        vec3<f32>(0.76, 0.88, 1.0) * 1.8,
    );
    var acc = vec3<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let to_l = positions[i] - hit_p;
        let dist2 = dot(to_l, to_l);
        if (dist2 < 260.0) {
            let dist = sqrt(dist2);
            let ldir = to_l / max(dist, 1e-4);
            if (dot(n_geo, ldir) > 0.0 && dot(n, ldir) > 0.0 && !occluded(hit_p + n_geo * 0.004, ldir, dist - 0.05)) {
                let atten = 1.0 / (1.0 + 0.18 * dist2);
                acc += colors[i] * atten * eval_pbr_direct(n, v, ldir, albedo, roughness, metallic);
            }
        }
    }
    return acc;
}

fn eval_direct_sun(
    hit_p: vec3<f32>,
    n_geo: vec3<f32>,
    n: vec3<f32>,
    v: vec3<f32>,
    albedo: vec3<f32>,
    roughness: f32,
    metallic: f32,
    rng: ptr<function, u32>,
) -> vec3<f32> {
    let sun_dir = normalize(params.sun_dir.xyz);
    let tag = clamp(params.sun_dir.w, 0.0, 1.0);
    let jitter_sun = normalize(sun_dir + random_in_unit_sphere(rng) * 0.012);
    if (dot(n_geo, jitter_sun) > 0.0 && dot(n, jitter_sun) > 0.0 && sun_dir.y > -0.05) {
        if (!occluded(hit_p + n_geo * 0.004, jitter_sun, 360.0)) {
            let sun_col = mix(vec3<f32>(1.0, 0.55, 0.28), vec3<f32>(1.0, 0.96, 0.88), clamp(sun_dir.y * 2.5, 0.0, 1.0));
            return sun_col * (2.35 * tag) * eval_pbr_direct(n, v, jitter_sun, albedo, roughness, metallic);
        }
    }
    return vec3<f32>(0.0);
}

fn micro_albedo_detail(p: vec3<f32>, n: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let uv = select(select(p.xy, p.zy, abs(n.x) > 0.5), p.xz, abs(n.y) > 0.5);
    let g = sin(uv.x * 11.0) * cos(uv.y * 11.0) * 0.045 + sin(uv.x * 37.0 + uv.y * 29.0) * 0.025;
    return clamp(albedo * (1.0 + g), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn ground_albedo(p: vec3<f32>) -> vec3<f32> {
    let tx = i32(floor(p.x / 6.0));
    let tz = i32(floor(p.z / 6.0));
    let even = ((tx + tz) & 1) == 0;
    let base = select(vec3<f32>(0.42, 0.28, 0.13), vec3<f32>(0.48, 0.33, 0.16), even);
    let grain = sin(p.x * 4.5) * cos(p.z * 4.5) * 0.05 + sin(p.x * 19.0 + p.z * 17.0) * 0.03;
    return clamp(base * (1.0 + grain), vec3<f32>(0.0), vec3<f32>(1.0));
}

struct PrimarySample {
    rad: vec3<f32>,
    hit_t: f32,
    normal: vec3<f32>,
    albedo: vec3<f32>,
    roughness: f32,
    is_surface: f32,
};

fn shade_raytracing(ro_in: vec3<f32>, rd_in: vec3<f32>, rng: ptr<function, u32>, reset_rc: bool) -> PrimarySample {
    let hit = trace_scene(ro_in, rd_in, INF);
    if (hit.box_idx == -1) {
        return PrimarySample(eval_sky(rd_in, true), -1.0, vec3<f32>(0.0), vec3<f32>(1.0), 1.0, 0.0);
    }

    let hit_p = ro_in + rd_in * hit.t;
    let n_geo = hit.normal;
    let v = -rd_in;
    var albedo = vec3<f32>(0.0);
    var emissive = 0.0;
    var roughness = 0.9;
    var metallic = 0.0;
    if (hit.box_idx == -2) {
        albedo = ground_albedo(hit_p);
    } else {
        let mat = load_box(u32(hit.box_idx));
        albedo = micro_albedo_detail(hit_p, n_geo, mat.albedo.rgb);
        emissive = mat.albedo.w;
        roughness = clamp(mat.min_p.w, 0.04, 1.0);
        metallic = clamp(mat.max_p.w, 0.0, 1.0);
    }

    let nr = perturb_pbr_normal_and_roughness(hit_p, n_geo, v, roughness, metallic);
    let n = nr.xyz;
    roughness = nr.w;

    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let f_view = fresnel_schlick(max(dot(n, v), 1e-4), f0);

    var rad = albedo * emissive;

    // Direkte Sonne + Klinik-Lichter mit Cook-Torrance GGX PBR + Shadow-Rays
    let direct = eval_direct_sun(hit_p, n_geo, n, v, albedo, roughness, metallic, rng)
        + eval_clinic_point_lights(hit_p, n_geo, n, v, albedo, roughness, metallic);
    rad += direct;

    // Radiance Cache im Weltkoordinaten-Gitter abfragen & mit direktem Licht fuettern
    let cached = rc_query(hit_p, n_geo);
    let diff_weight = (vec3<f32>(1.0) - f_view) * (1.0 - metallic);
    let direct_irr = direct / max(albedo, vec3<f32>(0.12)) + vec3<f32>(emissive);
    rc_update(hit_p, n_geo, direct_irr, reset_rc);

    // 2-Ray RTAO fuer kontaktierten Raum-Schatten + konvergierter Cache-GI
    var ao = 0.0;
    for (var k = 0; k < 2; k = k + 1) {
        let ao_dir = cosine_hemisphere(n_geo, rng);
        if (!occluded(hit_p + n_geo * 0.005, ao_dir, 1.6)) {
            ao += 0.5;
        }
    }

    let sky_hemi = eval_sky(normalize(vec3<f32>(n.x, max(n.y, 0.12), n.z)), false) * (0.22 * ao);
    let cache_gi = cached.rgb * min(cached.w / 8.0, 1.0) * (0.26 * ao);
    rad += albedo * diff_weight * (sky_hemi + cache_gi);

    let refl_weight = f_view * mix(1.0, 0.35, roughness * roughness);
    let refl_luma = max(refl_weight.r, max(refl_weight.g, refl_weight.b));
    if (refl_luma > 0.015) {
        let h = sample_ggx_half_vector(n, roughness, rng);
        let refl_dir = reflect(-v, h);
        if (dot(refl_dir, n_geo) > 0.001) {
            let r_origin = hit_p + n_geo * 0.004;
            let r_hit = trace_scene(r_origin, refl_dir, 120.0);
            var refl_col = vec3<f32>(0.0);
            if (r_hit.box_idx == -1) {
                refl_col = eval_sky(refl_dir, false);
            } else {
                let r_p = r_origin + refl_dir * r_hit.t;
                let r_n = r_hit.normal;
                let r_v = -refl_dir;
                var r_albedo = vec3<f32>(0.0);
                var r_emissive = 0.0;
                var r_rough = 0.9;
                var r_metal = 0.0;
                if (r_hit.box_idx == -2) {
                    r_albedo = ground_albedo(r_p);
                } else {
                    let r_mat = load_box(u32(r_hit.box_idx));
                    r_albedo = micro_albedo_detail(r_p, r_n, r_mat.albedo.rgb);
                    r_emissive = r_mat.albedo.w;
                    r_rough = clamp(r_mat.min_p.w, 0.04, 1.0);
                    r_metal = clamp(r_mat.max_p.w, 0.0, 1.0);
                }
                let r_d = eval_direct_sun(r_p, r_n, r_n, r_v, r_albedo, r_rough, r_metal, rng)
                    + eval_clinic_point_lights(r_p, r_n, r_n, r_v, r_albedo, r_rough, r_metal);
                let r_f0 = mix(vec3<f32>(0.04), r_albedo, r_metal);
                let r_f = fresnel_schlick(max(dot(r_n, r_v), 1e-4), r_f0);
                refl_col = r_albedo * r_emissive
                    + r_d
                    + r_albedo * (vec3<f32>(1.0) - r_f) * (1.0 - r_metal) * eval_sky(r_n, false) * 0.22;
            }
            rad += refl_col * refl_weight;
        }
    }

    if (hit.t > 45.0) {
        let fog_t = clamp((hit.t - 45.0) / 165.0, 0.0, 0.52);
        rad = mix(rad, eval_sky(rd_in, false), fog_t);
    }

    return PrimarySample(rad, hit.t, n, max(albedo, vec3<f32>(0.12)), roughness, 1.0);
}

fn shade_pathtracing(ro_in: vec3<f32>, rd_in: vec3<f32>, rng: ptr<function, u32>, reset_rc: bool) -> PrimarySample {
    var ro = ro_in;
    var rd = rd_in;
    var throughput = vec3<f32>(1.0);
    var radiance = vec3<f32>(0.0);
    var first_t = -1.0;
    var first_n = vec3<f32>(0.0);
    var first_albedo = vec3<f32>(1.0);
    var first_rough = 1.0;
    var is_surface = 0.0;

    for (var bounce = 0; bounce < 3; bounce = bounce + 1) {
        let hit = trace_scene(ro, rd, INF);
        if (hit.box_idx == -1) {
            radiance += throughput * eval_sky(rd, bounce == 0);
            break;
        }

        let hit_p = ro + rd * hit.t;
        let n_geo = hit.normal;
        let v = -rd;
        var albedo = vec3<f32>(0.0);
        var emissive = 0.0;
        var roughness = 0.9;
        var metallic = 0.0;
        if (hit.box_idx == -2) {
            albedo = ground_albedo(hit_p);
        } else {
            let mat = load_box(u32(hit.box_idx));
            albedo = micro_albedo_detail(hit_p, n_geo, mat.albedo.rgb);
            emissive = mat.albedo.w;
            roughness = clamp(mat.min_p.w, 0.04, 1.0);
            metallic = clamp(mat.max_p.w, 0.0, 1.0);
        }

        let nr = perturb_pbr_normal_and_roughness(hit_p, n_geo, v, roughness, metallic);
        let n = nr.xyz;
        roughness = nr.w;

        if (bounce == 0) {
            first_t = hit.t;
            first_n = n;
            first_albedo = max(albedo, vec3<f32>(0.12));
            first_rough = roughness;
            is_surface = 1.0;
        }

        if (emissive > 0.0) {
            radiance += throughput * albedo * emissive;
        }

        // Direkte Sonne + Klinik-Lichter (Cook-Torrance GGX NEE) + Radiance Cache Update
        let direct = eval_direct_sun(hit_p, n_geo, n, v, albedo, roughness, metallic, rng)
            + eval_clinic_point_lights(hit_p, n_geo, n, v, albedo, roughness, metallic);
        radiance += throughput * direct;

        let local_irr = direct / max(albedo, vec3<f32>(0.12)) + vec3<f32>(emissive);
        let prev_rc = rc_query(hit_p, n_geo);
        rc_update(hit_p, n_geo, local_irr, reset_rc && bounce == 0);

        // Radiance Caching: Auf Bounce >= 1 bei rauen/diffusen Oberflaechen den konvergierten
        // Cache-GI-Wert abrufen und Pfad varianzarm beenden (reduziert PT-Noise dramatisch!)
        let cache_conf = min(prev_rc.w / 6.0, 1.0);
        if (bounce >= 1 && roughness > 0.35 && cache_conf > 0.30) {
            radiance += throughput * albedo * (1.0 - metallic) * prev_rc.rgb * (0.48 * cache_conf);
            break;
        }

        // Indirekter Bounce mit Fresnel-Lobe-Auswahl & GGX Importance Sampling
        let f0 = mix(vec3<f32>(0.04), albedo, metallic);
        let ndotv = max(dot(n, v), 1e-4);
        let f_view = fresnel_schlick(ndotv, f0);
        let spec_luma = max(f_view.r, max(f_view.g, f_view.b));
        let diff_luma = max(albedo.r, max(albedo.g, albedo.b)) * (1.0 - metallic);
        let spec_prob = clamp(spec_luma / max(spec_luma + diff_luma, 1e-4), 0.04, 0.98);

        if (rand01(rng) < spec_prob) {
            let h = sample_ggx_half_vector(n, roughness, rng);
            let l = reflect(-v, h);
            let ndotl = dot(n, l);
            if (dot(l, n_geo) <= 0.001 || ndotl <= 0.001) {
                break;
            }
            let ndoth = max(dot(n, h), 1e-4);
            let vdoth = max(dot(v, h), 1e-4);
            let f = fresnel_schlick(vdoth, f0);
            let g = geometry_smith(ndotv, ndotl, roughness);
            throughput *= min((f * g * vdoth) / max(ndotv * ndoth * spec_prob, 1e-4), vec3<f32>(3.5));
            rd = l;
        } else {
            var l = cosine_hemisphere(n, rng);
            if (dot(l, n_geo) <= 0.001) {
                l = cosine_hemisphere(n_geo, rng);
            }
            throughput *= (vec3<f32>(1.0) - f_view) * (1.0 - metallic) * albedo / max(1.0 - spec_prob, 1e-4);
            rd = l;
        }
        ro = hit_p + n_geo * 0.004;
    }

    if (first_t > 45.0) {
        let fog_t = clamp((first_t - 45.0) / 165.0, 0.0, 0.52);
        radiance = mix(radiance, eval_sky(rd_in, false), fog_t);
    }

    return PrimarySample(radiance, first_t, first_n, first_albedo, first_rough, is_surface);
}

@compute @workgroup_size(8, 8, 1)
fn trace_realtime(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = params.dims.x;
    let h = params.dims.y;
    if (gid.x >= w || gid.y >= h) {
        return;
    }

    let pixel_idx = gid.y * w + gid.x;
    let frame_idx = params.dims.z;
    let mode = params.dims.w;
    let reset_rc = params.counts.y != 0u;

    var rng = pixel_idx * 1973u + (frame_idx * 2654435761u) + 26699u;
    _ = pcg_next(&rng);

    let jx = params.jitter_and_planes.x;
    let jy = params.jitter_and_planes.y;
    let aspect = f32(w) / f32(h);
    let tan_half_fov = params.cam_up.w;

    let ndc_x = ((f32(gid.x) + 0.5 + jx) / f32(w)) * 2.0 - 1.0;
    let ndc_y = 1.0 - ((f32(gid.y) + 0.5 + jy) / f32(h)) * 2.0;

    let ro = params.cam_pos.xyz;
    let rd = normalize(
        params.cam_forward.xyz
            + params.cam_right.xyz * (ndc_x * aspect * tan_half_fov)
            + params.cam_up.xyz * (ndc_y * tan_half_fov)
    );

    var primary = PrimarySample(vec3<f32>(0.0), -1.0, vec3<f32>(0.0), vec3<f32>(1.0), 1.0, 0.0);
    if (mode == 2u) {
        // 2 SPP pro Frame in Radiance-Cache Pathtracing + G-Buffer Demodulation
        let s0 = shade_pathtracing(ro, rd, &rng, reset_rc);
        let s1 = shade_pathtracing(ro, rd, &rng, false);
        primary = s0;
        primary.rad = 0.5 * (s0.rad + s1.rad);
    } else {
        primary = shade_raytracing(ro, rd, &rng, reset_rc);
    }

    // Tiefe & Reprojektions-Motion-Vektoren fuer FSR / XeSS / TSR + Neural Denoiser
    let near_z = params.jitter_and_planes.z;
    let far_z = params.jitter_and_planes.w;
    let hit_t = primary.hit_t;
    let world_p = select(ro + rd * 320.0, ro + rd * hit_t, hit_t > 0.0);

    var depth_ndc = 1.0;
    if (hit_t > 0.0) {
        let view_z = max(dot(world_p - ro, params.cam_forward.xyz), near_z);
        depth_ndc = clamp((far_z * (view_z - near_z)) / (view_z * (far_z - near_z)), 0.0, 1.0);
    }

    let cur_uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(f32(w), f32(h));
    let prev_clip = params.prev_view_proj * vec4<f32>(world_p, 1.0);
    var mv = vec2<f32>(0.0);
    if (prev_clip.w > 0.001) {
        let prev_ndc = prev_clip.xy / prev_clip.w;
        let prev_uv = vec2<f32>(prev_ndc.x * 0.5 + 0.5, 0.5 - prev_ndc.y * 0.5);
        mv = prev_uv - cur_uv;
    }

    // Albedo-Demodulation: Beleuchtung vom Albedo trennen -> schaerfere Kanten nach Denoising!
    var out_illum = primary.rad;
    if (primary.is_surface > 0.5) {
        out_illum = primary.rad / max(primary.albedo, vec3<f32>(0.12));
    }
    let luma = dot(out_illum, vec3<f32>(0.2126, 0.7152, 0.0722));
    if (luma > 24.0) {
        out_illum *= 24.0 / luma;
    }
    accum_buf[pixel_idx] = vec4<f32>(out_illum, depth_ndc);

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    textureStore(out_color, coord, vec4<f32>(out_illum, 1.0));
    textureStore(out_depth, coord, vec4<f32>(depth_ndc, 0.0, 0.0, 1.0));
    textureStore(out_motion, coord, vec4<f32>(mv.x, mv.y, 0.0, 1.0));
    textureStore(out_normal, coord, vec4<f32>(primary.normal, primary.roughness));
    textureStore(out_albedo, coord, vec4<f32>(primary.albedo, primary.is_surface));
}
