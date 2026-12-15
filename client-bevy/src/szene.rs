use bevy::{mesh::MeshBuilder, prelude::*};

pub const ANZAHL_ZWINGER: usize = 8;
pub const ZWINGER_ABSTAND: f32 = 3.4;

pub struct SzenePlugin;

impl Plugin for SzenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, szene_aufbauen);
    }
}

pub fn zwinger_x(platz: usize) -> f32 {
    (platz as f32 - (ANZAHL_ZWINGER - 1) as f32 / 2.0) * ZWINGER_ABSTAND
}

fn szene_aufbauen(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materialien: ResMut<Assets<StandardMaterial>>,
) {
    let gras_a = materialien.add(Color::srgb_u8(106, 172, 92));
    let gras_b = materialien.add(Color::srgb_u8(96, 160, 84));
    let wand = materialien.add(Color::srgb_u8(222, 202, 168));
    let dach = materialien.add(Color::srgb_u8(196, 74, 62));
    let tuer = materialien.add(Color::srgb_u8(82, 56, 42));
    let weg = materialien.add(Color::srgb_u8(203, 193, 170));
    let holz = materialien.add(Color::srgb_u8(110, 78, 52));
    let blaetter_a = materialien.add(Color::srgb_u8(58, 122, 66));
    let blaetter_b = materialien.add(Color::srgb_u8(70, 138, 74));
    let zaun = materialien.add(Color::srgb_u8(245, 245, 240));

    let boden_mesh = meshes.add(Cuboid::new(5.0, 0.1, 5.0));
    for gx in 0..16 {
        for gz in 0..16 {
            let x = (gx as f32 - 7.5) * 5.0;
            let z = (gz as f32 - 7.5) * 5.0;
            let material = if (gx + gz) % 2 == 0 {
                gras_a.clone()
            } else {
                gras_b.clone()
            };
            commands.spawn((
                Mesh3d(boden_mesh.clone()),
                MeshMaterial3d(material),
                Transform::from_xyz(x, -0.05, z),
            ));
        }
    }

    let haus_mesh = meshes.add(Cuboid::new(2.6, 2.0, 2.6));
    let dach_mesh = meshes.add(
        bevy::prelude::Cone::new(2.192, 1.1)
            .mesh()
            .resolution(4)
            .build(),
    );
    let tuer_mesh = meshes.add(Cuboid::new(0.95, 1.3, 0.06));
    let weg_mesh = meshes.add(Cuboid::new(2.9, 0.04, 2.6));

    for platz in 0..ANZAHL_ZWINGER {
        let x = zwinger_x(platz);
        commands.spawn((
            Name::new(format!("Zwinger {}", platz)),
            Mesh3d(haus_mesh.clone()),
            MeshMaterial3d(wand.clone()),
            Transform::from_xyz(x, 1.0, 0.0),
        ));
        commands.spawn((
            Mesh3d(dach_mesh.clone()),
            MeshMaterial3d(dach.clone()),
            Transform::from_xyz(x, 2.55, 0.0)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
        commands.spawn((
            Mesh3d(tuer_mesh.clone()),
            MeshMaterial3d(tuer.clone()),
            Transform::from_xyz(x, 0.65, 1.32),
        ));
        commands.spawn((
            Mesh3d(weg_mesh.clone()),
            MeshMaterial3d(weg.clone()),
            Transform::from_xyz(x, 0.02, 2.6),
        ));
    }

    let stamm_mesh = meshes.add(Cuboid::new(0.5, 2.0, 0.5));
    let krone_unten_mesh = meshes.add(
        bevy::prelude::Cone::new(1.63, 1.7)
            .mesh()
            .resolution(4)
            .build(),
    );
    let krone_oben_mesh = meshes.add(
        bevy::prelude::Cone::new(1.13, 1.5)
            .mesh()
            .resolution(4)
            .build(),
    );
    let baeume = [
        (-13.0, -6.0),
        (-11.0, 5.0),
        (13.0, -7.0),
        (15.0, 3.0),
        (-15.0, 9.0),
        (16.0, 9.0),
    ];
    for (x, z) in baeume {
        commands.spawn((
            Mesh3d(stamm_mesh.clone()),
            MeshMaterial3d(holz.clone()),
            Transform::from_xyz(x, 1.0, z),
        ));
        commands.spawn((
            Mesh3d(krone_unten_mesh.clone()),
            MeshMaterial3d(blaetter_a.clone()),
            Transform::from_xyz(x, 2.85, z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
        commands.spawn((
            Mesh3d(krone_oben_mesh.clone()),
            MeshMaterial3d(blaetter_b.clone()),
            Transform::from_xyz(x, 3.95, z)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)),
        ));
    }

    let pfosten_mesh = meshes.add(Cuboid::new(0.18, 1.2, 0.18));
    for i in 0..=10 {
        commands.spawn((
            Mesh3d(pfosten_mesh.clone()),
            MeshMaterial3d(zaun.clone()),
            Transform::from_xyz((i - 5) as f32 * 3.0, 0.6, -11.0),
        ));
    }
    let querbalken_mesh = meshes.add(Cuboid::new(30.0, 0.12, 0.08));
    for y in [0.5, 1.0] {
        commands.spawn((
            Mesh3d(querbalken_mesh.clone()),
            MeshMaterial3d(zaun.clone()),
            Transform::from_xyz(0.0, y, -11.0),
        ));
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 15_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(8.0, 12.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
