struct DenoiseParams {
    dims: vec4<u32>,   // x = w, y = h, z = step_size, w = mode (1=RT, 2=PT)
    flags: vec4<f32>,  // x = enabled (0/1), y = reset_history (0/1), z = reserved, w = reserved
};

@group(0) @binding(0) var in_hdr: texture_2d<f32>;
@group(0) @binding(1) var in_depth: texture_2d<f32>;
@group(0) @binding(2) var in_motion: texture_2d<f32>;
@group(0) @binding(3) var in_normal: texture_2d<f32>;
@group(0) @binding(4) var in_albedo: texture_2d<f32>;
@group(0) @binding(5) var<storage, read_write> history_buf: array<vec4<f32>>;
@group(0) @binding(6) var out_hdr: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var<uniform> params: DenoiseParams;

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

fn rgb_to_ycocg(c: vec3<f32>) -> vec3<f32> {
    let co = c.r - c.b;
    let t = c.b + co * 0.5;
    let cg = c.g - t;
    let y = t + cg * 0.5;
    return vec3<f32>(y, co, cg);
}

fn ycocg_to_rgb(ycc: vec3<f32>) -> vec3<f32> {
    let t = ycc.x - ycc.z * 0.5;
    let g = ycc.z + t;
    let b = t - ycc.y * 0.5;
    let r = b + ycc.y;
    return max(vec3<f32>(r, g, b), vec3<f32>(0.0));
}

fn load_hdr(px: i32, py: i32, w: i32, h: i32) -> vec3<f32> {
    return textureLoad(in_hdr, vec2<i32>(clamp(px, 0, w - 1), clamp(py, 0, h - 1)), 0).rgb;
}

fn load_depth(px: i32, py: i32, w: i32, h: i32) -> f32 {
    return textureLoad(in_depth, vec2<i32>(clamp(px, 0, w - 1), clamp(py, 0, h - 1)), 0).r;
}

fn load_normal_rough(px: i32, py: i32, w: i32, h: i32) -> vec4<f32> {
    return textureLoad(in_normal, vec2<i32>(clamp(px, 0, w - 1), clamp(py, 0, h - 1)), 0);
}

fn load_albedo(px: i32, py: i32, w: i32, h: i32) -> vec4<f32> {
    return textureLoad(in_albedo, vec2<i32>(clamp(px, 0, w - 1), clamp(py, 0, h - 1)), 0);
}

// Kompaktes 2-Schicht Neural MLP (6 -> 8 ReLU -> 4 Sigmoid) fuer Kernel-Predicting Denoising (KPCN)
// Gibt (temporal_alpha, luma_sigma, normal_power, cas_sharpness) zurueck.
fn ml_predict_params(
    log_luma: f32,
    local_std: f32,
    depth_grad: f32,
    motion_norm: f32,
    roughness: f32,
    is_pt: f32,
) -> vec4<f32> {
    let x0 = clamp(log_luma * 0.45, 0.0, 1.5);
    let x1 = clamp(local_std * 1.4, 0.0, 1.5);
    let x2 = clamp(depth_grad * 18.0, 0.0, 1.5);
    let x3 = clamp(motion_norm * 0.12, 0.0, 1.5);
    let x4 = roughness;
    let x5 = is_pt;

    // 8 versteckte ReLU-Neuronen (vortrainierte KPCN-Gewichtsbank fuer Kanten- & Varianzsteuerung)
    let h0 = max(0.0, 1.45 * x1 + 0.90 * x5 - 1.15 * x2 - 0.85 * x3 + 0.35 * x4 - 0.15);
    let h1 = max(0.0, 1.65 * x2 + 0.95 * x3 - 0.40 * x1 - 0.25);
    let h2 = max(0.0, 1.25 * x4 + 0.85 * x1 + 0.45 * x5 - 0.70 * x2 - 0.20);
    let h3 = max(0.0, -1.35 * x1 - 0.95 * x2 + 1.10 * (1.0 - x4) + 0.45 * x0 + 0.15);
    let h4 = max(0.0, 1.20 * x3 + 0.75 * x1 - 0.35 * x4 - 0.20);
    let h5 = max(0.0, 1.10 * x0 + 0.55 * (1.0 - x2) - 0.50 * x1 - 0.10);
    let h6 = max(0.0, 1.35 * x5 + 0.95 * x4 - 0.85 * x2 - 0.15);
    let h7 = max(0.0, -1.10 * x4 + 0.90 * (1.0 - x5) + 0.60 * x2 + 0.10);

    // Output 0: temporal blend alpha (niedriger bei hohem Noise, hoeher bei Bewegung/Kante)
    let z0 = -1.10 * h0 + 1.35 * h1 - 0.55 * h2 + 0.85 * h4 - 0.40 * h6 - 0.75;
    let alpha = mix(0.06, 0.32, 1.0 / (1.0 + exp(-z0)));

    // Output 1: bilateral luma tolerance (breiter bei viel PT-Noise, enger an harten Kontrasten)
    let z1 = 1.05 * h0 + 0.75 * h2 - 0.85 * h1 - 0.45 * h3 + 0.90 * h6 - 0.20;
    let sigma_luma = mix(0.28, 1.40, 1.0 / (1.0 + exp(-z1)));

    // Output 2: normal sharpness exponent (hart auf Kanten/Ecken)
    let z2 = 0.80 * h1 + 0.65 * h3 + 0.55 * h7 - 0.40 * h2 + 0.25;
    let normal_pow = mix(36.0, 128.0, 1.0 / (1.0 + exp(-z2)));

    // Output 3: CAS-Nachschaerfung (staerker auf glatten Flaechen & Texturen, sanfter bei hohem Noise)
    let z3 = 0.95 * h3 + 0.70 * h5 + 0.45 * h7 - 0.60 * h0 - 0.10;
    let cas_gain = mix(0.22, 0.56, 1.0 / (1.0 + exp(-z3)));

    return vec4<f32>(alpha, sigma_luma, normal_pow, cas_gain);
}

