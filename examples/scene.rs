use bevy::{
    core_pipeline::{
        prepass::{DepthPrepass, NormalPrepass},
        tonemapping::Tonemapping,
    },
    pbr::{
        ExtendedMaterial, NotShadowCaster,
        NotShadowReceiver, OpaqueRendererMethod,
    },
    prelude::*,
    render::{view::{ColorGrading, ColorGradingGlobal, RenderLayers}, camera::ClearColorConfig},
};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};
use bevy::color::Lcha;
use gen_04_pixels::{
    colors,
    pixelating_plugin::{
        PixelatedCamera,
        PixelatedPassLayer, PixelatingPlugin,
    },
    rotators::{
        circle_rotator_system, rotator_system, Rotate, light_rotator_system,
    },
    screenshots::screenshot_on_spacebar,
    PixelatedExtension,
};
use std::f32::consts::{FRAC_PI_4, FRAC_PI_8, PI};

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins
                .set(ImagePlugin::default_nearest()),
            EguiPlugin::default(),
            WorldInspectorPlugin::new(),
        ))
        .add_plugins(PixelatingPlugin)
        .add_systems(
            PostStartup,
            (setup_camera, setup_scene),
        )
        .add_systems(
            Update,
            (
                circle_rotator_system,
                light_rotator_system,
                rotator_system,
                screenshot_on_spacebar,
            ),
        )
        .run();
}

fn setup_camera(
    mut commands: Commands,
) {
    commands.spawn((
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(colors::SKY),
            hdr: true,
            ..default()
        },
        Transform::from_translation(Vec3::new(0.0, 10.0, 15.0))
            .looking_at(Vec3::new(0., 4., 0.), Vec3::Y),
        Tonemapping::TonyMcMapface,
        ColorGrading {
            global: ColorGradingGlobal {
                post_saturation: 1.8,
                ..default()
            },
            ..default()
        },
        Projection::Orthographic(OrthographicProjection{
            scale: 0.1,
            ..OrthographicProjection::default_3d()
        }),
        // depth prepass is required for pixelated.wgsl       
        DepthPrepass,
        // normal prepass is required for pixelated.wgsl
        NormalPrepass,
        // PixelatedCamera causes this camera to be used to generate the
        // pixelated scene
        PixelatedCamera,
        // Disable MSAA for compatibility
        Msaa::Off,
    ));
}

