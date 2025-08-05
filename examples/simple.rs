use bevy::{
    core_pipeline::{
        prepass::{DepthPrepass, NormalPrepass},
        tonemapping::Tonemapping,
    },
    pbr::{
        ExtendedMaterial, NotShadowCaster,
        NotShadowReceiver,
    },
    prelude::*,
    render::{
        view::{ColorGrading, RenderLayers},
    },
};
use gen_04_pixels::{
    colors,
    pixelating_plugin::{
        PixelatedCamera,
        PixelatingPlugin,
    },
    rotators::{
        rotator_system, Rotate,
    },
    screenshots::screenshot_on_spacebar,
    PixelatedExtension,
};
use std::f32::consts::PI;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(PixelatingPlugin)
        .add_systems(
            Update,
            (
                rotator_system,
                screenshot_on_spacebar,
            ),
        )
        .add_systems(Startup, setup_camera)
        .add_systems(PostStartup, (setup_scene, setup_lights))
        .run();
}

fn setup_camera(
    mut commands: Commands,
) {
    // Create a camera that will render to the pixelated texture
    commands.spawn((
        Camera3d::default(),
        Camera {
            hdr: true,
            order: -1, // Render before main camera
            ..default()
        },
        Transform::from_translation(
            Vec3::new(0.0, 10.0, 15.0),
        )
        .looking_at(Vec3::new(0., 2., 0.), Vec3::Y),
        Tonemapping::TonyMcMapface,
        ColorGrading::default(),
        Projection::Orthographic(OrthographicProjection{
            scale: 0.1,
            near: -1000.0,
            far: 1000.0,
            viewport_origin: Vec2::new(0.5, 0.5),
            scaling_mode: bevy::render::camera::ScalingMode::FixedVertical { viewport_height: 10.0 },
            area: Rect {
                min: Vec2::new(-1.0, -1.0),
                max: Vec2::new(1.0, 1.0),
            },
        }),
        // depth prepass is required for pixelated.wgsl       
        DepthPrepass,
        // normal prepass is required for pixelated.wgsl
        NormalPrepass,
        // PixelatedCamera causes this camera to be used to generate the
        // pixelated scene
        PixelatedCamera,
        RenderLayers::layer(1), // Same layer as the pixelated objects
    ));
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut pixelated: ResMut<
        Assets<
            ExtendedMaterial<
                StandardMaterial,
                PixelatedExtension,
            >,
        >,
    >,
) {
    let pixelated_pass_layer = RenderLayers::layer(1);
    // Ground plane
    commands.spawn((
        Mesh3d(meshes.add(
            Plane3d::default().mesh().size(30., 30.)
        )),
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
        Transform::from_xyz(0.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_y(PI / 4.)),
        pixelated_pass_layer.clone(),
    ));
    
    // Rotating cube
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(Vec3::splat(3.0)))),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::RED,
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 5,
            },
        })),
        Transform::from_xyz(0.0, 2., 0.0),
        Rotate,
        pixelated_pass_layer.clone(),
    ));
    
    // Static cube
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(Vec3::splat(2.0)))),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::BLUE,
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 8,
            },
        })),
        Transform::from_xyz(6.0, 1., -5.0),
        pixelated_pass_layer.clone(),
    ));
}

fn setup_lights(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let pixelated_pass_layer = RenderLayers::layer(1);
    // Point lights
    for i in 0..3 {
        let transform = Transform::from_xyz(
            i as f32 * 10.0 - 10.0,
            4.0,
            0.,
        );
        let light_color = Color::hsl(120.0 * i as f32, 1.0, 0.5);
        
        commands
            .spawn((
                PointLight {
                    color: light_color,
                    shadows_enabled: true,
                    intensity: 500000.0,
                    ..default()
                },
                transform,
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.5))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: light_color,
                        unlit: true,
                        ..Default::default()
                    })),
                    Transform::default(),
                    NotShadowCaster,
                    NotShadowReceiver,
                    pixelated_pass_layer.clone(),
                ));
            });
    }

    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 100.0,
        affects_lightmapped_meshes: true,
    });
    
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.,
            shadows_enabled: true,
            ..default()
        },
        Transform {
            translation: Vec3::new(0.0, 20.0, 0.0),
            rotation: Quat::from_rotation_x(-PI / 4.)
                * Quat::from_rotation_z(-PI),
            ..default()
        },
    ));
}