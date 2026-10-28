use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"
        CREATE TABLE jobs (
            id BIGSERIAL PRIMARY KEY,
            queue VARCHAR(255) NOT NULL,
            payload TEXT NOT NULL,
            attempts INTEGER NOT NULL DEFAULT 0,
            reserved_at BIGINT,
            available_at BIGINT NOT NULL,
            created_at BIGINT NOT NULL
        )
        "#,
    )
    .statement()
    .await?;

    tx.query("CREATE INDEX jobs_queue_index ON jobs (queue)").statement().await?;

    tx.query(
        r#"
        CREATE TABLE failed_jobs (
            id BIGSERIAL PRIMARY KEY,
            job_id VARCHAR(36) NOT NULL UNIQUE,
            connection VARCHAR(255) NOT NULL,
            queue VARCHAR(255) NOT NULL,
            payload TEXT NOT NULL,
            error TEXT NOT NULL,
            failed_at BIGINT NOT NULL
        )
        "#,
    )
    .statement()
    .await?;

    Ok(())
}
