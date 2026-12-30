use sqlx::PgPool;

pub async fn init(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS translations (
            id SERIAL PRIMARY KEY,
            locale_code VARCHAR(16) NOT NULL REFERENCES locales(code) ON DELETE CASCADE,
            namespace VARCHAR(32) NOT NULL,
            payload JSONB NOT NULL,
            updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (locale_code, namespace)
        );
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}