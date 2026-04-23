mod handler;
mod service;
mod source;
mod util;

use faithea::server::HttpServer;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    env_logger::init();
    let _ = HttpServer::builder()
        .mount("/image", handler::image_handlers())
        .port(8080)
        .build()
        .run()
        .await;
}