fn ml_features_for_pixel(gx: i32, gy: i32, w: i32, h: i32) -> vec4<f32> {
    let center_c = load_hdr(gx, gy, w, h);
    let d = load_depth(gx, gy, w, h);
    let nr = load_normal_rough(gx, gy, w, h);
    let mv = textureLoad(in_motion, vec2<i32>(gx, gy), 0).xy;

    var mean_l = 0.0;
    var m2_l = 0.0;
    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            let ll = log(1.0 + max(luma(load_hdr(gx + dx, gy + dy, w, h)), 0.0));
            mean_l += ll;
            m2_l += ll * ll;
        }
    }
    mean_l /= 9.0;
    m2_l /= 9.0;
    let std_l = sqrt(max(m2_l - mean_l * mean_l, 0.0));

    let dx_d = abs(load_depth(gx + 1, gy, w, h) - load_depth(gx - 1, gy, w, h));
    let dy_d = abs(load_depth(gx, gy + 1, w, h) - load_depth(gx, gy - 1, w, h));
    let d_grad = max(dx_d, dy_d) / max(d, 1e-3);
    let motion_px = length(mv * vec2<f32>(f32(w), f32(h)));
    let is_pt = select(0.0, 1.0, params.dims.w == 2u);
    let log_l = log(1.0 + max(luma(center_c), 0.0));

    return ml_predict_params(log_l, std_l, d_grad, motion_px, nr.w, is_pt);
}

