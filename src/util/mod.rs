use serde::Serialize;

#[derive(Serialize)]
pub struct R<T> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,
}

impl<T: Serialize> R<T> {
    pub fn ok(data: T) -> Self {
        R {
            code: 200,
            message: "success".to_string(),
            data: Some(data),
        }
    }
}

impl R<String> {
    pub fn error(message: String) -> Self {
        R {
            code: 500,
            message,
            data: None,
        }
    }
}