struct PathTracerParams {
    cam_pos: vec4<f32>,
    cam_forward: vec4<f32>,
    cam_right: vec4<f32>,
    cam_up: vec4<f32>,     // w = tan(fov_y / 2)
    sun_dir: vec4<f32>,    // w = tag_faktor (0..1)
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    dims: vec4<u32>,       // x = width, y = height, z = sample_offset, w = samples_per_dispatch
    counts: vec4<u32>,     // x = total_boxes, y = target_samples, z = static_boxes, w = bvh_nodes
};

struct GpuBox {
    min_p: vec4<f32>,      // xyz = min, w = roughness
    max_p: vec4<f32>,      // xyz = max, w = metallic
    albedo: vec4<f32>,     // rgb = linear albedo, w = emissive
};

@group(0) @binding(0) var output_tex: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(1) var<storage, read_write> accum_buf: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> params: PathTracerParams;
@group(0) @binding(3) var<storage, read> boxes_raw: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read> bvh_nodes: array<vec4<f32>>;

fn load_box(idx: u32) -> GpuBox {
    let base = idx * 3u;
    return GpuBox(boxes_raw[base], boxes_raw[base + 1u], boxes_raw[base + 2u]);
}

const PI: f32 = 3.14159265;
const INF: f32 = 1e20;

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
    box_idx: i32,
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
        sky += vec3<f32>(12.0, 10.5, 8.2) * tag;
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

