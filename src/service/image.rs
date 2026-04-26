use std::error::Error;

use image_search_server::{COLLECTION_NAME, embed_image, get_qdrant_client};
use qdrant_client::qdrant::{DeletePointsBuilder, PointStruct, PointsIdsList, QueryPointsBuilder, ScrollPointsBuilder, UpsertPointsBuilder};
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize,Debug)]
pub struct SearchResult {
    pub cal: i64,
    pub food_name: String,
    pub description: String,
    pub image_url: String,
}

#[derive(Serialize)]
pub struct Payload {
    pub cal: i64,
    pub food_name: String,
    pub description: String,
    pub image_url: String,
}
#[derive(Serialize)]
pub struct PayloadWithId {
    pub id:String,
    pub cal: i64,
    pub food_name: String,
    pub description: String,
    pub image_url: String,
}

#[derive(Serialize)]
pub struct PagingResponse {
    pub page: i64,
    pub total_pages: i64,
    pub data: Vec<PayloadWithId>,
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

pub async fn list_images(page: i64, page_size: i64) -> Result<PagingResponse, Box<dyn Error>> {
    let offset = (page - 1) * page_size;
    let scroll_request = ScrollPointsBuilder::new(COLLECTION_NAME)
        .limit(page_size as u32)
        .offset(offset as u64)
        .with_payload(true)
        .build();
    let res = get_qdrant_client().scroll(scroll_request).await?;

    let total = res.result.len() as i64;
    let total_pages = if total == 0 { 1 } else { (total + page_size - 1) / page_size };

    let data: Vec<PayloadWithId> = res.result.iter().map(|p| {
        println!("{}",format!("{:?}",p.id.as_ref().unwrap()));
        let payload = &p.payload;
        let mut s = vec![];
        p.id.as_ref().unwrap().point_id_options.as_ref().unwrap().encode(&mut s);
        PayloadWithId {
            cal: payload.get("cal").and_then(|v| v.as_str()).map(|s| s.parse().unwrap_or(0)).unwrap_or(0),
            food_name: payload.get("food_name").and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_default(),
            description: payload.get("description").and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_default(),
            image_url: payload.get("image_url").and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_default(),
            id:String::from_utf8(s[2..].to_vec()).unwrap()
        }
    }).collect();

    Ok(PagingResponse { page, total_pages, data })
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

pub async fn delete_image(point_id: String) -> Result<(), Box<dyn Error>> {
    let d = DeletePointsBuilder::new(COLLECTION_NAME).points(PointsIdsList {
        ids:vec![point_id.into()]
    });
    get_qdrant_client().delete_points(d).await?;
    Ok(())
}
