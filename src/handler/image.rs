use crate::service::image;
use crate::util::R;
use faithea::{get, post, data::Json};

#[get("/")]
async fn get_image() {
    match image::get_image().await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e)),
    }
}

#[post("/")]
async fn post_image() {
    match image::post_image().await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e)),
    }
}
