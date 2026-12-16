use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    math::Affine2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const TEX_SIZE: usize = 256;

pub struct TexturenPlugin;

impl Plugin for TexturenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PbrMaterialBibliothek>();
    }
}

#[derive(Resource, Clone)]
pub struct PbrMaterialBibliothek {
    pub gras: Handle<StandardMaterial>,
    pub pflaster: Handle<StandardMaterial>,
    pub putz: Handle<StandardMaterial>,
    pub putz_innen: Handle<StandardMaterial>,
    pub ziegel: Handle<StandardMaterial>,
    pub holz: Handle<StandardMaterial>,
    pub holz_dunkel: Handle<StandardMaterial>,
    pub kacheln_hell: Handle<StandardMaterial>,
    pub kacheln_kalt: Handle<StandardMaterial>,
    pub beton_dunkel: Handle<StandardMaterial>,
    pub stahl: Handle<StandardMaterial>,
    pub eisen_dunkel: Handle<StandardMaterial>,
    pub rinde: Handle<StandardMaterial>,
    pub laub_a: Handle<StandardMaterial>,
    pub laub_b: Handle<StandardMaterial>,
    pub fell_normal: Handle<Image>,
    pub fell_roughness: Handle<Image>,
}

impl FromWorld for PbrMaterialBibliothek {
    fn from_world(world: &mut World) -> Self {
        let mut images = Vec::<(Handle<Image>, Image)>::new();
        let add_img = |world: &mut World, img: Image| -> Handle<Image> {
            let mut assets = world.resource_mut::<Assets<Image>>();
            assets.add(img)
        };
        let _ = &mut images;

        let gras_set = baue_gras_texturen();
        let pflaster_set = baue_pflaster_texturen();
        let putz_set = baue_putz_texturen([242, 224, 196], 18.0);
        let putz_innen_set = baue_putz_texturen([246, 236, 218], 10.0);
        let ziegel_set = baue_ziegel_texturen();
        let holz_set = baue_holz_texturen([168, 114, 66]);
        let holz_dunkel_set = baue_holz_texturen([108, 70, 42]);
        let kacheln_hell_set = baue_kacheln_texturen([242, 232, 214], [194, 178, 156], 0.28, 0.42);
        let kacheln_kalt_set = baue_kacheln_texturen([198, 214, 220], [116, 130, 138], 0.22, 0.48);
        let beton_dunkel_set = baue_beton_texturen();
        let stahl_set = baue_stahl_texturen([202, 208, 214], 0.90, 0.22);
        let eisen_set = baue_stahl_texturen([92, 98, 108], 0.85, 0.36);
        let rinde_set = baue_rinde_texturen();
        let laub_a_set = baue_laub_texturen([186, 128, 52], [140, 108, 48]);
        let laub_b_set = baue_laub_texturen([224, 142, 54], [176, 114, 44]);
        let fell_set = baue_fell_texturen();

        let fell_normal = add_img(world, fell_set.normal);
        let fell_roughness = add_img(world, fell_set.mr);

        let mut make_mat = |set: TexturSet,
                            tile: Vec2,
                            rough_mul: f32,
                            metal_mul: f32,
                            reflectance: f32|
         -> Handle<StandardMaterial> {
            let base = add_img(world, set.albedo);
            let norm = add_img(world, set.normal);
            let mr = add_img(world, set.mr);
            let mut mats = world.resource_mut::<Assets<StandardMaterial>>();
            mats.add(StandardMaterial {
                base_color_texture: Some(base),
                normal_map_texture: Some(norm),
                metallic_roughness_texture: Some(mr),
                perceptual_roughness: rough_mul,
                metallic: metal_mul,
                reflectance,
                uv_transform: Affine2::from_scale(tile),
                ..default()
            })
        };

        Self {
            gras: make_mat(gras_set, Vec2::splat(2.0), 1.0, 1.0, 0.30),
            pflaster: make_mat(pflaster_set, Vec2::splat(2.5), 1.0, 1.0, 0.45),
            putz: make_mat(putz_set, Vec2::splat(2.0), 1.0, 1.0, 0.35),
            putz_innen: make_mat(putz_innen_set, Vec2::splat(2.0), 1.0, 1.0, 0.35),
            ziegel: make_mat(ziegel_set, Vec2::splat(2.2), 1.0, 1.0, 0.45),
            holz: make_mat(holz_set, Vec2::splat(1.5), 1.0, 1.0, 0.42),
            holz_dunkel: make_mat(holz_dunkel_set, Vec2::splat(1.5), 1.0, 1.0, 0.40),
            kacheln_hell: make_mat(kacheln_hell_set, Vec2::splat(4.0), 1.0, 1.0, 0.60),
            kacheln_kalt: make_mat(kacheln_kalt_set, Vec2::splat(3.0), 1.0, 1.0, 0.62),
            beton_dunkel: make_mat(beton_dunkel_set, Vec2::splat(3.0), 1.0, 1.0, 0.55),
            stahl: make_mat(stahl_set, Vec2::splat(1.5), 1.0, 1.0, 0.70),
            eisen_dunkel: make_mat(eisen_set, Vec2::splat(1.5), 1.0, 1.0, 0.60),
            rinde: make_mat(rinde_set, Vec2::new(1.0, 2.0), 1.0, 1.0, 0.25),
            laub_a: make_mat(laub_a_set, Vec2::splat(2.0), 1.0, 1.0, 0.32),
            laub_b: make_mat(laub_b_set, Vec2::splat(2.0), 1.0, 1.0, 0.32),
            fell_normal,
            fell_roughness,
        }
    }
}

