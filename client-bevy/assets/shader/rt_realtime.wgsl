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
    counts: vec4<u32>,          // x = box_count, y = reset_history, z = display_w, w = display_h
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

const PI: f32 = 3.14159265;
const INF: f32 = 1e20;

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

fn trace_scene(ro: vec3<f32>, rd: vec3<f32>, max_dist: f32) -> HitInfo {
    var best = HitInfo(max_dist, vec3<f32>(0.0, 1.0, 0.0), -1);

    // Analytische Bodenebene y = 0.0 (spart 256 Gras-AABBs fuer doppelte RT-Performance!)
    if (rd.y < -1e-5 && ro.y > 0.001) {
        let tg = -ro.y / rd.y;
        if (tg > 0.001 && tg < best.t) {
            let gp = ro + rd * tg;
            if (abs(gp.x) <= 52.0 && abs(gp.z) <= 52.0) {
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

    let n_boxes = params.counts.x;
    for (var i = 0u; i < n_boxes; i = i + 1u) {
        let b = load_box(i);
        let span = intersect_aabb(ro, inv_rd, b.min_p.xyz, b.max_p.xyz, best.t);
        if (span.x <= span.y) {
            best.t = span.x;
            best.box_idx = i32(i);
            let p = ro + rd * span.x;
            let center = 0.5 * (b.min_p.xyz + b.max_p.xyz);
            let half_ext = max(0.5 * (b.max_p.xyz - b.min_p.xyz), vec3<f32>(1e-4));
            let rel = (p - center) / half_ext;
            let ax = abs(rel.x);
            let ay = abs(rel.y);
            let az = abs(rel.z);
            if (ax >= ay && ax >= az) {
                best.normal = vec3<f32>(sign(rel.x), 0.0, 0.0);
            } else if (ay >= ax && ay >= az) {
                best.normal = vec3<f32>(0.0, sign(rel.y), 0.0);
            } else {
                best.normal = vec3<f32>(0.0, 0.0, sign(rel.z));
            }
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
    let n_boxes = params.counts.x;
    for (var i = 0u; i < n_boxes; i = i + 1u) {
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
        vec3<f32>(0.0, 3.7, -8.0),
        vec3<f32>(0.0, 3.7, -10.7),
        vec3<f32>(-5.0, 3.7, -14.8),
        vec3<f32>(5.0, 3.7, -14.8),
    );
    let colors = array<vec3<f32>, 4>(
        vec3<f32>(1.0, 0.90, 0.74) * 1.9,
        vec3<f32>(1.0, 0.92, 0.80) * 1.35,
        vec3<f32>(0.96, 0.98, 1.0) * 2.3,
        vec3<f32>(0.76, 0.88, 1.0) * 1.15,
    );
    var acc = vec3<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let to_l = positions[i] - hit_p;
        let dist2 = dot(to_l, to_l);
        if (dist2 < 140.0) {
            let dist = sqrt(dist2);
            let ldir = to_l / max(dist, 1e-4);
            if (dot(n_geo, ldir) > 0.0 && dot(n, ldir) > 0.0 && !occluded(hit_p + n_geo * 0.004, ldir, dist - 0.05)) {
                let atten = 1.0 / (1.0 + 0.35 * dist2);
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
        if (!occluded(hit_p + n_geo * 0.004, jitter_sun, 250.0)) {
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

fn shade_raytracing(ro_in: vec3<f32>, rd_in: vec3<f32>, rng: ptr<function, u32>) -> vec4<f32> {
    let hit = trace_scene(ro_in, rd_in, INF);
    if (hit.box_idx == -1) {
        return vec4<f32>(eval_sky(rd_in, true), -1.0);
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

    // 2-Ray RTAO fuer kontaktierten Raum-Schatten
    var ao = 0.0;
    for (var k = 0; k < 2; k = k + 1) {
        let ao_dir = cosine_hemisphere(n_geo, rng);
        if (!occluded(hit_p + n_geo * 0.005, ao_dir, 1.6)) {
            ao += 0.5;
        }
    }

    // Indirektes Himmelslicht (diffuse Energieerhaltung) + GGX-gesampelte 1-Bounce Reflection
    let sky_hemi = eval_sky(normalize(vec3<f32>(n.x, max(n.y, 0.12), n.z)), false) * (0.24 * ao);
    rad += albedo * (vec3<f32>(1.0) - f_view) * (1.0 - metallic) * sky_hemi;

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

    return vec4<f32>(rad, hit.t);
}

fn shade_pathtracing(ro_in: vec3<f32>, rd_in: vec3<f32>, rng: ptr<function, u32>) -> vec4<f32> {
    var ro = ro_in;
    var rd = rd_in;
    var throughput = vec3<f32>(1.0);
    var radiance = vec3<f32>(0.0);
    var first_t = -1.0;

    for (var bounce = 0; bounce < 3; bounce = bounce + 1) {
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

        if (emissive > 0.0) {
            radiance += throughput * albedo * emissive;
        }

        // Direkte Sonne + Klinik-Lichter (Cook-Torrance GGX Next-Event Estimation)
        let direct = eval_direct_sun(hit_p, n_geo, n, v, albedo, roughness, metallic, rng)
            + eval_clinic_point_lights(hit_p, n_geo, n, v, albedo, roughness, metallic);
        radiance += throughput * direct;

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
            throughput *= min((f * g * vdoth) / max(ndotv * ndoth * spec_prob, 1e-4), vec3<f32>(4.0));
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

    return vec4<f32>(radiance, first_t);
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

    var rng = pixel_idx * 1973u + (frame_idx & 65535u) * 9277u + 26699u;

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

    var sample_res = vec4<f32>(0.0);
    if (mode == 2u) {
        // 2 SPP pro Frame fuer spuerbar ruhigeres Echtzeit-Pathtracing
        let s0 = shade_pathtracing(ro, rd, &rng);
        let s1 = shade_pathtracing(ro, rd, &rng);
        sample_res = vec4<f32>(0.5 * (s0.rgb + s1.rgb), s0.w);
    } else {
        sample_res = shade_raytracing(ro, rd, &rng);
    }

    // Tiefe & Reprojektions-Motion-Vektoren fuer FSR 3.1.6 / FSR 4.1.1 / XeSS / TSR
    let near_z = params.jitter_and_planes.z;
    let far_z = params.jitter_and_planes.w;
    let hit_t = sample_res.w;
    let world_p = select(ro + rd * 200.0, ro + rd * hit_t, hit_t > 0.0);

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

    // Leichtes internes temporales Denoising im PT-Modus (mit Bewegungserkennung)
    var out_hdr = sample_res.rgb;
    if (mode == 2u && params.counts.y == 0u) {
        let prev = accum_buf[pixel_idx];
        let motion_px = length(mv * vec2<f32>(f32(w), f32(h)));
        let depth_diff = abs(prev.w - depth_ndc);
        if (motion_px < 1.2 && depth_diff < 0.025) {
            let blend = 0.28;
            out_hdr = mix(prev.rgb, out_hdr, blend);
        }
    }
    accum_buf[pixel_idx] = vec4<f32>(out_hdr, depth_ndc);

    // Fireflies begrenzen fuer sauberes HDR-Upscaling
    let luma = dot(out_hdr, vec3<f32>(0.2126, 0.7152, 0.0722));
    if (luma > 16.0) {
        out_hdr *= 16.0 / luma;
    }

    let coord = vec2<i32>(i32(gid.x), i32(gid.y));
    textureStore(out_color, coord, vec4<f32>(out_hdr, 1.0));
    textureStore(out_depth, coord, vec4<f32>(depth_ndc, 0.0, 0.0, 1.0));
    textureStore(out_motion, coord, vec4<f32>(mv.x, mv.y, 0.0, 1.0));
}
