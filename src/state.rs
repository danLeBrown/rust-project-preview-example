use redis::Client;
use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub redis: Client,
}

impl AppState {
    pub async fn from_env() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL")
            .expect("DATABASE_URL must be set");
        let redis_url = std::env::var("REDIS_URL")
            .expect("REDIS_URL must be set");

        let db = PgPool::connect(&database_url).await?;
        let redis = Client::open(redis_url)?;

        Ok(Self { db, redis })
    }

    pub async fn run_migrations_and_seed(&self) -> anyhow::Result<()> {
        sqlx::migrate!("./migrations").run(&self.db).await?;
        crate::db::seed_admin(&self.db).await?;
        Ok(())
    }
}
