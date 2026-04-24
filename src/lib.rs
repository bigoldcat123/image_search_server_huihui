use fastembed::ImageEmbedding;
use qdrant_client::Qdrant;
use std::{
    fmt::Debug, path::Path, sync::{LazyLock, Mutex, OnceLock}
};
use tokio::task::spawn_blocking;
pub static COLLECTION_NAME:&str = "jasiljdlisa";
pub static QDRANT_CLENT: OnceLock<Qdrant> = OnceLock::new();
pub static MODEL: LazyLock<Mutex<ImageEmbedding>> = LazyLock::new(|| {
    let model = ImageEmbedding::try_new(Default::default()).unwrap();
    Mutex::new(model)
});

pub fn init_qdrant_client() {
    let client = Qdrant::from_url("http://localhost:6334").build().unwrap();
    QDRANT_CLENT.get_or_init(|| client);
}

pub fn get_qdrant_client() -> &'static Qdrant {
    QDRANT_CLENT.get().unwrap()
}
pub  async fn embed_image<S: AsRef<Path> + Send + Sync + 'static + Debug>(path: Vec<S>) -> Vec<Vec<f32>> {
    println!("{:?}",path);
    spawn_blocking(|| MODEL.lock().unwrap().embed(path, None).unwrap())
        .await
        .unwrap()
}
