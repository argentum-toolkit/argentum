use argentum_standard_business::data_type::id::Id;
use argentum_user_business::repository::session_repository::{
    SessionRepositoryError, SessionRepositoryTrait,
};
use std::sync::Arc;

pub struct MemberLogsOutUc<I>
where
    I: Id,
{
    session_repository: Arc<dyn SessionRepositoryTrait<Id = I>>,
}

impl<I> MemberLogsOutUc<I>
where
    I: Id,
{
    pub fn new(session_repository: Arc<dyn SessionRepositoryTrait<Id = I>>) -> Self {
        Self { session_repository }
    }

    pub async fn execute(&self, token: &str) -> Result<(), SessionRepositoryError> {
        self.session_repository.delete_by_token(token).await
    }
}

#[cfg(test)]
mod tests {
    use super::MemberLogsOutUc;
    use argentum_standard_business::data_type::id::{IdFactory, UIntId};
    use argentum_standard_business::mock::data_type::id_factory::IdFactoryMock;
    use argentum_user_business::entity::session::Session;
    use argentum_user_business::mock::repository::session_repository_mock::SessionRepositoryMock;
    use argentum_user_business::repository::session_repository::SessionRepositoryTrait;
    use std::error::Error;
    use std::sync::Arc;

    #[tokio::test]
    async fn logs_out_deletes_session_by_token() -> Result<(), Box<dyn Error>> {
        let id_factory = IdFactoryMock::new();
        let session_repository = Arc::new(SessionRepositoryMock::<UIntId>::new());
        let session = Session::new(id_factory.create(), id_factory.create(), "token");
        session_repository.save(&session).await?;

        let uc = MemberLogsOutUc::new(session_repository.clone());
        uc.execute("token").await?;

        if session_repository.find_by_token("token").await?.is_some() {
            return Err("Session is not deleted".into());
        }

        Ok(())
    }
}
