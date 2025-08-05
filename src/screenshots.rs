use bevy::{
    prelude::*,
    render::view::screenshot::{save_to_disk, Screenshot},
};

pub fn screenshot_on_spacebar(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    mut counter: Local<u32>,
    // first_pass_image: Res<FirstPassImage>,
    // images: Res<Assets<Image>>,
) {
    if input.just_pressed(KeyCode::Space) {
        let path = format!("./screenshot-{}.png", *counter);
        *counter += 1;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));

        // dbg!(images.iter().count());
        // for (i, (id, image)) in images.iter().enumerate() {
        //     let path = format!(
        //         "./screenshot-all-{}-{i}.png",
        //         *counter
        //     );
        //     match image.texture_descriptor.format {
        //         TextureFormat::R8Unorm
        //         | TextureFormat::Rg8Unorm
        //         | TextureFormat::Rgba8UnormSrgb
        //         | TextureFormat::Bgra8UnormSrgb => {
        //             dbg!(id);
        //             // let i =
        //             // images.get(&first_pass_image.0).unwrap();
        //             // println!("{:?}", &i.data);
        //             dbg!(image.size());
        //             let dyn_image = image
        //                 .clone()
        //                 .try_into_dynamic()
        //                 .unwrap();
        //             // dbg!(dyn_image.as_bytes());
        //             dyn_image.save(path).unwrap();
        //         }
        //         _ => {}
        //     }
        // }
    }
}
