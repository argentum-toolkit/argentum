use super::Security;
use std::str::FromStr;
use web_sys::Storage;

pub struct SecurityRepository {
    local_storage: Storage,
}

impl SecurityRepository {
    pub fn new(local_storage: Storage) -> Self {
        let _ = local_storage.delete("x_auth_token");
        let _ = local_storage.delete("x_auth_user_token");
        Self { local_storage }
    }

    pub fn clear(&self) {
        for key in [
            "x_auth_token",
            "x_auth_user_token",
            "x_auth_user_id",
            "x_auth_guest_session",
        ] {
            let _ = self.local_storage.delete(key);
        }
    }

    pub fn read(&self) -> Option<Security> {
        let user_id = self
            .local_storage
            .get_item("x_auth_user_id")
            .unwrap_or(None)
            .and_then(|id| uuid::Uuid::from_str(id.as_str()).ok());

        if let Some(user_id) = user_id {
            Some(Security::Member(user_id))
        } else if self
            .local_storage
            .get_item("x_auth_guest_session")
            .unwrap_or(None)
            .is_some()
        {
            Some(Security::Guest)
        } else {
            self.clear();
            None
        }
    }

    pub fn save(&self, security: Security) {
        self.clear();
        match security {
            Security::Guest => {
                let _ = self.local_storage.set("x_auth_guest_session", "true");
            }
            Security::Member(user_id) => {
                let _ = self
                    .local_storage
                    .set("x_auth_user_id", &user_id.to_string());
            }
        }
    }
}
