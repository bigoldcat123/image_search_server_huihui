use crate::service::image;
use crate::util::R;
use faithea::{
    MultipartData,
    data::{
        Json,
        inbound::multipart::{MultiPartFile, Multipart},
    },
    get, post,
};

#[get("/")]
async fn get_image() {
    match image::get_image().await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e)),
    }
}
#[derive(Debug, MultipartData)]
struct ImageInfoData {
    image: MultiPartFile,
    cal:i32
}
#[post("/insert")]
async fn insert_image(form_data: Multipart<ImageInfoData>) {
    let file = form_data.image.temp_path.clone();
    let cal = form_data.cal;
    match image::insert_image(file, cal).await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e.to_string())),
    }
}

#[derive(Debug, MultipartData)]
struct ImageData {
    images: Vec<MultiPartFile>,
}

#[post("/")]
async fn post_image(form_data: Multipart<ImageData>) {
    let files = form_data
        .images
        .iter()
        .map(|x| x.temp_path.clone())
        .collect::<Vec<String>>();
    match image::post_image(files).await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e.to_string())),
    }
}
