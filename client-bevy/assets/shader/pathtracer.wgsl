struct PathTracerParams {
    cam_pos: vec4<f32>,
    cam_forward: vec4<f32>,
    cam_right: vec4<f32>,
    cam_up: vec4<f32>,     // w = tan(fov_y / 2)
    sun_dir: vec4<f32>,    // w = tag_faktor (0..1)
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    dims: vec4<u32>,       // x = width, y = height, z = sample_offset, w = samples_per_dispatch
    counts: vec4<u32>,     // x = box_count, y = target_samples, z = 0, w = 0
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

fn trace_scene(ro: vec3<f32>, rd: vec3<f32>, max_dist: f32) -> HitInfo {
    var best = HitInfo(max_dist, vec3<f32>(0.0, 1.0, 0.0), -1);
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
        sky += vec3<f32>(12.0, 10.5, 8.2) * tag;
    }
    return sky;
}

fn eval_clinic_point_lights(hit_p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    // Vier Innenraumlichter der lebensgrossen Praxis (Rezeption, Flur, Behandlung, Schlachthaus)
    let positions = array<vec3<f32>, 4>(
        vec3<f32>(0.0, 3.35, -7.8),
        vec3<f32>(0.0, 3.35, -10.0),
        vec3<f32>(-3.9, 3.35, -12.5),
        vec3<f32>(3.9, 3.35, -12.5),
    );
    let colors = array<vec3<f32>, 4>(
        vec3<f32>(1.0, 0.92, 0.78) * 1.7,
        vec3<f32>(1.0, 0.94, 0.84) * 1.25,
        vec3<f32>(0.96, 0.98, 1.0) * 2.1,
        vec3<f32>(0.76, 0.88, 1.0) * 1.0,
    );
    var acc = vec3<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let to_l = positions[i] - hit_p;
        let dist2 = dot(to_l, to_l);
        if (dist2 < 100.0) {
            let dist = sqrt(dist2);
            let ldir = to_l / max(dist, 1e-4);
            let ndotl = max(dot(n, ldir), 0.0);
            if (ndotl > 0.0 && !occluded(hit_p + n * 0.004, ldir, dist - 0.05)) {
                let atten = 1.0 / (1.0 + 0.35 * dist2);
                acc += colors[i] * ndotl * atten;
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

        for (var bounce = 0; bounce < 4; bounce = bounce + 1) {
            let hit = trace_scene(ro, rd, INF);
            if (hit.box_idx < 0) {
                radiance += throughput * eval_sky(rd, bounce == 0);
                break;
            }

            let mat = load_box(u32(hit.box_idx));
            let hit_p = ro + rd * hit.t;
            let n = hit.normal;
            let albedo = mat.albedo.rgb;
            let emissive = mat.albedo.w;
            let roughness = clamp(mat.min_p.w, 0.04, 1.0);
            let metallic = clamp(mat.max_p.w, 0.0, 1.0);

            if (emissive > 0.0) {
                radiance += throughput * albedo * emissive;
            }

            // Direkte Sonnenbeleuchtung (Next-Event Estimation mit weichem Schatten-Jitter)
            let jitter_sun = normalize(sun_dir + random_in_unit_sphere(&rng) * 0.015);
            let ndotl = max(dot(n, jitter_sun), 0.0);
            if (ndotl > 0.0 && sun_dir.y > -0.05) {
                if (!occluded(hit_p + n * 0.004, jitter_sun, 250.0)) {
                    let sun_col = mix(vec3<f32>(1.0, 0.55, 0.28), vec3<f32>(1.0, 0.96, 0.88), clamp(sun_dir.y * 2.5, 0.0, 1.0));
                    radiance += throughput * albedo * sun_col * (ndotl * 2.4 * tag);
                }
            }

            // Klinik-Innenraumlichter
            radiance += throughput * albedo * eval_clinic_point_lights(hit_p, n);

            // Indirekter Bounce (Diffus + Glossy Reflexion)
            let diff_dir = cosine_hemisphere(n, &rng);
            let refl_dir = normalize(reflect(rd, n) + random_in_unit_sphere(&rng) * roughness * 0.45);
            let spec_prob = mix(0.08, 0.92, metallic) + (1.0 - roughness) * 0.15;

            if (rand01(&rng) < clamp(spec_prob, 0.05, 0.95) && dot(refl_dir, n) > 0.0) {
                rd = refl_dir;
                throughput *= mix(vec3<f32>(0.92), albedo, metallic);
            } else {
                rd = diff_dir;
                throughput *= albedo;
            }
            ro = hit_p + n * 0.004;

            // Russian Roulette ab Bounce 2
            if (bounce >= 2) {
                let p_surv = clamp(max(throughput.r, max(throughput.g, throughput.b)), 0.1, 0.95);
                if (rand01(&rng) > p_surv) {
                    break;
                }
                throughput /= p_surv;
            }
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
