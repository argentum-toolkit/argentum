use argentum_standard_business::data_type::id::Id;
use jiff::{SignedDuration, Timestamp};

const SESSION_TTL: SignedDuration = SignedDuration::from_hours(24 * 90);

pub struct Session<I>
where
    I: Id,
{
    pub id: I,
    pub user_id: I,
    pub created_at: Timestamp,
    pub token: String,
    pub expires_at: Timestamp,
    //device_information???
}

impl<I> Session<I>
where
    I: Id,
{
    pub fn new(id: I, user_id: I, token: &str) -> Self {
        let created_at = Timestamp::now();

        Session {
            id,
            user_id,
            created_at,
            token: token.into(),
            expires_at: created_at + SESSION_TTL,
        }
    }

    pub fn is_expired(&self, now: Timestamp) -> bool {
        now >= self.expires_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use argentum_standard_business::data_type::id::{IdFactory, UIntId};
    use argentum_standard_business::mock::data_type::id_factory::IdFactoryMock;

    fn new_session() -> Session<UIntId> {
        let id_factory = IdFactoryMock::new();
        Session::new(id_factory.create(), id_factory.create(), "token")
    }

    #[test]
    fn new_session_expires_in_90_days() {
        let session = new_session();

        let lifetime = session.expires_at - session.created_at;

        assert_eq!(lifetime, SESSION_TTL);
    }

    #[test]
    fn session_is_expired_only_after_expires_at() {
        let mut session = new_session();
        let now = Timestamp::now();
        session.expires_at = now - SignedDuration::from_secs(1);
        assert!(session.is_expired(now));

        session.expires_at = now + SignedDuration::from_secs(60);
        assert!(!session.is_expired(now));
    }
}
