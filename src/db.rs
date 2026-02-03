use sqlx::{PgPool, Row};

/// Seeds an admin user if none exist. Safe to run on every startup.
pub async fn seed_admin(pool: &PgPool) -> anyhow::Result<()> {
    let row = sqlx::query("SELECT EXISTS(SELECT 1 FROM admins LIMIT 1) as exists")
        .fetch_one(pool)
        .await?;
    let exists: bool = row.get("exists");

    if !exists {
        sqlx::query(
            r#"
            INSERT INTO admins (email, name, created_at)
            VALUES ($1, $2, NOW())
            "#,
        )
        .bind("admin@example.com")
        .bind("Admin User")
        .execute(pool)
        .await?;
        tracing::info!("Admin seeder: created default admin (admin@example.com)");
    }

    Ok(())
}