struct TexturSet {
    albedo: Image,
    normal: Image,
    mr: Image,
}

fn repeat_sampler() -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    })
}

fn zu_image(bytes: Vec<u8>, format: TextureFormat) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: TEX_SIZE as u32,
            height: TEX_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        bytes,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = repeat_sampler();
    img
}

fn hash2(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut n = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iy as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n & 0x00ff_ffff) as f32 / 16_777_215.0
}

fn tile_noise(u: f32, v: f32, period: i32, seed: u32) -> f32 {
    let x = u * period as f32;
    let y = v * period as f32;
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);

    let wrap = |k: i32| ((k % period) + period) % period;
    let x0w = wrap(x0);
    let x1w = wrap(x0 + 1);
    let y0w = wrap(y0);
    let y1w = wrap(y0 + 1);

    let a = hash2(x0w, y0w, seed);
    let b = hash2(x1w, y0w, seed);
    let c = hash2(x0w, y1w, seed);
    let d = hash2(x1w, y1w, seed);

    let ab = a + (b - a) * sx;
    let cd = c + (d - c) * sx;
    ab + (cd - ab) * sy
}

fn tile_fbm(u: f32, v: f32, base_period: i32, octaves: u32, seed: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    let mut p = base_period;
    for oct in 0..octaves {
        sum += amp * tile_noise(u, v, p, seed.wrapping_add(oct * 97));
        norm += amp;
        amp *= 0.5;
        p *= 2;
    }
    sum / norm.max(1e-5)
}

fn clamp_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        clamp_u8(a[0] as f32 + (b[0] as f32 - a[0] as f32) * t),
        clamp_u8(a[1] as f32 + (b[1] as f32 - a[1] as f32) * t),
        clamp_u8(a[2] as f32 + (b[2] as f32 - a[2] as f32) * t),
    ]
}

fn baue_normal_aus_hoehe(height: &[f32], strength: f32) -> Vec<u8> {
    let mut out = vec![0u8; TEX_SIZE * TEX_SIZE * 4];
    let at = |x: i32, y: i32| -> f32 {
        let wx = ((x % TEX_SIZE as i32) + TEX_SIZE as i32) as usize % TEX_SIZE;
        let wy = ((y % TEX_SIZE as i32) + TEX_SIZE as i32) as usize % TEX_SIZE;
        height[wy * TEX_SIZE + wx]
    };
    for y in 0..TEX_SIZE as i32 {
        for x in 0..TEX_SIZE as i32 {
            let tl = at(x - 1, y - 1);
            let tc = at(x, y - 1);
            let tr = at(x + 1, y - 1);
            let ml = at(x - 1, y);
            let mr = at(x + 1, y);
            let bl = at(x - 1, y + 1);
            let bc = at(x, y + 1);
            let br = at(x + 1, y + 1);

            let dx = (tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl);
            let dy = (bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr);
            let n = Vec3::new(-dx * strength, -dy * strength, 1.0).normalize();
            let idx = (y as usize * TEX_SIZE + x as usize) * 4;
            out[idx] = clamp_u8((n.x * 0.5 + 0.5) * 255.0);
            out[idx + 1] = clamp_u8((n.y * 0.5 + 0.5) * 255.0);
            out[idx + 2] = clamp_u8((n.z * 0.5 + 0.5) * 255.0);
            out[idx + 3] = 255;
        }
    }
    out
}

