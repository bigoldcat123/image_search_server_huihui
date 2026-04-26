use crate::util::R;
use crate::{service::image, util::copy_file_to_static};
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
    cal: i32,
}
#[post("/insert")]
async fn insert_image(form_data: Multipart<ImageInfoData>) {
    let file = copy_file_to_static(
        &form_data.image.temp_path,
        &form_data
            .image
            .file_name
            .as_ref()
            .cloned()
            .unwrap_or("default".into()),
    )
    .await
    .unwrap();
    let cal = form_data.cal;
    match image::insert_image(file, cal).await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e.to_string())),
    }
}

#[derive(Debug, MultipartData)]
struct ImageData {
    image: MultiPartFile,
}

#[post("/")]
async fn search_image(form_data: Multipart<ImageData>) {
    let file = copy_file_to_static(
        &form_data.image.temp_path,
        &form_data
            .image
            .file_name
            .as_ref()
            .cloned()
            .unwrap_or("default".into()),
    )
    .await
    .unwrap();
    match image::post_image(vec![file]).await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e.to_string())),
    }
}
