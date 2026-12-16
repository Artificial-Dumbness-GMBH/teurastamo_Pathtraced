struct UpscaleParams {
    dims: vec4<u32>,     // x = render_w, y = render_h, z = display_w, w = display_h
    flags: vec4<f32>,    // x = sharpness (0..1), y = reset_history (0/1), z = jitter_x, w = jitter_y
};

@group(0) @binding(0) var in_hdr: texture_2d<f32>;
@group(0) @binding(1) var in_depth: texture_2d<f32>;
@group(0) @binding(2) var in_motion: texture_2d<f32>;
@group(0) @binding(3) var in_native_upscaled: texture_2d<f32>;
@group(0) @binding(4) var<storage, read_write> tsr_history: array<vec4<f32>>;
@group(0) @binding(5) var out_ldr: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(6) var<uniform> params: UpscaleParams;

fn aces_tonemap(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

fn load_hdr(px: i32, py: i32, rw: i32, rh: i32) -> vec3<f32> {
    let cx = clamp(px, 0, rw - 1);
    let cy = clamp(py, 0, rh - 1);
    return textureLoad(in_hdr, vec2<i32>(cx, cy), 0).rgb;
}

fn load_native(px: i32, py: i32, dw: i32, dh: i32) -> vec3<f32> {
    let cx = clamp(px, 0, dw - 1);
    let cy = clamp(py, 0, dh - 1);
    return textureLoad(in_native_upscaled, vec2<i32>(cx, cy), 0).rgb;
}

fn sample_hdr_bilinear(uv: vec2<f32>, rw: i32, rh: i32) -> vec3<f32> {
    let fpos = uv * vec2<f32>(f32(rw), f32(rh)) - 0.5;
    let i0 = vec2<i32>(floor(fpos));
    let f = fract(fpos);
    let c00 = load_hdr(i0.x, i0.y, rw, rh);
    let c10 = load_hdr(i0.x + 1, i0.y, rw, rh);
    let c01 = load_hdr(i0.x, i0.y + 1, rw, rh);
    let c11 = load_hdr(i0.x + 1, i0.y + 1, rw, rh);
    return mix(mix(c00, c10, f.x), mix(c01, c11, f.x), f.y);
}

@compute @workgroup_size(8, 8, 1)
fn upscale_tsr(@builtin(global_invocation_id) gid: vec3<u32>) {
    let rw = i32(params.dims.x);
    let rh = i32(params.dims.y);
    let dw = i32(params.dims.z);
    let dh = i32(params.dims.w);
    if (i32(gid.x) >= dw || i32(gid.y) >= dh) {
        return;
    }

    let uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(f32(dw), f32(dh));
    let src_f = uv * vec2<f32>(f32(rw), f32(rh));
    let src_i = vec2<i32>(clamp(floor(src_f), vec2<f32>(0.0), vec2<f32>(f32(rw - 1), f32(rh - 1))));

    // De-jitterte Rekonstruktion + 3x3 Nachbarschafts-Clipping fuer Temporal Super-Resolution
    let jitter_uv = vec2<f32>(params.flags.z / f32(rw), params.flags.w / f32(rh));
    let center = sample_hdr_bilinear(uv - jitter_uv * 0.5, rw, rh);

    var n_min = center;
    var n_max = center;
    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            let s = load_hdr(src_i.x + dx, src_i.y + dy, rw, rh);
            n_min = min(n_min, s);
            n_max = max(n_max, s);
        }
    }

    let mv = textureLoad(in_motion, src_i, 0).xy;
    let prev_uv = uv + mv;
    let idx = gid.y * params.dims.z + gid.x;

    var resolved = center;
    if (params.flags.y < 0.5 && prev_uv.x >= 0.0 && prev_uv.x < 1.0 && prev_uv.y >= 0.0 && prev_uv.y < 1.0) {
        let p_coord = vec2<u32>(
            clamp(u32(prev_uv.x * f32(dw)), 0u, params.dims.z - 1u),
            clamp(u32(prev_uv.y * f32(dh)), 0u, params.dims.w - 1u),
        );
        let hist = tsr_history[p_coord.y * params.dims.z + p_coord.x].rgb;
        let clamped_hist = clamp(hist, n_min, n_max);
        resolved = mix(clamped_hist, center, 0.22);
    }

    // RCAS-aehnliche Kanten-Schaerfung
    let sharp = clamp(params.flags.x, 0.0, 1.0) * 0.35;
    if (sharp > 0.001) {
        let n = load_hdr(src_i.x, src_i.y - 1, rw, rh);
        let s = load_hdr(src_i.x, src_i.y + 1, rw, rh);
        let e = load_hdr(src_i.x + 1, src_i.y, rw, rh);
        let w_s = load_hdr(src_i.x - 1, src_i.y, rw, rh);
        let avg_cross = 0.25 * (n + s + e + w_s);
        resolved = max(resolved + (center - avg_cross) * sharp, vec3<f32>(0.0));
    }

    tsr_history[idx] = vec4<f32>(resolved, 1.0);

    let mapped = aces_tonemap(resolved);
    let srgb = pow(mapped, vec3<f32>(1.0 / 2.2));
    textureStore(out_ldr, vec2<i32>(i32(gid.x), i32(gid.y)), vec4<f32>(srgb, 1.0));
}

@compute @workgroup_size(8, 8, 1)
fn tonemap_hdr(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dw = i32(params.dims.z);
    let dh = i32(params.dims.w);
    let gx = i32(gid.x);
    let gy = i32(gid.y);
    if (gx >= dw || gy >= dh) {
        return;
    }

    let c = load_native(gx, gy, dw, dh);
    let sharp = clamp(params.flags.x, 0.0, 1.0) * 0.25;
    var hdr = c;
    if (sharp > 0.001) {
        let n = load_native(gx, gy - 1, dw, dh);
        let s = load_native(gx, gy + 1, dw, dh);
        let e = load_native(gx + 1, gy, dw, dh);
        let w_s = load_native(gx - 1, gy, dw, dh);
        hdr = max(c + (c - 0.25 * (n + s + e + w_s)) * sharp, vec3<f32>(0.0));
    }

    let mapped = aces_tonemap(hdr);
    let srgb = pow(mapped, vec3<f32>(1.0 / 2.2));
    textureStore(out_ldr, vec2<i32>(gx, gy), vec4<f32>(srgb, 1.0));
}
