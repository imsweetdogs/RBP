mod locales;
mod translations;

use sqlx::PgPool;

pub async fn init(pool: &PgPool) {
    locales::init(pool)
        .await
        .expect("Failed to initialize locales table");

    translations::init(pool)
        .await
        .expect("Failed to initialize translations table");
}