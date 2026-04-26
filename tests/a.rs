use image_search_server::{COLLECTION_NAME, embed_image, get_qdrant_client, init_qdrant_client};

#[tokio::test]
async fn feature() {
    let res = embed_image(vec!["huihui.jpg"]).await.unwrap()[0].len();
    println!("len -> {res}")
}


#[tokio::test]
async fn feature2() {
    init_qdrant_client();
    let res = get_qdrant_client().collection_info("jjj").await.unwrap();
    println!("{:#?}",res.result.unwrap().points_count());
}
