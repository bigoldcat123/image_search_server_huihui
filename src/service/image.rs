use std::error::Error;

use image_search_server::{COLLECTION_NAME, embed_image, get_qdrant_client};
use qdrant_client::qdrant::{PointStruct, QueryPointsBuilder, UpsertPointsBuilder};
use uuid::Uuid;

pub async fn get_image() -> Result<String, String> {
    Ok("get image".to_string())
}

pub async fn post_image(files: Vec<String>) -> Result<i64, Box<dyn Error>> {
    let a = embed_image(files).await?;

    let query_request = QueryPointsBuilder::new(COLLECTION_NAME) // Collection name
        .query(a[0].clone()) // Query vector
        .limit(4) // Search limit, number of results to return
        .with_payload(true);
    let res = get_qdrant_client().query(query_request).await?;
    let a = res.result[0].payload.get("cal").ok_or("no cal found")?;
    Ok(a.clone().as_str().ok_or("conversion error")?.parse()?)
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