fn baue_textur_set(
    albedo_bytes: Vec<u8>,
    height: &[f32],
    normal_strength: f32,
    rough_bytes: &[f32],
    metal_bytes: &[f32],
) -> TexturSet {
    let normal_bytes = baue_normal_aus_hoehe(height, normal_strength);
    let mut mr_bytes = vec![0u8; TEX_SIZE * TEX_SIZE * 4];
    for i in 0..(TEX_SIZE * TEX_SIZE) {
        let idx = i * 4;
        mr_bytes[idx] = 0;
        mr_bytes[idx + 1] = clamp_u8(rough_bytes[i] * 255.0);
        mr_bytes[idx + 2] = clamp_u8(metal_bytes[i] * 255.0);
        mr_bytes[idx + 3] = 255;
    }
    TexturSet {
        albedo: zu_image(albedo_bytes, TextureFormat::Rgba8UnormSrgb),
        normal: zu_image(normal_bytes, TextureFormat::Rgba8Unorm),
        mr: zu_image(mr_bytes, TextureFormat::Rgba8Unorm),
    }
}

fn baue_gras_texturen() -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.92f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let macro_n = tile_fbm(u, v, 4, 4, 11);
            let blade = tile_noise(u * 2.0, v * 0.5, 32, 77);
            let fine = tile_noise(u, v, 64, 131);
            let h = macro_n * 0.45 + blade * 0.35 + fine * 0.20;
            let i = y * TEX_SIZE + x;
            height[i] = h;
            rough[i] = 0.84 + (1.0 - blade) * 0.12;

            // Warme beige-ocker Savannen-/Wiesenpalette passend zum Beige-Orange-Stil
            let erde = [176, 146, 102];
            let halm_gold = [194, 162, 92];
            let halm_oliv = [142, 148, 82];
            let mut rgb = mix_rgb(erde, halm_gold, (macro_n * 1.3).clamp(0.0, 1.0));
            rgb = mix_rgb(rgb, halm_oliv, (blade * 0.85).clamp(0.0, 1.0));
            let idx = i * 4;
            albedo[idx] = rgb[0];
            albedo[idx + 1] = rgb[1];
            albedo[idx + 2] = rgb[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 2.2, &rough, &metal)
}

fn baue_pflaster_texturen() -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.75f32; n];
    let metal = vec![0.0f32; n];

    let cols = 6.0_f32;
    let rows = 8.0_f32;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let row = (v * rows).floor();
            let shift = if (row as i32) % 2 == 0 { 0.0 } else { 0.5 };
            let gx = (u * cols + shift).fract();
            let gy = (v * rows).fract();
            let cell_x = (u * cols + shift).floor() as i32 % cols as i32;
            let cell_y = row as i32;

            let fuge_x = gx.min(1.0 - gx);
            let fuge_y = gy.min(1.0 - gy);
            let dist_fuge = fuge_x.min(fuge_y);
            let stein_mask = ((dist_fuge - 0.045) / 0.055).clamp(0.0, 1.0);

            let grain = tile_fbm(u, v, 8, 4, 211);
            let tone = hash2(cell_x, cell_y, 307);
            let i = y * TEX_SIZE + x;
            height[i] = stein_mask * (0.72 + 0.28 * grain);
            rough[i] = 0.88 - stein_mask * (0.18 + 0.08 * grain);

            let stein_a = [228, 202, 166];
            let stein_b = [208, 178, 140];
            let fuge = [138, 114, 88];
            let stein = mix_rgb(stein_a, stein_b, tone * 0.7 + grain * 0.3);
            let rgb = mix_rgb(fuge, stein, stein_mask);
            let idx = i * 4;
            albedo[idx] = rgb[0];
            albedo[idx + 1] = rgb[1];
            albedo[idx + 2] = rgb[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 3.0, &rough, &metal)
}

fn baue_putz_texturen(basis: [u8; 3], kontrast: f32) -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.84f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let fbm = tile_fbm(u, v, 6, 4, 419);
            let grit = tile_noise(u, v, 48, 503);
            let h = fbm * 0.65 + grit * 0.35;
            let i = y * TEX_SIZE + x;
            height[i] = h;
            rough[i] = 0.76 + (1.0 - h) * 0.16;

            let delta = (h - 0.5) * kontrast;
            let idx = i * 4;
            albedo[idx] = clamp_u8(basis[0] as f32 + delta);
            albedo[idx + 1] = clamp_u8(basis[1] as f32 + delta * 0.92);
            albedo[idx + 2] = clamp_u8(basis[2] as f32 + delta * 0.85);
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 1.4, &rough, &metal)
}

