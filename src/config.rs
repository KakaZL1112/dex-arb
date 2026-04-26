use std::env;

pub struct Config {
    pub ws_url: String,
    pub http_url: String,
}

impl Config {
    pub fn load() -> Self {
        dotenv::dotenv().ok();

        Self {
            ws_url: env::var("WS_URL_PUBLIC").unwrap(),
            http_url: env::var("HTTP_URL_PUBLIC").unwrap(),
        }
    }
}