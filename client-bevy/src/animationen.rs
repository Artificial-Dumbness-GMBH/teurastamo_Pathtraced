use bevy::prelude::*;

#[derive(Component)]
pub struct PflegerPatrouille {
    pub x_min: f32,
    pub x_max: f32,
    pub z: f32,
    pub tempo: f32,
    pub richtung: f32,
}

#[derive(Component)]
pub struct NpcAtmen {
    pub basis_y: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct NpcKopf {
    pub phase: f32,
    pub max_winkel: f32,
}

#[derive(Component)]
pub struct NpcGlied {
    pub seite: f32,
    pub ist_arm: bool,
    pub ist_patrouille: bool,
    pub basis_y: f32,
}

#[derive(Component)]
pub struct SchlachthausWarnleuchte;

#[derive(Component)]
pub struct SchlachthausWarnlicht;

#[derive(Component)]
pub struct DrehVentilator;

#[derive(Component)]
pub struct SchwingHaken {
    pub phase: f32,
}

#[derive(Component)]
pub struct UhrenZeiger {
    pub schnell: bool,
}

#[derive(Component)]
pub struct EkgPulsLed;

#[derive(Component)]
pub struct BrunnenWasser {
    pub basis_y: f32,
}

#[derive(Component)]
pub struct BaumKroneWind {
    pub basis_x: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct TierSchwanzMarker {
    pub phase: f32,
}

pub struct AnimationenPlugin;

impl Plugin for AnimationenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                patrouille_und_npcs,
                schlachthaus_und_technik,
                hof_natur_animationen,
            ),
        );
    }
}

fn patrouille_und_npcs(
    zeit: Res<Time>,
    mut patrouille_q: Query<(&mut PflegerPatrouille, &mut Transform), Without<NpcGlied>>,
    mut atmen_q: Query<
        (&NpcAtmen, &mut Transform),
        (Without<PflegerPatrouille>, Without<NpcGlied>, Without<NpcKopf>),
    >,
    mut kopf_q: Query<
        (&NpcKopf, &mut Transform),
        (Without<PflegerPatrouille>, Without<NpcGlied>, Without<NpcAtmen>),
    >,
    mut glied_q: Query<
        (&NpcGlied, &mut Transform),
        (Without<PflegerPatrouille>, Without<NpcAtmen>, Without<NpcKopf>),
    >,
) {
    let dt = zeit.delta_secs();
    let t = zeit.elapsed_secs();

    for (mut p, mut tf) in &mut patrouille_q {
        tf.translation.x += p.richtung * p.tempo * dt;
        tf.translation.z = p.z;
        if tf.translation.x >= p.x_max {
            tf.translation.x = p.x_max;
            p.richtung = -1.0;
        } else if tf.translation.x <= p.x_min {
            tf.translation.x = p.x_min;
            p.richtung = 1.0;
        }
        let ziel_yaw = if p.richtung >= 0.0 {
            std::f32::consts::FRAC_PI_2
        } else {
            -std::f32::consts::FRAC_PI_2
        };
        tf.rotation = Quat::from_rotation_y(ziel_yaw);
        tf.translation.y = (t * 7.2).sin().abs() * 0.028;
    }

    for (atmen, mut tf) in &mut atmen_q {
        tf.translation.y = atmen.basis_y + (t * 2.1 + atmen.phase).sin() * 0.012;
    }

    for (kopf, mut tf) in &mut kopf_q {
        let yaw = (t * 0.9 + kopf.phase).sin() * kopf.max_winkel;
        tf.rotation = Quat::from_rotation_y(yaw);
    }

    for (g, mut tf) in &mut glied_q {
        if g.ist_patrouille {
            let phase = (t * 4.4).sin() * g.seite;
            let amp = if g.ist_arm { 0.42 } else { 0.52 };
            tf.rotation = Quat::from_rotation_x(phase * amp);
        } else {
            let amp = if g.ist_arm { 0.06 } else { 0.0 };
            tf.rotation = Quat::from_rotation_x((t * 1.8 + g.seite).sin() * amp);
        }
        tf.translation.y = g.basis_y;
    }
}

fn schlachthaus_und_technik(
    zeit: Res<Time>,
    mut warn_q: Query<&mut Transform, (With<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<SchwingHaken>, Without<UhrenZeiger>)>,
    mut warnlicht_q: Query<&mut PointLight, (With<SchlachthausWarnlicht>, Without<EkgPulsLed>)>,
    mut vent_q: Query<&mut Transform, (With<DrehVentilator>, Without<SchlachthausWarnleuchte>, Without<SchwingHaken>, Without<UhrenZeiger>)>,
    mut haken_q: Query<(&SchwingHaken, &mut Transform), (Without<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<UhrenZeiger>)>,
    mut zeiger_q: Query<(&UhrenZeiger, &mut Transform), (Without<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<SchwingHaken>)>,
    mut ekg_q: Query<&mut Transform, (With<EkgPulsLed>, Without<SchlachthausWarnleuchte>, Without<DrehVentilator>, Without<SchwingHaken>, Without<UhrenZeiger>)>,
) {
    let dt = zeit.delta_secs();
    let t = zeit.elapsed_secs();

    for mut tf in &mut warn_q {
        tf.rotate_y(dt * 4.5);
    }

    let puls = (t * 5.0).sin() * 0.5 + 0.5;
    for mut light in &mut warnlicht_q {
        light.intensity = 1_800.0 + puls * 5_500.0;
    }

    for mut tf in &mut vent_q {
        tf.rotate_z(dt * 9.5);
    }

    for (h, mut tf) in &mut haken_q {
        let sway_z = (t * 1.35 + h.phase).sin() * 0.045;
        let sway_x = (t * 0.95 + h.phase * 1.7).cos() * 0.025;
        tf.rotation = Quat::from_euler(EulerRot::XYZ, sway_x, 0.0, sway_z);
    }

    for (z, mut tf) in &mut zeiger_q {
        let speed = if z.schnell { -0.45 } else { -0.05 };
        tf.rotation = Quat::from_rotation_z(t * speed);
    }

    let ekg_scale = 0.8 + ((t * 4.2).sin().max(0.0).powi(4)) * 0.65;
    for mut tf in &mut ekg_q {
        tf.scale = Vec3::splat(ekg_scale);
    }
}

fn hof_natur_animationen(
    zeit: Res<Time>,
    mut wasser_q: Query<(&BrunnenWasser, &mut Transform), (Without<BaumKroneWind>, Without<TierSchwanzMarker>)>,
    mut baum_q: Query<(&BaumKroneWind, &mut Transform), (Without<BrunnenWasser>, Without<TierSchwanzMarker>)>,
    mut schwanz_q: Query<(&TierSchwanzMarker, &mut Transform), (Without<BrunnenWasser>, Without<BaumKroneWind>)>,
) {
    let t = zeit.elapsed_secs();
    for (w, mut tf) in &mut wasser_q {
        tf.translation.y = w.basis_y + (t * 3.1).sin() * 0.015;
    }
    for (b, mut tf) in &mut baum_q {
        tf.translation.x = b.basis_x + (t * 1.2 + b.phase).sin() * 0.04;
    }
    for (s, mut tf) in &mut schwanz_q {
        let wedel = (t * 7.2 + s.phase).sin() * 0.35;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, wedel, 0.65, 0.0);
    }
}