// setup is just responsible for the scene setup
// all camera setup, etc is done by the plugin
fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut pixelated: ResMut<
        Assets<
            ExtendedMaterial<
                StandardMaterial,
                PixelatedExtension,
            >,
        >,
    >,
    asset_server: Res<AssetServer>,
    pixelated_pass_layer: Res<PixelatedPassLayer>,
) {
    // cubes
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        Transform::from_xyz(6.0, 4., -20.0),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::RED,
                // can be used in forward or deferred mode.
                opaque_render_method:
                    OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wgsl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 5,
            },
        })),
        Rotate,
        pixelated_pass_layer.0.clone(),
    ));
    commands.spawn((
        Mesh3d(meshes
            .add(Cuboid::new(2.0, 2.0, 2.0))),
        Transform::from_xyz(0.0, 0., 0.0),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::GREEN,
                // can be used in forward or deferred mode.
                opaque_render_method:
                    OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wgsl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 15,
            },
        })),
        Rotate,
        pixelated_pass_layer.0.clone(),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Torus::new(2., 4.))),
        Transform::from_xyz(0.0, 0., 0.0),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::GREEN,
                // can be used in forward or deferred mode.
                opaque_render_method:
                    OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wgsl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 15,
            },
        })),
        Rotate,
        pixelated_pass_layer.0.clone(),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(2., 4.))),
        Transform::from_xyz(-15.0, 2., 0.0),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::SAPPHIRE,
                // can be used in forward or deferred mode.
                opaque_render_method:
                    OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wgsl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                perceptual_roughness: 1.0,
                emissive: colors::SAPPHIRE.into(),
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 15,
            },
        })),
        // Rotate,
        pixelated_pass_layer.0.clone(),
    ));
    commands.spawn((
        Mesh3d(meshes
            .add(Cuboid::new(2.0, 2.0, 2.0))),
        Transform::from_xyz(5.0, 4., -5.0),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::RED,
                // can be used in forward or deferred mode.
                opaque_render_method:
                    OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wgsl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 15,
            },
        })),
        Rotate,
        pixelated_pass_layer.0.clone(),
    ));

    for i in 0..10 {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.0, 2.0, 2.0))),
            Transform::from_xyz(
                -8.0,
                2. * i as f32 + 0.5,
                -4.0,
            )
            .with_rotation(
                Quat::from_rotation_y(
                    i as f32 * FRAC_PI_8,
                ),
            ),
            MeshMaterial3d(pixelated.add(ExtendedMaterial {
                base: StandardMaterial {
                    base_color: colors::LAVENDER,
                    // can be used in forward or deferred mode.
                    opaque_render_method:
                        OpaqueRendererMethod::Auto,
                    // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                    // in forward mode, the output can also be modified after lighting is applied.
                    // see the fragment shader `extended_material.wgsl` for more info.
                    // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                    // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                    perceptual_roughness: 1.0,
                    ..Default::default()
                },
                extension: PixelatedExtension {
                    quantize_steps: 15,
                },
            })),
            // Rotate,
            pixelated_pass_layer.0.clone(),
        ));
    }
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.).mesh().uv(32, 18))),
        Transform::from_xyz(6.0, 4., 0.0),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::RED,
                // can be used in forward or deferred mode.
                opaque_render_method:
                    OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wgsl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 5,
            },
        })),
        Rotate,
        pixelated_pass_layer.0.clone(),
    ));

    commands.spawn((
        Mesh3d(meshes.add(
            Plane3d::default().mesh().size(30., 30.)
        )),
        Transform::from_xyz(0.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_y(
                FRAC_PI_4,
            )),
        MeshMaterial3d(pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                base_color: colors::BASE,
                // can be used in forward or deferred mode.
                opaque_render_method:
                    OpaqueRendererMethod::Auto,
                // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
                // in forward mode, the output can also be modified after lighting is applied.
                // see the fragment shader `extended_material.wgsl` for more info.
                // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
                // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
                perceptual_roughness: 1.0,
                ..Default::default()
            },
            extension: PixelatedExtension {
                quantize_steps: 15,
            },
        })),
        // material: materials.add(StandardMaterial {
        //     base_color: colors::FLAMINGO,
        //     // can be used in forward or deferred mode.
        //     opaque_render_method:
        //         OpaqueRendererMethod::Auto,
        //     // in deferred mode, only the PbrInput can be modified (uvs, color and other material properties),
        //     // in forward mode, the output can also be modified after lighting is applied.
        //     // see the fragment shader `extended_material.wgsl` for more info.
        //     // Note: to run in deferred mode, you must also add a `DeferredPrepass` component to the camera and either
        //     // change the above to `OpaqueRendererMethod::Deferred` or add the `DefaultOpaqueRendererMethod` resource.
        //     perceptual_roughness: 1.0,
        //     ..Default::default()
        // }),
        // ShadowR
        pixelated_pass_layer.0.clone(),
    ));

    let parallax_material =
        pixelated.add(ExtendedMaterial {
            base: StandardMaterial {
                perceptual_roughness: 0.4,
                base_color: colors::LAVENDER,
                // base_color_texture: Some(
                //     asset_server
                //         .load("parallax/cube_color.png"),
                // ),
                normal_map_texture: Some(
                    asset_server
                        .load("parallax/cube_normal.png"),
                ),
                // The depth map is a greyscale texture where black is the highest level and
                // white the lowest.
                depth_map: Some(
                    asset_server
                        .load("parallax/cube_depth.png"),
                ),
                parallax_depth_scale: 0.09,
                parallax_mapping_method:
                    ParallaxMappingMethod::Occlusion,
                max_parallax_layer_count: 5.0_f32.exp2(),
                ..default()
            },
            extension: PixelatedExtension {
                quantize_steps: 15,
            },
        });
    commands.spawn((
        Transform::from_xyz(0.0, 4.0, -10.0),
        Mesh3d(meshes.add(
            // NOTE: for normal maps and depth maps to work, the mesh
            // needs tangents generated.
            Cuboid::new(4.0, 4.0, 4.0),
        )),
        MeshMaterial3d(parallax_material.clone()),
        pixelated_pass_layer.0.clone(),
        Rotate,
    ));

    // Light
    // NOTE: Currently lights are shared between passes - see https://github.com/bevyengine/bevy/issues/3462
    for i in 0..10 {
        let transform = Transform::from_xyz(
            i as f32 * 10.0,
            4.0,
            (i as f32 * 3.) - 15.,
        );
        let light_color = Color::Lcha(Lcha {
            lightness: 1.,
            chroma: 1.,
            hue: 360. / 10. * i as f32,
            alpha: 1.,
        });
        commands
            .spawn((
                PointLight {
                    intensity: 35_000.0,  // Reduced from 1M lumens for mixed objects scene
                    range: 100.,
                    color: light_color,
                    shadows_enabled: true,
                    affects_lightmapped_mesh_diffuse: true,
                    ..default()
                },
                transform,
                RenderLayers::from_layers(&[0, 1]),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(meshes.add(
                        Sphere::new(0.5).mesh().uv(32, 18)
                    )),

                    MeshMaterial3d(materials.add(
                        StandardMaterial {
                            base_color: light_color,
                            unlit: true,
                            ..Default::default()
                        },
                    )),
                    NotShadowCaster,
                    NotShadowReceiver,
                    pixelated_pass_layer.0.clone(),
                ));
            });
    }

    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 0.2,
        affects_lightmapped_meshes: true,
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.,
            shadows_enabled: true,
            affects_lightmapped_mesh_diffuse: true,
            ..default()
        },
        Transform {
            translation: Vec3::new(0.0, 20.0, 0.0),
            rotation: Quat::from_rotation_x(-PI / 4.)
                + Quat::from_rotation_z(-PI),
            ..default()
        },
        // The default cascade config is designed to handle large scenes.
        // As this example has a much smaller world, we can tighten the shadow
        // bounds for better visual quality.
        // cascade_shadow_config: CascadeShadowConfigBuilder {
        //     first_cascade_far_bound: 4.0,
        //     maximum_distance: 1000.0,
        //     ..default()
        // }
        // .into(),
        RenderLayers::from_layers(&[0, 1]),
    ));
}
