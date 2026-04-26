use crate::util::R;
use crate::{service::image, util::{copy_file_to_static, delete_file}};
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

#[get("/list/{page}/{page_size}")]
async fn list_images(page: i64, page_size: i64) {
    match image::list_images(page, page_size).await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e.to_string())),
    }
}
#[derive(Debug, MultipartData)]
struct ImageInfoData {
    image: MultiPartFile,
    cal: i32,
    food_name: String,
    description: String,
}
#[post("/insert")]
async fn insert_image(form_data: Multipart<ImageInfoData>) {
    let file_name = form_data
        .image
        .file_name
        .as_ref()
        .cloned()
        .unwrap_or("default".into());
    let file = copy_file_to_static(&form_data.image.temp_path, &file_name)
        .await
        .unwrap();
    let image_url = format!("http://mbp.local:8080/{}", file);
    let cal = form_data.cal;
    let food_name = form_data.food_name.clone();
    let description = form_data.description.clone();
    match image::insert_image(file, cal, food_name, description, image_url).await {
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
    let res = image::post_image(vec![file.clone()]).await.map_err(|e| e.to_string());
    println!("{res:?}");
    let _ = delete_file(&file).await;
    match res {
        Ok(r) => Json(R::ok(r)),
        Err(e) => Json(R::error(e)),
    }
}

#[post("/delete/{point_id}")]
async fn delete_image(point_id: String) {
    match image::delete_image(point_id).await {
        Ok(res) => Json(R::ok(res)),
        Err(e) => Json(R::error(e.to_string())),
    }
}