fn baue_ziegel_texturen() -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.68f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let reihe = (v * 8.0).floor();
            let gy = (v * 8.0).fract();
            let gx = ((u * 8.0) + if reihe as i32 % 2 == 0 { 0.0 } else { 0.5 }).fract();
            let welle = (gx * std::f32::consts::PI).sin();
            let ueberlapp = (1.0 - gy) * 0.65 + 0.35;
            let noise = tile_fbm(u, v, 8, 3, 613);
            let cell = hash2((u * 8.0) as i32, reihe as i32, 619);

            let i = y * TEX_SIZE + x;
            height[i] = welle * 0.6 + ueberlapp * 0.3 + noise * 0.1;
            rough[i] = 0.60 + noise * 0.18;

            let hell = [232, 128, 56];
            let dunkel = [184, 82, 34];
            let schatten = (gy * 0.45 + (1.0 - welle) * 0.25).clamp(0.0, 0.75);
            let base = mix_rgb(hell, dunkel, cell * 0.45 + schatten);
            let idx = i * 4;
            albedo[idx] = base[0];
            albedo[idx + 1] = base[1];
            albedo[idx + 2] = base[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 3.2, &rough, &metal)
}

fn baue_holz_texturen(basis: [u8; 3]) -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.70f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let brett = (v * 6.0).floor() as i32;
            let gy = (v * 6.0).fract();
            let fuge = (gy.min(1.0 - gy) / 0.035).clamp(0.0, 1.0);

            let faser = tile_fbm(u * 0.5, v * 4.0, 8, 4, 709);
            let ringe = ((u * 4.0 + faser * 2.4) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let varianz = hash2(brett, 0, 733);
            let i = y * TEX_SIZE + x;
            height[i] = fuge * (0.65 + 0.25 * ringe + 0.1 * faser);
            rough[i] = 0.58 + (1.0 - ringe) * 0.18 + (1.0 - fuge) * 0.16;

            let dunkel = [
                (basis[0] as f32 * 0.62) as u8,
                (basis[1] as f32 * 0.60) as u8,
                (basis[2] as f32 * 0.58) as u8,
            ];
            let hell = [
                (basis[0] as f32 * 1.12).min(255.0) as u8,
                (basis[1] as f32 * 1.10).min(255.0) as u8,
                (basis[2] as f32 * 1.05).min(255.0) as u8,
            ];
            let holz = mix_rgb(dunkel, hell, ringe * 0.65 + varianz * 0.25);
            let rgb = mix_rgb([56, 36, 22], holz, fuge);
            let idx = i * 4;
            albedo[idx] = rgb[0];
            albedo[idx + 1] = rgb[1];
            albedo[idx + 2] = rgb[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 2.2, &rough, &metal)
}

fn baue_kacheln_texturen(
    kachel: [u8; 3],
    fuge: [u8; 3],
    rough_min: f32,
    rough_max: f32,
) -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![rough_min; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let gx = (u * 4.0).fract();
            let gy = (v * 4.0).fract();
            let rand = gx.min(1.0 - gx).min(gy.min(1.0 - gy));
            let mask = ((rand - 0.025) / 0.025).clamp(0.0, 1.0);
            let fleck = tile_fbm(u, v, 6, 3, 811);
            let cell = hash2((u * 4.0) as i32, (v * 4.0) as i32, 823);

            let i = y * TEX_SIZE + x;
            height[i] = mask * (0.90 + 0.10 * fleck);
            rough[i] = rough_max - mask * ((rough_max - rough_min) * (0.7 + 0.3 * fleck));

            let mod_k = [
                clamp_u8(kachel[0] as f32 + (cell - 0.5) * 10.0 + (fleck - 0.5) * 8.0),
                clamp_u8(kachel[1] as f32 + (cell - 0.5) * 10.0 + (fleck - 0.5) * 8.0),
                clamp_u8(kachel[2] as f32 + (cell - 0.5) * 10.0 + (fleck - 0.5) * 8.0),
            ];
            let rgb = mix_rgb(fuge, mod_k, mask);
            let idx = i * 4;
            albedo[idx] = rgb[0];
            albedo[idx + 1] = rgb[1];
            albedo[idx + 2] = rgb[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 2.5, &rough, &metal)
}

