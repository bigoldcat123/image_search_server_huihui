use faithea::handlers;

pub mod image;

pub fn image_handlers() -> Vec<faithea::server::HandlerModifier> {
    handlers!(image::get_image, image::search_image, image::insert_image, image::list_images, image::delete_image)
}
