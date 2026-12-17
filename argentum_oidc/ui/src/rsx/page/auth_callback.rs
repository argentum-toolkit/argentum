use dioxus::prelude::*;

#[cfg(feature = "web")]
enum Status {
    New,
    Failed(String),
}

#[component]
pub fn AuthCallback(provider: String, code: String, state: String) -> Element {
    #[cfg(not(feature = "web"))]
    return rsx! {};

    #[cfg(feature = "web")]
    {
        let home_url = use_context::<HomePageUrl>().0;

        use argentum_oidc_rest::{
            client::Client,
            dto::{
                params::{ExchangeCodeCookie, ExchangeCodeHeaderParams, ExchangeCodeParams},
                path_params::ExchangeCodePathParams,
                request::ExchangeCodeRequest,
                schema::ExchangeCodeSchema,
            },
        };
        use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams, HttpRequest};

        use argentum_oidc_rest::dto::operation_response_enum::ExchangeCodeOperationResponseEnum::Status201;
        use argentum_oidc_rest::dto::operation_response_enum::ExchangeCodeOperationResponseEnum::Status400;
        use argentum_oidc_rest::dto::operation_response_enum::ExchangeCodeOperationResponseEnum::Status401;
        use argentum_oidc_rest::dto::response::CodeExchangedSuccessfullyResponse::ApplicationJson;
        use argentum_oidc_rest::dto::response::Status400Response::ApplicationProblemJson;

        let mut status = use_signal(|| Status::New);

        let client = use_context::<Signal<Client>>();
        use argentum_standard_ui::{HomePageUrl, rsx::component::ErrorBlock};
        use argentum_user_account_ui::security::ClientSideAuthenticator;
        let mut authenticator = use_context::<Signal<ClientSideAuthenticator>>();

        let home = home_url.clone();
        use_resource(move || {
            let code = code.clone();
            let provider = provider.clone();
            let state = state.clone();
            let home = home.clone();

            async move {
                let code_verifier = match crate::service::pkce::take_code_verifier(&state) {
                    Ok(code_verifier) => code_verifier,
                    Err(e) => {
                        status.set(Status::Failed(e));
                        return;
                    }
                };

                let req = ExchangeCodeRequest::new(
                    ExchangeCodeSchema::new(code.clone(), provider.clone(), code_verifier),
                    ExchangeCodeParams::new(
                        ExchangeCodePathParams::new(),
                        EmptyQueryParams {},
                        ExchangeCodeHeaderParams {
                            cookie: ExchangeCodeCookie {
                                ag_guest_session_token: None,
                            },
                        },
                    ),
                );

                match client.read().exchange_code(req).await {
                    Ok(r) => match r {
                        Status201(ApplicationJson(j)) => {
                            use argentum_standard_ui::service::external_redirect;

                            authenticator.write().auth_user(j.0.user_id);

                            let _ = external_redirect(&home);
                        }
                        Status400(ApplicationProblemJson(j)) => {
                            status.set(Status::Failed(j.0.title));
                        }
                        Status401(argentum_oidc_rest::dto::response::Status401Response::ApplicationProblemJson(j)) => {
                            status.set(Status::Failed(j.0.title));
                        }
                    },
                    Err(e) => status.set(Status::Failed(e)),
                }
            }
        });

        match &*status.read() {
            Status::New => rsx! {
                "Completing sign-in...",
            },
            Status::Failed(err) => rsx! {
                ErrorBlock { errors: vec![format!("Can't complete sign-in: {}", err)]}

                div { class: "pt-10 pl-3",
                    a { class: "text-primary hover:underline", href: home_url, "Go to main page" }
                }
            },
        }
    }
}