fn baue_beton_texturen() -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.5f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let fbm = tile_fbm(u, v, 6, 4, 907);
            let wet = tile_fbm(u, v, 3, 3, 941);
            let nass = ((wet - 0.52) * 3.5).clamp(0.0, 1.0);
            let i = y * TEX_SIZE + x;
            height[i] = fbm * (1.0 - nass * 0.5);
            rough[i] = (0.62 - nass * 0.42).clamp(0.16, 0.72);

            let trocken = [76, 82, 90];
            let feucht = [42, 48, 54];
            let rgb = mix_rgb(trocken, feucht, nass * 0.65 + (1.0 - fbm) * 0.35);
            let idx = i * 4;
            albedo[idx] = rgb[0];
            albedo[idx + 1] = rgb[1];
            albedo[idx + 2] = rgb[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 1.8, &rough, &metal)
}

fn baue_stahl_texturen(basis: [u8; 3], metall_wert: f32, rough_basis: f32) -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![rough_basis; n];
    let metal = vec![metall_wert; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let schliff = tile_noise(u * 0.25, v * 8.0, 16, 1013);
            let pat = tile_fbm(u, v, 4, 3, 1031);
            let i = y * TEX_SIZE + x;
            height[i] = schliff * 0.7 + pat * 0.3;
            rough[i] = (rough_basis + (schliff - 0.5) * 0.14).clamp(0.14, 0.65);

            let delta = (schliff - 0.5) * 18.0 + (pat - 0.5) * 10.0;
            let idx = i * 4;
            albedo[idx] = clamp_u8(basis[0] as f32 + delta);
            albedo[idx + 1] = clamp_u8(basis[1] as f32 + delta);
            albedo[idx + 2] = clamp_u8(basis[2] as f32 + delta);
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 1.2, &rough, &metal)
}

fn baue_rinde_texturen() -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.90f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let furche = tile_fbm(u * 2.5, v * 0.4, 8, 4, 1103);
            let detail = tile_noise(u, v, 32, 1129);
            let h = furche * 0.75 + detail * 0.25;
            let i = y * TEX_SIZE + x;
            height[i] = h;
            rough[i] = 0.84 + (1.0 - h) * 0.12;

            let rgb = mix_rgb([64, 42, 26], [136, 92, 58], h);
            let idx = i * 4;
            albedo[idx] = rgb[0];
            albedo[idx + 1] = rgb[1];
            albedo[idx + 2] = rgb[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 3.2, &rough, &metal)
}

fn baue_laub_texturen(hell: [u8; 3], dunkel: [u8; 3]) -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let mut albedo = vec![0u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.78f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let blatt = tile_fbm(u, v, 10, 4, 1201);
            let fein = tile_noise(u, v, 36, 1237);
            let h = blatt * 0.65 + fein * 0.35;
            let i = y * TEX_SIZE + x;
            height[i] = h;
            rough[i] = 0.68 + (1.0 - h) * 0.22;

            let rgb = mix_rgb(dunkel, hell, h);
            let idx = i * 4;
            albedo[idx] = rgb[0];
            albedo[idx + 1] = rgb[1];
            albedo[idx + 2] = rgb[2];
            albedo[idx + 3] = 255;
        }
    }
    baue_textur_set(albedo, &height, 2.4, &rough, &metal)
}

fn baue_fell_texturen() -> TexturSet {
    let n = TEX_SIZE * TEX_SIZE;
    let albedo = vec![255u8; n * 4];
    let mut height = vec![0.0f32; n];
    let mut rough = vec![0.74f32; n];
    let metal = vec![0.0f32; n];

    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let u = x as f32 / TEX_SIZE as f32;
            let v = y as f32 / TEX_SIZE as f32;
            let strich = tile_noise(u * 2.0, v * 0.35, 32, 1307);
            let weich = tile_fbm(u, v, 8, 3, 1321);
            let i = y * TEX_SIZE + x;
            height[i] = strich * 0.7 + weich * 0.3;
            rough[i] = 0.64 + (1.0 - strich) * 0.24;
        }
    }
    baue_textur_set(albedo, &height, 1.5, &rough, &metal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pbr_texturen_groesse_und_normalen() {
        let pflaster = baue_pflaster_texturen();
        let bytes_per_img = TEX_SIZE * TEX_SIZE * 4;
        assert_eq!(pflaster.albedo.data.as_ref().unwrap().len(), bytes_per_img);
        assert_eq!(pflaster.normal.data.as_ref().unwrap().len(), bytes_per_img);
        assert_eq!(pflaster.mr.data.as_ref().unwrap().len(), bytes_per_img);

        let norm = pflaster.normal.data.as_ref().unwrap();
        // Normale Z-Komponente muss immer nach aussen (> 128) zeigen
        assert!(norm.chunks_exact(4).all(|px| px[2] > 128));
    }
}