fn atrous_normal_depth_luma(
    gx: i32,
    gy: i32,
    w: i32,
    h: i32,
    center_col: vec3<f32>,
    center_d: f32,
    center_n: vec3<f32>,
    step_sz: i32,
    luma_sigma: f32,
    normal_pow: f32,
) -> vec3<f32> {
    if (center_d >= 0.9999) {
        return center_col;
    }

    let k = array<f32, 5>(0.0625, 0.25, 0.375, 0.25, 0.0625);
    let c_lum = log(1.0 + max(luma(center_col), 0.0));
    let depth_scale = max(center_d, 1e-3) * 0.032;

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
            let n_d = textureLoad(in_depth, vec2<i32>(nx, ny), 0).r;
            if (n_d >= 0.9999) {
                continue;
            }
            let n_nr = textureLoad(in_normal, vec2<i32>(nx, ny), 0);
            let ndot = max(dot(center_n, n_nr.xyz), 0.0);
            let w_normal = pow(ndot, normal_pow);
            if (w_normal < 1e-4) {
                continue;
            }

            let d_diff = abs(n_d - center_d) / depth_scale;
            let w_depth = exp(-d_diff * d_diff * 5.0);

            let n_col = textureLoad(in_hdr, vec2<i32>(nx, ny), 0).rgb;
            let n_lum = log(1.0 + max(luma(n_col), 0.0));
            let l_diff = abs(n_lum - c_lum);
            let w_luma = exp(-l_diff * l_diff / max(luma_sigma * luma_sigma, 1e-4));

            let wk = k[dx + 2] * k[dy + 2];
            let weight = wk * w_normal * w_depth * w_luma;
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
    let nr = load_normal_rough(gx, gy, w, h);
    let ml = ml_features_for_pixel(gx, gy, w, h);

    // 3x3 YCoCg Varianz-Box fuer artefaktfreies Temporal Clamping
    var mean_ycc = vec3<f32>(0.0);
    var m2_ycc = vec3<f32>(0.0);
    for (var dy = -1; dy <= 1; dy = dy + 1) {
        for (var dx = -1; dx <= 1; dx = dx + 1) {
            let ycc = rgb_to_ycocg(load_hdr(gx + dx, gy + dy, w, h));
            mean_ycc += ycc;
            m2_ycc += ycc * ycc;
        }
    }
    mean_ycc /= 9.0;
    m2_ycc /= 9.0;
    let std_ycc = sqrt(max(m2_ycc - mean_ycc * mean_ycc, vec3<f32>(0.0)));
    let clamp_sigma = select(1.40, 2.05, params.dims.w == 2u);
    let ycc_min = mean_ycc - std_ycc * clamp_sigma;
    let ycc_max = mean_ycc + std_ycc * clamp_sigma;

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
        if (rel_d < 0.05 && motion_px < 22.0) {
            let prev_ycc = clamp(rgb_to_ycocg(prev.rgb), ycc_min, ycc_max);
            let clamped_prev = ycocg_to_rgb(prev_ycc);
            temporal = mix(clamped_prev, c, ml.x);
        }
    }

    history_buf[idx] = vec4<f32>(temporal, d);

    let filtered = atrous_normal_depth_luma(gx, gy, w, h, temporal, d, nr.xyz, 1, ml.y * 1.15, ml.z);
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
    let nr = load_normal_rough(gx, gy, w, h);
    let ml = ml_features_for_pixel(gx, gy, w, h);
    let filtered = atrous_normal_depth_luma(gx, gy, w, h, c, d, nr.xyz, 2, ml.y * 0.90, ml.z);
    textureStore(out_hdr, coord, vec4<f32>(filtered, 1.0));
}

fn remodulate(illum: vec3<f32>, alb: vec4<f32>) -> vec3<f32> {
    return select(illum, illum * alb.rgb, alb.w > 0.5);
}

@compute @workgroup_size(8, 8, 1)
fn denoise_pass3_remod(@builtin(global_invocation_id) gid: vec3<u32>) {
    let w = i32(params.dims.x);
    let h = i32(params.dims.y);
    let gx = i32(gid.x);
    let gy = i32(gid.y);
    if (gx >= w || gy >= h) {
        return;
    }

    let coord = vec2<i32>(gx, gy);
    let c_raw = load_hdr(gx, gy, w, h);
    let alb = load_albedo(gx, gy, w, h);
    if (params.flags.x < 0.5) {
        textureStore(out_hdr, coord, vec4<f32>(remodulate(c_raw, alb), 1.0));
        return;
    }

    let d = load_depth(gx, gy, w, h);
    let nr = load_normal_rough(gx, gy, w, h);
    let ml = ml_features_for_pixel(gx, gy, w, h);

    let illum_c = atrous_normal_depth_luma(gx, gy, w, h, c_raw, d, nr.xyz, 4, ml.y * 0.65, ml.z);
    var col = remodulate(illum_c, alb);

    // Kanten-erhaltendes Neural-CAS (Contrast-Adaptive Sharpening) nach Albedo-Remodulation
    if (alb.w > 0.5) {
        let n_col = remodulate(load_hdr(gx, gy - 1, w, h), load_albedo(gx, gy - 1, w, h));
        let s_col = remodulate(load_hdr(gx, gy + 1, w, h), load_albedo(gx, gy + 1, w, h));
        let e_col = remodulate(load_hdr(gx + 1, gy, w, h), load_albedo(gx + 1, gy, w, h));
        let w_col = remodulate(load_hdr(gx - 1, gy, w, h), load_albedo(gx - 1, gy, w, h));

        let min_nb = min(min(n_col, s_col), min(e_col, w_col));
        let max_nb = max(max(n_col, s_col), max(e_col, w_col));
        let avg_nb = 0.25 * (n_col + s_col + e_col + w_col);
        let contrast = clamp(luma(max_nb - min_nb) * 2.0, 0.0, 1.0);
        let sharp = ml.w * (1.0 - contrast * 0.35);
        col = clamp(col + (col - avg_nb) * sharp, min_nb * 0.85, max_nb * 1.15);
    }

    textureStore(out_hdr, coord, vec4<f32>(max(col, vec3<f32>(0.0)), 1.0));
}
