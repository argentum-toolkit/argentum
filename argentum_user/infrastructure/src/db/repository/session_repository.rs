use crate::db::UserSqlxPostgresAdapter;
use crate::db::dto::SessionDto;
use argentum_db_infrastructure::adapter::DbAdapterError;
use argentum_log_business::LoggerTrait;
use argentum_standard_infrastructure::data_type::unique_id::UniqueId;
use argentum_user_business::entity::session::Session;
use argentum_user_business::repository::session_repository::{
    SessionRepositoryError, SessionRepositoryTrait,
};
use jiff_sqlx::ToSqlx;

use std::sync::Arc;
use uuid::Uuid;

use async_trait::async_trait;

const TABLE_NAME: &str = "ag_user_session";

pub struct SessionRepository<L>
where
    L: LoggerTrait,
{
    adapter: Arc<UserSqlxPostgresAdapter<L>>,
}

impl<L> SessionRepository<L>
where
    L: LoggerTrait,
{
    pub fn new(adapter: Arc<UserSqlxPostgresAdapter<L>>) -> Self {
        Self { adapter }
    }
}

#[async_trait]
impl<L> SessionRepositoryTrait for SessionRepository<L>
where
    L: LoggerTrait,
{
    type Id = UniqueId;

    async fn find_by_token(
        &self,
        token: &str,
    ) -> Result<Option<Session<Self::Id>>, SessionRepositoryError> {
        let sql = format!(
            "SELECT id, user_id, created_at, expires_at, token FROM {TABLE_NAME} WHERE token = $1 LIMIT 1"
        );
        let query = sqlx::query_as(sqlx::AssertSqlSafe(sql)).bind(token);

        let result: Result<Option<SessionDto>, DbAdapterError> =
            self.adapter.fetch_one(query).await;

        match result {
            Ok(Some(dto)) => Ok(Some(Session::<Self::Id> {
                id: dto.id.into(),
                user_id: dto.user_id.into(),
                created_at: dto.created_at.to_jiff(),
                token: dto.token,
                expires_at: dto.expires_at.to_jiff(),
            })),

            Ok(None) => Ok(None),
            Err(e) => Err(SessionRepositoryError::Other(Some(Arc::new(e)))),
        }
    }

    async fn save(&self, session: &Session<Self::Id>) -> Result<(), SessionRepositoryError> {
        let session_id: Uuid = session.id.into();
        let user_id: Uuid = session.user_id.into();

        let sql = format!(
            "INSERT INTO {TABLE_NAME} (id, user_id, created_at, token, expires_at) VALUES ($1, $2, $3, $4, $5)"
        );
        let query = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(session_id)
            .bind(user_id)
            .bind(session.created_at.to_sqlx())
            .bind(session.token.clone())
            .bind(session.expires_at.to_sqlx());

        let result = self.adapter.exec(query).await;

        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(SessionRepositoryError::Save(Some(Arc::new(e)))),
        }
    }

    async fn delete_users_sessions(&self, user_id: Self::Id) -> Result<(), SessionRepositoryError> {
        let id: Uuid = user_id.into();
        let sql = format!("DELETE FROM {TABLE_NAME} WHERE user_id = $1");

        let query = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(id);

        let result = self.adapter.exec(query).await;

        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(SessionRepositoryError::Delete(Some(Arc::new(e)))),
        }
    }

    async fn delete_by_token(&self, token: &str) -> Result<(), SessionRepositoryError> {
        let sql = format!("DELETE FROM {TABLE_NAME} WHERE token = $1");

        let query = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(token);

        let result = self.adapter.exec(query).await;

        match result {
            Ok(_) => Ok(()),
            Err(e) => Err(SessionRepositoryError::Delete(Some(Arc::new(e)))),
        }
    }
}
