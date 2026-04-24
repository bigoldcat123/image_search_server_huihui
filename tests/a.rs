use image_search_server::embed_image;

#[tokio::test]
async fn feature() {
    let res = embed_image(vec!["huihui"]).await[0].len();
    println!("len -> {res}")
}
