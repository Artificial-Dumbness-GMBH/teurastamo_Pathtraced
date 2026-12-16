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
        sky += vec3<f32>(10.0, 8.8, 7.0) * tag;
    }
    return sky;
}

fn eval_clinic_point_lights(hit_p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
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

fn eval_direct_sun(hit_p: vec3<f32>, n: vec3<f32>, rng: ptr<function, u32>) -> vec3<f32> {
    let sun_dir = normalize(params.sun_dir.xyz);
    let tag = clamp(params.sun_dir.w, 0.0, 1.0);
    let jitter_sun = normalize(sun_dir + random_in_unit_sphere(rng) * 0.012);
    let ndotl = max(dot(n, jitter_sun), 0.0);
    if (ndotl > 0.0 && sun_dir.y > -0.05) {
        if (!occluded(hit_p + n * 0.004, jitter_sun, 250.0)) {
            let sun_col = mix(vec3<f32>(1.0, 0.55, 0.28), vec3<f32>(1.0, 0.96, 0.88), clamp(sun_dir.y * 2.5, 0.0, 1.0));
            return sun_col * (ndotl * 2.35 * tag);
        }
    }
    return vec3<f32>(0.0);
}

fn micro_albedo_detail(p: vec3<f32>, n: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let uv = select(select(p.xy, p.zy, abs(n.x) > 0.5), p.xz, abs(n.y) > 0.5);
    let g = sin(uv.x * 11.0) * cos(uv.y * 11.0) * 0.045 + sin(uv.x * 37.0 + uv.y * 29.0) * 0.025;
    return clamp(albedo * (1.0 + g), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn shade_raytracing(ro_in: vec3<f32>, rd_in: vec3<f32>, rng: ptr<function, u32>) -> vec4<f32> {
    let hit = trace_scene(ro_in, rd_in, INF);
    if (hit.box_idx < 0) {
        return vec4<f32>(eval_sky(rd_in, true), -1.0);
    }

    let mat = load_box(u32(hit.box_idx));
    let hit_p = ro_in + rd_in * hit.t;
    let n = hit.normal;
    let albedo = micro_albedo_detail(hit_p, n, mat.albedo.rgb);
    let emissive = mat.albedo.w;
    let roughness = clamp(mat.min_p.w, 0.04, 1.0);
    let metallic = clamp(mat.max_p.w, 0.0, 1.0);

    var rad = albedo * emissive;

    // Direkte Sonne + Klinik-Lichter mit echten Shadow-Rays
    let direct = eval_direct_sun(hit_p, n, rng) + eval_clinic_point_lights(hit_p, n);

    // 2-Ray RTAO fuer kontaktierten Raum-Schatten
    var ao = 0.0;
    for (var k = 0; k < 2; k = k + 1) {
        let ao_dir = cosine_hemisphere(n, rng);
        if (!occluded(hit_p + n * 0.005, ao_dir, 1.6)) {
            ao += 0.5;
        }
    }

    // Indirektes Himmelslicht + 1-Bounce Raytraced Reflection (fuer Metall / glaenzende Flaechen)
    let sky_hemi = eval_sky(normalize(vec3<f32>(n.x, max(n.y, 0.12), n.z)), false) * (0.24 * ao);
    rad += albedo * (1.0 - metallic * 0.65) * (direct + sky_hemi);

    let spec_weight = mix(0.06, 0.90, metallic) + (1.0 - roughness) * 0.16;
    if (spec_weight > 0.08) {
        let refl_dir = normalize(reflect(rd_in, n) + random_in_unit_sphere(rng) * roughness * 0.22);
        if (dot(refl_dir, n) > 0.0) {
            let r_hit = trace_scene(hit_p + n * 0.004, refl_dir, 120.0);
            var refl_col = vec3<f32>(0.0);
            if (r_hit.box_idx < 0) {
                refl_col = eval_sky(refl_dir, false);
            } else {
                let r_mat = load_box(u32(r_hit.box_idx));
                let r_p = hit_p + n * 0.004 + refl_dir * r_hit.t;
                let r_d = eval_direct_sun(r_p, r_hit.normal, rng) + eval_clinic_point_lights(r_p, r_hit.normal);
                refl_col = r_mat.albedo.rgb * (r_mat.albedo.w + r_d + eval_sky(r_hit.normal, false) * 0.2);
            }
            rad += refl_col * mix(vec3<f32>(1.0), albedo, metallic) * clamp(spec_weight, 0.0, 0.95);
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
        if (hit.box_idx < 0) {
            radiance += throughput * eval_sky(rd, bounce == 0);
            break;
        }
        if (bounce == 0) {
            first_t = hit.t;
        }

        let mat = load_box(u32(hit.box_idx));
        let hit_p = ro + rd * hit.t;
        let n = hit.normal;
        let albedo = micro_albedo_detail(hit_p, n, mat.albedo.rgb);
        let emissive = mat.albedo.w;
        let roughness = clamp(mat.min_p.w, 0.04, 1.0);
        let metallic = clamp(mat.max_p.w, 0.0, 1.0);

        if (emissive > 0.0) {
            radiance += throughput * albedo * emissive;
        }

        let direct = eval_direct_sun(hit_p, n, rng) + eval_clinic_point_lights(hit_p, n);
        radiance += throughput * albedo * direct;

        let diff_dir = cosine_hemisphere(n, rng);
        let refl_dir = normalize(reflect(rd, n) + random_in_unit_sphere(rng) * roughness * 0.40);
        let spec_prob = clamp(mix(0.08, 0.92, metallic) + (1.0 - roughness) * 0.15, 0.05, 0.95);

        if (rand01(rng) < spec_prob && dot(refl_dir, n) > 0.0) {
            rd = refl_dir;
            throughput *= mix(vec3<f32>(0.92), albedo, metallic);
        } else {
            rd = diff_dir;
            throughput *= albedo;
        }
        ro = hit_p + n * 0.004;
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
