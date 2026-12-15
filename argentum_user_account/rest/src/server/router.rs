use crate::server::PreHandler;
use argentum_rest_infrastructure::data_type::error::HttpError;
use argentum_rest_infrastructure::data_type::{HttpResponse, Request};
use argentum_rest_infrastructure::service::{ErrorPreHandler, RouterTrait};
use argentum_standard_business::data_type::id::Id;
use async_trait::async_trait;
use compiletime_regex::regex;
use hyper::{Method, Uri};
use regex::Regex;
use std::collections::HashMap;
use std::sync::Arc;

pub struct Router<I>
where
    I: Id,
{
    pre_handler: Arc<PreHandler<I>>,
    error_pre_handler: Arc<ErrorPreHandler>,
    url_prefix: String,
    regex_user_account_email_verification: Regex,
    regex_user_account_guest_registration: Regex,
    regex_user_account_logout: Regex,
    regex_user_account_member_userid: Regex,
    regex_user_account_password_login: Regex,
    regex_user_account_register: Regex,
    regex_user_account_restore_password_change_password: Regex,
    regex_user_account_restore_password_token_request: Regex,
}

impl<I> Router<I>
where
    I: Id,
{
    pub fn new(
        pre_handler: Arc<PreHandler<I>>,
        error_pre_handler: Arc<ErrorPreHandler>,
        url_prefix: &str,
    ) -> Self {
        let regex_user_account_email_verification = regex!(r"\/user-account\/email-verification$");
        let regex_user_account_guest_registration = regex!(r"\/user-account\/guest-registration$");
        let regex_user_account_logout = regex!(r"\/user-account\/logout$");
        let regex_user_account_member_userid = regex!(
            r"\/user-account\/member\/(?<userId>[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$"
        );
        let regex_user_account_password_login = regex!(r"\/user-account\/password-login$");
        let regex_user_account_register = regex!(r"\/user-account\/register$");
        let regex_user_account_restore_password_change_password =
            regex!(r"\/user-account\/restore-password\/change-password$");
        let regex_user_account_restore_password_token_request =
            regex!(r"\/user-account\/restore-password\/token-request$");

        Self {
            pre_handler,
            error_pre_handler,
            url_prefix: url_prefix.into(),
            regex_user_account_email_verification,
            regex_user_account_guest_registration,
            regex_user_account_logout,
            regex_user_account_member_userid,
            regex_user_account_password_login,
            regex_user_account_register,
            regex_user_account_restore_password_change_password,
            regex_user_account_restore_password_token_request,
        }
    }
}

#[async_trait]
impl<I> RouterTrait for Router<I>
where
    I: Id,
{
    fn is_route_supported(&self, uri: &Uri, method: &Method) -> bool {
        let path = uri.path();
        let path = match path.strip_prefix(self.url_prefix.as_str()) {
            None => return false,
            Some(path) => path,
        };

        if self
            .regex_user_account_email_verification
            .captures(path)
            .is_some()
        {
            return match *method {
                Method::POST => true,
                _ => false,
            };
        }

        if self
            .regex_user_account_guest_registration
            .captures(path)
            .is_some()
        {
            return match *method {
                Method::POST => true,
                _ => false,
            };
        }

        if self.regex_user_account_logout.captures(path).is_some() {
            return match *method {
                Method::POST => true,
                _ => false,
            };
        }

        if self
            .regex_user_account_member_userid
            .captures(path)
            .is_some()
        {
            return match *method {
                Method::DELETE => true,
                _ => false,
            };
        }

        if self
            .regex_user_account_password_login
            .captures(path)
            .is_some()
        {
            return match *method {
                Method::POST => true,
                _ => false,
            };
        }

        if self.regex_user_account_register.captures(path).is_some() {
            return match *method {
                Method::POST => true,
                _ => false,
            };
        }

        if self
            .regex_user_account_restore_password_change_password
            .captures(path)
            .is_some()
        {
            return match *method {
                Method::POST => true,
                _ => false,
            };
        }

        if self
            .regex_user_account_restore_password_token_request
            .captures(path)
            .is_some()
        {
            return match *method {
                Method::POST => true,
                _ => false,
            };
        }

        false
    }

    async fn route(&self, req: Request) -> Result<HttpResponse, HttpError> {
        let path = req.uri().path();
        let path = match path.strip_prefix(self.url_prefix.as_str()) {
            None => return self.error_pre_handler.route_not_found(req).await,
            Some(path) => path,
        };

        if self
            .regex_user_account_email_verification
            .captures(path)
            .is_some()
        {
            let raw_path_params = HashMap::new();

            return match *req.method() {
                Method::POST => {
                    self.pre_handler
                        .member_verifies_email(req, raw_path_params)
                        .await
                }
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        if self
            .regex_user_account_guest_registration
            .captures(path)
            .is_some()
        {
            let raw_path_params = HashMap::new();

            return match *req.method() {
                Method::POST => self.pre_handler.guest_registers(req, raw_path_params).await,
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        if self.regex_user_account_logout.captures(path).is_some() {
            let raw_path_params = HashMap::new();

            return match *req.method() {
                Method::POST => self.pre_handler.logout(req, raw_path_params).await,
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        if let Some(caps) = self.regex_user_account_member_userid.captures(path) {
            let user_id = caps["userId"].to_string();

            let raw_path_params = HashMap::from([("user_id", user_id.as_str())]);

            return match *req.method() {
                Method::DELETE => {
                    self.pre_handler
                        .member_deletes_account(req, raw_path_params)
                        .await
                }
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        if self
            .regex_user_account_password_login
            .captures(path)
            .is_some()
        {
            let raw_path_params = HashMap::new();

            return match *req.method() {
                Method::POST => {
                    self.pre_handler
                        .member_logins_with_password(req, raw_path_params)
                        .await
                }
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        if self.regex_user_account_register.captures(path).is_some() {
            let raw_path_params = HashMap::new();

            return match *req.method() {
                Method::POST => {
                    self.pre_handler
                        .member_registers_with_password(req, raw_path_params)
                        .await
                }
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        if self
            .regex_user_account_restore_password_change_password
            .captures(path)
            .is_some()
        {
            let raw_path_params = HashMap::new();

            return match *req.method() {
                Method::POST => {
                    self.pre_handler
                        .guest_with_token_changes_password(req, raw_path_params)
                        .await
                }
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        if self
            .regex_user_account_restore_password_token_request
            .captures(path)
            .is_some()
        {
            let raw_path_params = HashMap::new();

            return match *req.method() {
                Method::POST => {
                    self.pre_handler
                        .guest_requests_restore_token(req, raw_path_params)
                        .await
                }
                _ => self.error_pre_handler.method_not_allowed(req).await,
            };
        }

        self.error_pre_handler.route_not_found(req).await
    }
}
