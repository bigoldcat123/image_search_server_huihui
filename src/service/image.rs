use std::error::Error;

use image_search_server::{COLLECTION_NAME, embed_image, get_qdrant_client};
use qdrant_client::qdrant::{PointStruct, QueryPointsBuilder, UpsertPointsBuilder};
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize,Debug)]
pub struct SearchResult {
    pub cal: i64,
    pub food_name: String,
    pub description: String,
    pub image_url: String,
}

pub async fn get_image() -> Result<String, String> {
    Ok("get image".to_string())
}

pub async fn post_image(files: Vec<String>) -> Result<SearchResult, Box<dyn Error>> {
    let a = embed_image(files).await?;

    let query_request = QueryPointsBuilder::new(COLLECTION_NAME)
        .query(a[0].clone())
        .limit(4)
        .with_payload(true);
    let res = get_qdrant_client().query(query_request).await?;
    let payload = &res.result[0].payload;



    let cal = payload.get("cal").ok_or("no cal found")?
        .as_str().ok_or("conversion error")?.parse()?;
    let food_name = payload.get("food_name").ok_or("no food_name found")?
        .as_str().ok_or("conversion error")?.to_string();
    let description = payload.get("description").ok_or("no description found")?
        .as_str().ok_or("conversion error")?.to_string();
    let image_url = payload.get("image_url").ok_or("no image_url found")?
        .as_str().ok_or("conversion error")?.to_string();

    Ok(SearchResult { cal, food_name, description, image_url })
}

pub(crate) async fn insert_image(file: String, cal: i32, food_name: String, description: String, image_url: String) -> Result<(), Box<dyn Error>> {
    let e = embed_image(vec![file]).await?;
    let point = UpsertPointsBuilder::new(
        COLLECTION_NAME,
        vec![PointStruct::new(
            Uuid::new_v4().to_string(),
            e[0].clone(),
            [
                ("cal", cal.to_string().into()),
                ("food_name", food_name.into()),
                ("description", description.into()),
                ("image_url", image_url.into()),
            ],
        )],
    )
    .wait(true);
    get_qdrant_client().upsert_points(point).await?;
    Ok(())
}
