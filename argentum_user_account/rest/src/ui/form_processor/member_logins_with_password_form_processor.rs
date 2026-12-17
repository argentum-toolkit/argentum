use argentum_standard_infrastructure::invariant_violation::ViolationsDto;

#[cfg(feature = "web")]
use crate::dto::schema::ProblemDetail;

use crate::dto::schema::LoginWithPasswordSchema;
use crate::ui::callbacks::MemberLoginsWithPasswordCallbacks;
use crate::ui::input::LoginWithPasswordSchemaInputProcessor;
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub struct MemberLoginsWithPasswordFormProcessor {
    callbacks: MemberLoginsWithPasswordCallbacks,

    pub input_processor: LoginWithPasswordSchemaInputProcessor,
}

impl MemberLoginsWithPasswordFormProcessor {
    pub fn new(
        callbacks: MemberLoginsWithPasswordCallbacks,
        input_processor: LoginWithPasswordSchemaInputProcessor,
    ) -> Self {
        Self {
            callbacks,
            input_processor,
        }
    }

    #[cfg(feature = "web")]
    fn extract_errors_from_problem_details(
        &self,
        problem: ProblemDetail,
        mut errors: Signal<Vec<String>>,
        mut violations: Signal<ViolationsDto>,
        mut inactive: Signal<bool>,
    ) -> Result<(), String> {
        if let Some(body_violation) = problem.body {
            let pp = serde_json::to_string(&body_violation).map_err(|e| {
                let msg = format!("Can't serialize violations. Error {e}");
                errors.push(msg.clone());

                msg
            })?;

            let v: ViolationsDto = serde_json::from_slice(pp.as_ref()).map_err(|e| {
                let msg = format!("Can't parse body violations. Error {e}");
                errors.push(msg.clone());

                msg
            })?;

            if v.items.is_some() {
                violations.set(v.clone());
            };
        };

        if 400 == problem.status {
            errors.set(vec!["Please fill the form correctly".into()]);
        } else {
            errors.set(vec![problem.detail.unwrap_or(problem.title)]);
        }

        inactive.set(false);

        Ok(())
    }

    #[cfg(not(feature = "web"))]
    pub async fn submit(
        &self,

        _values: Signal<LoginWithPasswordSchema>,
        mut _violations: Signal<ViolationsDto>,
        mut _errors: Signal<Vec<String>>,
        mut _disabled: Signal<bool>,
    ) {
    }

    #[cfg(feature = "web")]
    pub async fn submit(
        &self,

        values: Signal<LoginWithPasswordSchema>,
        mut violations: Signal<ViolationsDto>,
        mut errors: Signal<Vec<String>>,
        mut disabled: Signal<bool>,
    ) {
        use crate::client::Client;
        use crate::dto::params::MemberLoginsWithPasswordCookie;
        use crate::dto::params::MemberLoginsWithPasswordHeaderParams;
        use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams, HttpRequest};

        use crate::dto::operation_response_enum::MemberLoginsWithPasswordOperationResponseEnum;
        use crate::dto::params::MemberLoginsWithPasswordParams;
        use crate::dto::path_params::MemberLoginsWithPasswordPathParams;
        use crate::dto::request::MemberLoginsWithPasswordRequest;

        use crate::dto::response::Status400Response;
        use crate::dto::response::Status401Response;

        disabled.set(true);
        errors.set(vec![]);
        violations.set(Default::default());

        let client = use_context::<Signal<Client>>();

        let req = MemberLoginsWithPasswordRequest::new(
            values().into(),
            MemberLoginsWithPasswordParams::new(
                MemberLoginsWithPasswordPathParams::new(),
                EmptyQueryParams {},
                MemberLoginsWithPasswordHeaderParams {
                    cookie: MemberLoginsWithPasswordCookie {
                        ag_guest_session_token: None,
                    },
                },
            ),
        );

        let res = client.read().member_logins_with_password(req).await;

        match res {
            Ok(data) => match data {
                MemberLoginsWithPasswordOperationResponseEnum::Status200(r) => {
                    (self.callbacks.on_member_logged_in_successfully)(r);
                }
                MemberLoginsWithPasswordOperationResponseEnum::Status400(r) => match r {
                    Status400Response::ApplicationProblemJson(j) => {
                        let _ = self.extract_errors_from_problem_details(
                            j.0.clone(),
                            errors,
                            violations,
                            disabled,
                        );
                    }
                },
                MemberLoginsWithPasswordOperationResponseEnum::Status401(r) => match r {
                    Status401Response::ApplicationProblemJson(j) => {
                        let _ = self.extract_errors_from_problem_details(
                            j.0.clone(),
                            errors,
                            violations,
                            disabled,
                        );
                    }
                },
            },
            Err(e) => {
                disabled.set(false);
                errors.set(vec![
                    "Unexpected error. Please try again latter".to_string(),
                ]);

                self.callbacks.on_error.call(e);
            }
        }
    }
}
