struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
};

struct HimmelUniforms {
    sonnen_richtung: vec4<f32>, // xyz = dir to sun, w = tag_faktor (0 = night, 1 = day)
    himmel_oben: vec4<f32>,
    himmel_horizont: vec4<f32>,
    nebel_farbe: vec4<f32>,
    zeit_und_nebel: vec4<f32>,  // x = time, y = fog_density, z = cloud_density, w = unused
    kamera_pos: vec4<f32>,      // xyz = camera world position
};

@group(3) @binding(0)
var<uniform> himmel: HimmelUniforms;

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i + vec2<f32>(0.0, 0.0));
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm2(p: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var pos = p;
    let rot = mat2x2<f32>(0.80, -0.60, 0.60, 0.80);
    for (var i = 0; i < 4; i = i + 1) {
        v += a * noise2(pos);
        pos = rot * pos * 2.03 + vec2<f32>(17.1, 31.7);
        a *= 0.5;
    }
    return v;
}

fn henyey_greenstein(cos_theta: f32, g: f32) -> f32 {
    let g2 = g * g;
    let denom = max(1.0 + g2 - 2.0 * g * cos_theta, 0.001);
    return (1.0 - g2) / (4.0 * 3.14159265 * pow(denom, 1.5));
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let cam_pos = himmel.kamera_pos.xyz;
    let rd = normalize(mesh.world_position.xyz - cam_pos);
    let sun_dir = normalize(himmel.sonnen_richtung.xyz);
    let tag_faktor = clamp(himmel.sonnen_richtung.w, 0.0, 1.0);
    let zeit = himmel.zeit_und_nebel.x;

    // 1. Himmel-Gradient (Horizont -> Zenit)
    let hoch = clamp(rd.y, 0.0, 1.0);
    let grad = pow(hoch, 0.55);
    var col = mix(himmel.himmel_horizont.rgb, himmel.himmel_oben.rgb, grad);

    // 2. Sonne & Mond
    let cos_sun = dot(rd, sun_dir);
    let sun_disc = smoothstep(0.9985, 0.9994, cos_sun);
    let sun_glow = pow(max(cos_sun, 0.0), 16.0) * 0.45 + pow(max(cos_sun, 0.0), 128.0) * 0.9;
    let sun_color = mix(vec3<f32>(1.0, 0.45, 0.18), vec3<f32>(1.0, 0.95, 0.82), clamp(sun_dir.y * 2.5, 0.0, 1.0));
    col += sun_color * (sun_disc * 3.0 + sun_glow) * smoothstep(-0.08, 0.15, sun_dir.y);

    // Nacht: Sterne und Mond
    let nacht_faktor = 1.0 - tag_faktor;
    if (nacht_faktor > 0.05 && rd.y > 0.02) {
        let star_uv = floor(rd.xz / max(rd.y + 0.15, 0.1) * 140.0);
        let star_rnd = hash21(star_uv);
        let star = smoothstep(0.993, 0.999, star_rnd) * smoothstep(0.02, 0.35, rd.y);
        col += vec3<f32>(0.85, 0.92, 1.0) * star * nacht_faktor * 1.4;

        let moon_dir = normalize(vec3<f32>(-sun_dir.x, abs(sun_dir.y) + 0.25, -sun_dir.z));
        let cos_moon = dot(rd, moon_dir);
        let moon_disc = smoothstep(0.9988, 0.9994, cos_moon);
        let moon_glow = pow(max(cos_moon, 0.0), 32.0) * 0.18;
        col += vec3<f32>(0.75, 0.85, 1.0) * (moon_disc * 1.3 + moon_glow) * nacht_faktor;
    }

    // 3. Wolken per Raymarching auf einer Wolkenschicht (y = 32..44)
    if (rd.y > 0.03) {
        let t_start = max((32.0 - cam_pos.y) / rd.y, 0.0);
        let t_end = max((44.0 - cam_pos.y) / rd.y, t_start + 1.0);
        let steps = 8;
        let dt = min((t_end - t_start) / f32(steps), 18.0);
        var trans = 1.0;
        var cloud_acc = vec3<f32>(0.0);
        let cloud_dens_mul = himmel.zeit_und_nebel.z;
        let phase = mix(0.6, henyey_greenstein(cos_sun, 0.55) * 2.5, 0.5);
        let cloud_light = mix(vec3<f32>(0.18, 0.22, 0.32), vec3<f32>(1.0, 0.97, 0.92), tag_faktor) * (0.7 + phase * 0.5);

        for (var i = 0; i < 8; i = i + 1) {
            let t = t_start + (f32(i) + 0.5) * dt;
            let p = cam_pos + rd * t;
            let wind = vec2<f32>(zeit * 1.6, zeit * 0.45);
            let n = fbm2(p.xz * 0.018 + wind * 0.05);
            let dens = smoothstep(0.50, 0.78, n) * cloud_dens_mul;
            if (dens > 0.001) {
                let sample_abs = exp(-dens * dt * 0.065);
                cloud_acc += trans * cloud_light * (1.0 - sample_abs);
                trans *= sample_abs;
                if (trans < 0.05) {
                    break;
                }
            }
        }
        let horizon_fade = smoothstep(0.03, 0.22, rd.y);
        col = mix(col, col * trans + cloud_acc, horizon_fade);
    }

    // 4. Volumetrischer Bodennebel per Raymarching (y = 0..10)
    let fog_dens_mul = himmel.zeit_und_nebel.y;
    if (fog_dens_mul > 0.0001) {
        let fog_steps = 12;
        let max_dist = 90.0;
        let dt_fog = max_dist / f32(fog_steps);
        var fog_trans = 1.0;
        var fog_acc = vec3<f32>(0.0);
        let hg = henyey_greenstein(cos_sun, 0.45);
        let fog_inscatter = himmel.nebel_farbe.rgb + sun_color * hg * 0.35 * tag_faktor;

        for (var i = 0; i < 12; i = i + 1) {
            let t = (f32(i) + 0.5) * dt_fog;
            let p = cam_pos + rd * t;
            if (p.y >= 0.0 && p.y <= 12.0) {
                let height_falloff = exp(-max(p.y, 0.0) * 0.32);
                let wisp = 0.7 + 0.3 * noise2(p.xz * 0.08 + vec2<f32>(zeit * 0.15, 0.0));
                let d = fog_dens_mul * height_falloff * wisp;
                let step_t = exp(-d * dt_fog);
                fog_acc += fog_trans * fog_inscatter * (1.0 - step_t);
                fog_trans *= step_t;
            }
        }
        // Nahe am Horizont leicht abdichten fuer nahtlosen Uebergang
        let horizon_band = exp(-abs(rd.y) * 14.0) * 0.42;
        col = col * fog_trans + fog_acc;
        col = mix(col, himmel.nebel_farbe.rgb, horizon_band);
    }

    return vec4<f32>(col, 1.0);
}
