mod default;

use serde::Deserialize;
use std::net::IpAddr;

#[derive(Deserialize, Debug)]
pub struct Config {
    pub database_url: String,

    #[serde(default = "default::host")]
    pub host: IpAddr,

    #[serde(default = "default::port")]
    pub port: u16,
}

impl Config {
    pub fn load() -> Self {
        dotenvy::dotenv().ok();

        let cfg: Self = envy::from_env()
            .expect("Failed to load config from environment");

        cfg.validate();
        cfg
    }

    fn validate(&self) {
        assert!(!self.database_url.trim().is_empty());
        assert!(self.port > 0, "PORT must be greater than 0");
    }
}