fn micro_albedo_detail(p: vec3<f32>, n: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let uv = select(select(p.xy, p.zy, abs(n.x) > 0.5), p.xz, abs(n.y) > 0.5);
    let g = sin(uv.x * 11.0) * cos(uv.y * 11.0) * 0.045 + sin(uv.x * 37.0 + uv.y * 29.0) * 0.025;
    return clamp(albedo * (1.0 + g), vec3<f32>(0.0), vec3<f32>(1.0));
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
        du = sin(uv.x * 14.0 + uv.y * 52.0) * 0.015;
        dv = cos(uv.y * 96.0) * 0.032 + sin(uv.y * 28.0) * 0.015;
        r_var = sin(uv.y * 42.0) * 0.035;
    } else if (roughness < 0.38) {
        let fx = fract(uv.x * 2.5);
        let fy = fract(uv.y * 2.5);
        let seam_x = select(0.0, 1.0, fx < 0.04 || fx > 0.96);
        let seam_y = select(0.0, 1.0, fy < 0.04 || fy > 0.96);
        du = cos(uv.x * 18.0) * sin(uv.y * 16.0) * 0.022 + (fx - 0.5) * seam_x * 0.09;
        dv = sin(uv.x * 16.0) * cos(uv.y * 18.0) * 0.022 + (fy - 0.5) * seam_y * 0.09;
        r_var = max(seam_x, seam_y) * 0.22 + sin(uv.x * 9.0 + uv.y * 11.0) * 0.02;
    } else {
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
    // Vier Innenraumlichter der lebensgrossen Praxis (Rezeption, Flur, Behandlung, Schlachthaus)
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

fn aces_tonemap(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@compute @workgroup_size(8, 8, 1)
fn pathtrace(@builtin(global_invocation_id) gid: vec3<u32>) {
    let width = params.dims.x;
    let height = params.dims.y;
    if (gid.x >= width || gid.y >= height) {
        return;
    }

    let pixel_idx = gid.y * width + gid.x;
    let sample_start = params.dims.z;
    let spp = params.dims.w;

    var prev = select(accum_buf[pixel_idx].rgb, vec3<f32>(0.0), sample_start == 0u);
    let aspect = f32(width) / f32(height);
    let tan_half_fov = params.cam_up.w;
    let sun_dir = normalize(params.sun_dir.xyz);
    let tag = clamp(params.sun_dir.w, 0.0, 1.0);

    for (var s = 0u; s < spp; s = s + 1u) {
        let sample_id = sample_start + s;
        var rng = pixel_idx * 1973u + sample_id * 9277u + 26699u;

        let jx = rand01(&rng);
        let jy = rand01(&rng);
        let ndc_x = ((f32(gid.x) + jx) / f32(width)) * 2.0 - 1.0;
        let ndc_y = 1.0 - ((f32(gid.y) + jy) / f32(height)) * 2.0;

        var ro = params.cam_pos.xyz;
        var rd = normalize(
            params.cam_forward.xyz
                + params.cam_right.xyz * (ndc_x * aspect * tan_half_fov)
                + params.cam_up.xyz * (ndc_y * tan_half_fov)
        );

        var throughput = vec3<f32>(1.0);
        var radiance = vec3<f32>(0.0);
        let rd_primary = rd;
        var first_t = -1.0;

        for (var bounce = 0; bounce < 4; bounce = bounce + 1) {
            let hit = trace_scene(ro, rd, INF);
            if (hit.box_idx == -1) {
                radiance += throughput * eval_sky(rd, bounce == 0);
                break;
            }
            if (bounce == 0) {
                first_t = hit.t;
            }

            let hit_p = ro + rd * hit.t;
            let n_geo = hit.normal;
            let v = -rd;
            var albedo = vec3<f32>(0.0);
            var emissive = 0.0;
            var roughness = 0.9;
            var metallic = 0.0;
            if (hit.box_idx == -2) {
                let tx = i32(floor(hit_p.x / 6.0));
                let tz = i32(floor(hit_p.z / 6.0));
                let even = ((tx + tz) & 1) == 0;
                let base_g = select(vec3<f32>(0.42, 0.28, 0.13), vec3<f32>(0.48, 0.33, 0.16), even);
                albedo = micro_albedo_detail(hit_p, n_geo, base_g);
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

            if (emissive > 0.0) {
                radiance += throughput * albedo * emissive;
            }

            // Direkte Sonnenbeleuchtung (Cook-Torrance GGX Next-Event Estimation)
            let jitter_sun = normalize(sun_dir + random_in_unit_sphere(&rng) * 0.015);
            if (dot(n_geo, jitter_sun) > 0.0 && dot(n, jitter_sun) > 0.0 && sun_dir.y > -0.05) {
                if (!occluded(hit_p + n_geo * 0.004, jitter_sun, 360.0)) {
                    let sun_col = mix(vec3<f32>(1.0, 0.55, 0.28), vec3<f32>(1.0, 0.96, 0.88), clamp(sun_dir.y * 2.5, 0.0, 1.0));
                    radiance += throughput * sun_col * (2.4 * tag)
                        * eval_pbr_direct(n, v, jitter_sun, albedo, roughness, metallic);
                }
            }

            // Klinik-Innenraumlichter (Cook-Torrance GGX PBR)
            radiance += throughput
                * eval_clinic_point_lights(hit_p, n_geo, n, v, albedo, roughness, metallic);

            // Indirekter Bounce mit Schlick-Fresnel-Lobe-Auswahl & GGX Importance Sampling
            let f0 = mix(vec3<f32>(0.04), albedo, metallic);
            let ndotv = max(dot(n, v), 1e-4);
            let f_view = fresnel_schlick(ndotv, f0);
            let spec_luma = max(f_view.r, max(f_view.g, f_view.b));
            let diff_luma = max(albedo.r, max(albedo.g, albedo.b)) * (1.0 - metallic);
            let spec_prob = clamp(spec_luma / max(spec_luma + diff_luma, 1e-4), 0.04, 0.98);

            if (rand01(&rng) < spec_prob) {
                let h = sample_ggx_half_vector(n, roughness, &rng);
                let l = reflect(-v, h);
                let ndotl = dot(n, l);
                if (dot(l, n_geo) <= 0.001 || ndotl <= 0.001) {
                    break;
                }
                let ndoth = max(dot(n, h), 1e-4);
                let vdoth = max(dot(v, h), 1e-4);
                let f = fresnel_schlick(vdoth, f0);
                let g = geometry_smith(ndotv, ndotl, roughness);
                throughput *= min((f * g * vdoth) / max(ndotv * ndoth * spec_prob, 1e-4), vec3<f32>(4.0));
                rd = l;
            } else {
                var l = cosine_hemisphere(n, &rng);
                if (dot(l, n_geo) <= 0.001) {
                    l = cosine_hemisphere(n_geo, &rng);
                }
                throughput *= (vec3<f32>(1.0) - f_view) * (1.0 - metallic) * albedo / max(1.0 - spec_prob, 1e-4);
                rd = l;
            }
            ro = hit_p + n_geo * 0.004;

            // Russian Roulette ab Bounce 2
            if (bounce >= 2) {
                let p_surv = clamp(max(throughput.r, max(throughput.g, throughput.b)), 0.1, 0.95);
                if (rand01(&rng) > p_surv) {
                    break;
                }
                throughput /= p_surv;
            }
        }

        if (first_t > 45.0) {
            let fog_t = clamp((first_t - 45.0) / 165.0, 0.0, 0.50);
            radiance = mix(radiance, eval_sky(rd_primary, false), fog_t);
        }

        prev += radiance;
    }

    let total_samples = sample_start + spp;
    accum_buf[pixel_idx] = vec4<f32>(prev, f32(total_samples));

    let avg = prev / max(f32(total_samples), 1.0);
    let mapped = aces_tonemap(avg);
    let srgb = pow(mapped, vec3<f32>(1.0 / 2.2));
    textureStore(output_tex, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(srgb, 1.0));
}
