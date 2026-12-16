struct DenoiseParams {
    dims: vec4<u32>,   // x = w, y = h, z = step_size, w = mode (1=RT, 2=PT)
    flags: vec4<f32>,  // x = enabled (0/1), y = reset_history (0/1), z = reserved, w = reserved
};

@group(0) @binding(0) var in_hdr: texture_2d<f32>;
@group(0) @binding(1) var in_depth: texture_2d<f32>;
@group(0) @binding(2) var in_motion: texture_2d<f32>;
@group(0) @binding(3) var<storage, read_write> history_buf: array<vec4<f32>>;
@group(0) @binding(4) var out_hdr: texture_storage_2d<rgba16float, write>;
@group(0) @binding(5) var<uniform> params: DenoiseParams;

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn load_hdr(px: i32, py: i32, w: i32, h: i32) -> vec3<f32> {
    let cx = clamp(px, 0, w - 1);
    let cy = clamp(py, 0, h - 1);
    return textureLoad(in_hdr, vec2<i32>(cx, cy), 0).rgb;
}

fn load_depth(px: i32, py: i32, w: i32, h: i32) -> f32 {
    let cx = clamp(px, 0, w - 1);
    let cy = clamp(py, 0, h - 1);
    return textureLoad(in_depth, vec2<i32>(cx, cy), 0).r;
}

fn atrous_filter(gx: i32, gy: i32, w: i32, h: i32, center_col: vec3<f32>, center_d: f32, step_sz: i32, luma_sigma: f32) -> vec3<f32> {
    if (center_d >= 0.9999) {
        return center_col;
    }

    let k = array<f32, 5>(0.0625, 0.25, 0.375, 0.25, 0.0625);
    let c_lum = log(1.0 + max(luma(center_col), 0.0));
    let depth_scale = max(center_d, 1e-3) * 0.04;

    var sum_col = center_col * 0.140625;
    var sum_w = 0.140625;

    for (var dy = -2; dy <= 2; dy = dy + 1) {
        for (var dx = -2; dx <= 2; dx = dx + 1) {
            if (dx == 0 && dy == 0) {
                continue;
            }
            let nx = gx + dx * step_sz;
            let ny = gy + dy * step_sz;
            if (nx < 0 || nx >= w || ny < 0 || ny >= h) {
                continue;
            }
            let n_col = textureLoad(in_hdr, vec2<i32>(nx, ny), 0).rgb;
            let n_d = textureLoad(in_depth, vec2<i32>(nx, ny), 0).r;
            if (n_d >= 0.9999) {
                continue;
            }

            let d_diff = abs(n_d - center_d) / depth_scale;
            let w_depth = exp(-d_diff * d_diff * 4.5);

            let n_lum = log(1.0 + max(luma(n_col), 0.0));
            let l_diff = abs(n_lum - c_lum);
            let w_luma = exp(-l_diff * l_diff / max(luma_sigma * luma_sigma, 1e-4));

            let wk = k[dx + 2] * k[dy + 2];
            let weight = wk * w_depth * w_luma;
            sum_col += n_col * weight;
            sum_w += weight;
        }
    }

    return sum_col / max(sum_w, 1e-5);
}

@compute @workgroup_size(8, 8, 1)
fn denoise_pass1(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = i32(params.dims.x);
    let h = i32(params.dims.y);
    let gx = i32(gid.x);
    let gy = i32(gid.y);
    if (gx >= w || gy >= h) {
        return;
    }

    let coord = vec2<i32>(gx, gy);
    let c = load_hdr(gx, gy, w, h);
    if (params.flags.x < 0.5) {
        textureStore(out_hdr, coord, vec4<f32>(c, 1.0));
        return;
    }

    let d = load_depth(gx, gy, w, h);
    let mode = params.dims.w;

    // 3x3 Nachbarschaftsstatistik fuer stabiles Temporal Clamping
    var mean = vec3<f32>(0.0);
    var m2 = vec3<f32>(0.0);
    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            let s = load_hdr(gx + dx, gy + dy, w, h);
            mean += s;
            m2 += s * s;
        }
    }
    mean /= 9.0;
    m2 /= 9.0;
    let stddev = sqrt(max(m2 - mean * mean, vec3<f32>(0.0)));
    let sigma = select(1.45, 1.95, mode == 2u);
    let n_min = max(mean - stddev * sigma, vec3<f32>(0.0));
    let n_max = mean + stddev * sigma;

    let mv = textureLoad(in_motion, coord, 0).xy;
    let cur_uv = (vec2<f32>(gid.xy) + 0.5) / vec2<f32>(f32(w), f32(h));
    let prev_uv = cur_uv + mv;
    let idx = gid.y * params.dims.x + gid.x;

    var temporal = c;
    if (params.flags.y < 0.5
        && d < 0.9999
        && prev_uv.x >= 0.0
        && prev_uv.x < 1.0
        && prev_uv.y >= 0.0
        && prev_uv.y < 1.0)
    {
        let px = clamp(u32(prev_uv.x * f32(w)), 0u, params.dims.x - 1u);
        let py = clamp(u32(prev_uv.y * f32(h)), 0u, params.dims.y - 1u);
        let prev = history_buf[py * params.dims.x + px];
        let rel_d = abs(prev.w - d) / max(d, 1e-3);
        let motion_px = length(mv * vec2<f32>(f32(w), f32(h)));
        if (rel_d < 0.06 && motion_px < 24.0) {
            let clamped_prev = clamp(prev.rgb, n_min, n_max);
            let alpha = select(0.28, 0.16, mode == 2u);
            temporal = mix(clamped_prev, c, alpha);
        }
    }

    history_buf[idx] = vec4<f32>(temporal, d);

    let luma_sigma = select(0.32, 0.55, mode == 2u);
    let filtered = atrous_filter(gx, gy, w, h, temporal, d, 1, luma_sigma);
    textureStore(out_hdr, coord, vec4<f32>(filtered, 1.0));
}

@compute @workgroup_size(8, 8, 1)
fn denoise_pass2(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = i32(params.dims.x);
    let h = i32(params.dims.y);
    let gx = i32(gid.x);
    let gy = i32(gid.y);
    if (gx >= w || gy >= h) {
        return;
    }

    let coord = vec2<i32>(gx, gy);
    let c = load_hdr(gx, gy, w, h);
    if (params.flags.x < 0.5) {
        textureStore(out_hdr, coord, vec4<f32>(c, 1.0));
        return;
    }

    let d = load_depth(gx, gy, w, h);
    let mode = params.dims.w;
    let luma_sigma = select(0.24, 0.42, mode == 2u);
    let filtered = atrous_filter(gx, gy, w, h, c, d, 2, luma_sigma);
    textureStore(out_hdr, coord, vec4<f32>(filtered, 1.0));
}
