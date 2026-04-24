use fastembed::ImageEmbedding;
use qdrant_client::Qdrant;
use std::{
    fmt::{Debug, Display},
    path::Path,
    sync::{LazyLock, Mutex, OnceLock},
};
use tokio::task::spawn_blocking;

pub static COLLECTION_NAME: &str = "jasiljdlisa";
pub static QDRANT_CLENT: OnceLock<Qdrant> = OnceLock::new();
pub static MODEL: LazyLock<Mutex<ImageEmbedding>> = LazyLock::new(|| {
    let model = ImageEmbedding::try_new(Default::default()).unwrap();
    Mutex::new(model)
});

#[derive(Debug)]
pub enum EmbedError {
    LockPoisoned,
    EmbedFailed(String),
    JoinError,
}

impl Display for EmbedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmbedError::LockPoisoned => write!(f, "model lock poisoned"),
            EmbedError::EmbedFailed(e) => write!(f, "embedding failed: {}", e),
            EmbedError::JoinError => write!(f, "task join error"),
        }
    }
}

impl std::error::Error for EmbedError {}

pub fn init_qdrant_client() {
    let client = Qdrant::from_url("http://localhost:6334").build().unwrap();
    QDRANT_CLENT.get_or_init(|| client);
}

pub fn get_qdrant_client() -> &'static Qdrant {
    QDRANT_CLENT.get().unwrap()
}

pub async fn embed_image<S: AsRef<Path> + Send + Sync + 'static + Debug>(
    path: Vec<S>,
) -> Result<Vec<Vec<f32>>, EmbedError> {
    spawn_blocking(move || {
        let mut model = MODEL.lock().map_err(|_| EmbedError::LockPoisoned)?;
        model
            .embed(path, None)
            .map_err(|e| EmbedError::EmbedFailed(e.to_string()))
    })
    .await
    .map_err(|_| EmbedError::JoinError)?
}
