mod handler;
mod service;
mod source;
mod util;

use std::error::Error;

use faithea::{get, handlers, server::HttpServer, util::static_map};
use image_search_server::{COLLECTION_NAME, get_qdrant_client, init_qdrant_client};
use qdrant_client::qdrant::{CreateCollectionBuilder, Distance, VectorParamsBuilder};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    env_logger::init();
    init_qdrant_client();
    init_collection().await.unwrap();
    let _ = HttpServer::builder()
        .mount("/image", handler::image_handlers())
        .mount("/", handlers!(static_map2))
        .port(8080)
        .host("0.0.0.0")
        .build()
        .run()
        .await;
}

#[get("/static/**")]
async fn static_map2() {
    static_map(_req, "/Users/dadigua/Desktop/image_search_server/static").await
}

async fn init_collection() -> Result<(), Box<dyn Error>> {
    let qdrant_client = get_qdrant_client();
    if !qdrant_client.collection_exists(COLLECTION_NAME).await? {
        let create_request = CreateCollectionBuilder::new(COLLECTION_NAME)
            .vectors_config(VectorParamsBuilder::new(512, Distance::Cosine));
        qdrant_client.create_collection(create_request).await?;
    }
    Ok(())
}
