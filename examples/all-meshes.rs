use bevy::{
    pbr::ExtendedMaterial,
    prelude::*,
    render::{render_resource::{
        Extent3d, TextureDimension, TextureFormat,
    }, view::ColorGrading}, 
    core_pipeline::{
        prepass::{DepthPrepass, NormalPrepass},
        tonemapping::Tonemapping,
    },
};
use bevy_inspector_egui::quick::WorldInspectorPlugin;
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use gen_04_pixels::{
    colors,
    pixelating_plugin::{
        PixelatedCamera, PixelatedPassLayer,
        PixelatingPlugin,
    },
    rotators::{
        circle_rotator_system, rotator_system, light_rotator_system,
    },
    screenshots::screenshot_on_spacebar,
    PixelatedExtension,
};
use std::f32::consts::PI;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins
            .set(ImagePlugin::default_nearest()))
        .add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::new())
        .add_plugins(PixelatingPlugin)
        .add_systems(PostStartup, setup)
        .add_systems(
            Update,
            (
                circle_rotator_system,
                light_rotator_system,
                rotator_system,
                screenshot_on_spacebar,
                rotate,
            ),
        )
        // Msaa is no longer a resource in Bevy 0.16
        .run();
}

#[derive(Component)]
struct Shape;

const X_EXTENT: f32 = 14.5;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    // mut materials: ResMut<Assets<StandardMaterial>>,
    pixelated_pass_layer: Res<PixelatedPassLayer>,
    mut pixelated: ResMut<
        Assets<
            ExtendedMaterial<
                StandardMaterial,
                PixelatedExtension,
            >,
        >,
    >,
) {
    // let debug_material = materials.add(StandardMaterial {
    //     base_color_texture: Some(
    //         images.add(uv_debug_texture()),
    //     ),
    //     ..default()
    // });

    let debug_material = pixelated.add(ExtendedMaterial {
        base: StandardMaterial {
            // base_color: colors::RED,
            base_color_texture: Some(
                images.add(uv_debug_texture()),
            ),
            perceptual_roughness: 1.0,
            ..Default::default()
        },
        extension: PixelatedExtension {
            quantize_steps: 5,
        },
    });
    let shapes = [
        meshes.add(Cuboid::from_size(Vec3::splat(1.0))),
        meshes.add(Cuboid::from_size(Vec3::new(1.0, 2.0, 1.0))),
        meshes.add(Capsule3d::new(0.5, 2.0)),
        meshes.add(Torus::new(0.75, 0.25)),
        meshes.add(Cylinder::new(0.5, 1.0)),
        meshes.add(Sphere::new(0.5).mesh().ico(5).unwrap()),
        meshes.add(Sphere::new(0.5).mesh().uv(32, 18)),
    ];

    let num_shapes = shapes.len();

    for (i, shape) in shapes.into_iter().enumerate() {
        commands.spawn((
            Mesh3d(shape),
            MeshMaterial3d(debug_material.clone()),
            Transform::from_xyz(
                -X_EXTENT / 2.
                    + i as f32
                        / (num_shapes - 1) as f32
                        * X_EXTENT,
                2.0,
                0.0,
            )
            .with_rotation(
                Quat::from_rotation_x(-PI / 4.),
            ),
            Shape,
            pixelated_pass_layer.0.clone()
        ));
    }

    commands.spawn((
        PointLight {
            intensity: 4500000.0,  // Updated for Bevy 0.16 intensity scale
            range: 100.,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(8.0, 16.0, 8.0),
    ));

    // ground plane
    commands.spawn((
        Mesh3d(meshes
            .add(Plane3d::default().mesh().size(50.0, 50.0))),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::BASE,
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 15,
            },
        })),
        Transform::default(),
        pixelated_pass_layer.0.clone()
    ));

    // The plugin automatically creates a main display camera
    // We only need to create a camera for rendering TO the pixelated texture
    // The plugin's configure_pixelated_camera function will automatically:
    // - Set camera.order = -1
    // - Set camera.target to render to pixelated texture
    // - Add the correct render layer
    commands.spawn((
        Camera3d::default(),
        Camera::default(),
        // HDR is now a separate component in Bevy 0.16
        Hdr,
        Transform::from_xyz(0.0, 6., 12.0)
            .looking_at(Vec3::new(0., 1., 0.), Vec3::Y),
        Tonemapping::TonyMcMapface,
        ColorGrading::default(),
        // depth prepass is required for pixelated.wgsl       
        DepthPrepass,
        // normal prepass is required for pixelated.wgsl
        NormalPrepass,
        // PixelatedCamera causes this camera to render to the pixelated texture
        PixelatedCamera,
    ));
}

fn rotate(
    mut query: Query<&mut Transform, With<Shape>>,
    time: Res<Time>,
) {
    for mut transform in &mut query {
        transform.rotate_y(time.delta_secs() / 2.);
    }
}

/// Creates a colorful test pattern
fn uv_debug_texture() -> Image {
    const TEXTURE_SIZE: usize = 8;

    let mut palette: [u8; 32] = [
        255, 102, 159, 255, 255, 159, 102, 255, 236, 255,
        102, 255, 121, 255, 102, 255, 102, 255, 198, 255,
        102, 198, 255, 255, 121, 102, 255, 255, 236, 102,
        255, 255,
    ];

    let mut texture_data =
        [0; TEXTURE_SIZE * TEXTURE_SIZE * 4];
    for y in 0..TEXTURE_SIZE {
        let offset = TEXTURE_SIZE * y * 4;
        texture_data[offset..(offset + TEXTURE_SIZE * 4)]
            .copy_from_slice(&palette);
        palette.rotate_right(4);
    }

    Image::new(
        Extent3d {
            width: TEXTURE_SIZE as u32,
            height: TEXTURE_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        texture_data.to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        bevy::render::render_asset::RenderAssetUsages::RENDER_WORLD,
    )
}

