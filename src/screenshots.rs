use bevy::{
    prelude::*,
    render::{
        camera::RenderTarget,
        view::window::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::{PrimaryWindow, WindowRef},
};

pub fn screenshot_on_spacebar(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    main_window: Query<Entity, With<PrimaryWindow>>,
    mut counter: Local<u32>,
) {
    if input.just_pressed(KeyCode::Space) {
        let Ok(window_entity) = main_window.single() else { return; };
        
        let counter_value = *counter;
        *counter += 1;
        
        // Spawn a new entity with Screenshot component and observer
        commands.spawn(
            Screenshot(RenderTarget::Window(WindowRef::Entity(window_entity)))
        ).observe(
            move |trigger: Trigger<ScreenshotCaptured>| {
                let image = &trigger.event().0;
                let path = format!("./screenshot-{}.png", counter_value);
                
                // Save the image
                if let Ok(dyn_image) = image.clone().try_into_dynamic() {
                    if let Err(e) = dyn_image.save(&path) {
                        error!("Failed to save screenshot: {}", e);
                    } else {
                        info!("Screenshot saved to {}", path);
                    }
                }
            }
        );
    }
}