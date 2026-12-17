use dioxus::prelude::*;

#[cfg(feature = "web")]
enum Status {
    NotMounted,
    New,
    Confirming,
    Failed(String),
    Success,
}

#[component]
pub fn EmailConfirmation(token: String) -> Element {
    #[cfg(not(feature = "web"))]
    return rsx! {};

    #[cfg(feature = "web")]
    {
        use argentum_rest_infrastructure::data_type::{EmptyQueryParams, HttpParams};
        use argentum_standard_ui::{HomePageUrl, LoginUrl, rsx::component::ErrorBlock};
        use argentum_user_account_rest::{
            client::Client,
            dto::{
                params::{
                    MemberVerifiesEmailCookie, MemberVerifiesEmailHeaderParams,
                    MemberVerifiesEmailParams,
                },
                path_params::MemberVerifiesEmailPathParams,
                request::MemberVerifiesEmailRequest,
                schema::EmailVerificationSchema,
            },
        };

        use argentum_user_account_rest::dto::operation_response_enum::MemberVerifiesEmailOperationResponseEnum::Status200;
        use argentum_user_account_rest::dto::operation_response_enum::MemberVerifiesEmailOperationResponseEnum::Status400;
        use argentum_user_account_rest::dto::operation_response_enum::MemberVerifiesEmailOperationResponseEnum::Status401;
        use argentum_user_account_rest::dto::response::Status400Response::ApplicationProblemJson;
        use argentum_user_account_rest::dto::response::Status401Response::ApplicationProblemJson as Status401ApplicationProblemJson;

        let home_url = use_context::<HomePageUrl>().0;
        let login_url = use_context::<LoginUrl>().0;

        let mut status = use_signal(|| Status::NotMounted);
        use_effect(move || {
            status.set(Status::New);
        });

        let client = use_context::<Signal<Client>>();

        let on_confirm = move |_| {
            if !matches!(*status.read(), Status::New) {
                return;
            }

            status.set(Status::Confirming);

            let token = token.clone();

            spawn(async move {
                use argentum_rest_infrastructure::data_type::HttpRequest;

                let req = MemberVerifiesEmailRequest::new(
                    EmailVerificationSchema::new(token.clone()),
                    MemberVerifiesEmailParams::new(
                        MemberVerifiesEmailPathParams::new(),
                        EmptyQueryParams {},
                        MemberVerifiesEmailHeaderParams {
                            cookie: MemberVerifiesEmailCookie {
                                ag_guest_session_token: None,
                            },
                        },
                    ),
                );

                match client.read().member_verifies_email(req).await {
                    Ok(r) => match r {
                        Status200(_) => {
                            status.set(Status::Success);
                        }
                        Status400(ApplicationProblemJson(j)) => {
                            status.set(Status::Failed(j.0.title));
                        }
                        Status401(Status401ApplicationProblemJson(j)) => {
                            status.set(Status::Failed(j.0.title));
                        }
                    },
                    Err(e) => status.set(Status::Failed(e)),
                }
            });
        };

        match &*status.read() {
            Status::NotMounted => rsx! {},
            Status::New => rsx! {
                section {
                    div { class: "container flex justify-center",
                        div { class: "pb-40 w-full max-w-sm text-center",
                            h2 { "Email Confirmation" }
                            p { class: "text-center text-sm mt-10",
                                "Click the button below to confirm your email address."
                            }
                            button {
                                class: "btn btn-primary mt-6",
                                onclick: on_confirm,
                                "Confirm Email Address"
                            }
                        }
                    }
                }
            },
            Status::Confirming => rsx! {
                section {
                    div { class: "container flex justify-center",
                        p { class: "w-full max-w-sm text-center", "Confirming email..." }
                    }
                }
            },
            Status::Failed(err) => rsx! {
                ErrorBlock { errors: vec![format!("Can't verify email: {}", err)]}

                div { class: "pt-10 pl-3",
                    a { class: "text-primary hover:underline", href: home_url, "Go to main page" }
                }
            },
            Status::Success => rsx! {
                section {
                    div { class: "container flex justify-center",
                        div { class: "pb-40 w-full max-w-sm text-center",
                            h2 { "Email Confirmation" }
                            p { class: "text-sm mt-10",
                                "Your email has been confirmed successfully."
                            }
                            div { class: "text-sm mt-5",
                                Link { class: "text-primary hover:underline", to: login_url, "Sign In" }
                            }
                        }
                    }
                }
            },
        }
    }
}
