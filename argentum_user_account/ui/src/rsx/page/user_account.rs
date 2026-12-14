use dioxus::prelude::*;

#[component]
pub fn UserAccount() -> Element {
    #[cfg(feature = "web")]
    {
        use crate::rsx::{AccountMenu, AccountMenuPage};
        use crate::security::ClientSideAuthenticator;
        use argentum_rest_infrastructure::data_type::{
            AuthHeaderParams, EmptyQueryParams, EmptyRequestBody, HttpParams, HttpRequest,
        };
        use argentum_user_rest::client::Client;
        use argentum_user_rest::dto::operation_response_enum::GetUserOperationResponseEnum;
        use argentum_user_rest::dto::params::GetUserParams;
        use argentum_user_rest::dto::path_params::GetUserPathParams;
        use argentum_user_rest::dto::request::GetUserRequest;
        use argentum_user_rest::dto::response::GetUserOkResponse;
        use std::rc::Rc;

        let mut authenticator = use_context::<Signal<ClientSideAuthenticator>>();
        let client = use_context::<Signal<Rc<Client>>>();
        let mut details = use_resource(move || async move {
            let (token, id) = authenticator.read().get_user()?;
            let request = GetUserRequest::new(
                EmptyRequestBody {},
                GetUserParams::new(
                    GetUserPathParams::new(id),
                    EmptyQueryParams {},
                    AuthHeaderParams::new(token),
                ),
            );

            match client().get_user(request).await {
                Ok(GetUserOperationResponseEnum::Status200(
                    GetUserOkResponse::ApplicationJson(data),
                )) if data.0.id == id => Some(data.0),
                Ok(GetUserOperationResponseEnum::Status401(_)) => {
                    authenticator.write().logout();
                    None
                }
                _ => None,
            }
        });

        rsx! {
            section { class: "mx-auto w-full max-w-6xl pb-16",
                div { class: "flex flex-col gap-8 md:flex-row md:gap-10",
                    AccountMenu { active: AccountMenuPage::UserAccount }

                    div { class: "min-w-0 flex-1 space-y-6",
                        header { class: "mb-8",
                            p { class: "text-sm font-semibold uppercase tracking-wider text-primary", "Account" }
                            h2 { class: "mb-2 mt-1", "My Account" }
                            p { class: "text-base-content/70", "Manage your account details and security settings." }
                        }

                        div { class: "card rounded-sm border border-base-300 bg-base-100 p-6 shadow-sm sm:p-8",
                    div { class: "mb-6 flex items-center gap-4",
                        div { class: "flex h-12 w-12 items-center justify-center rounded-full bg-primary/10 text-lg font-bold text-primary",
                            "A"
                        }
                        div {
                            h3 { class: "m-0", "Account details" }
                            p { class: "m-0 mt-1 text-sm text-base-content/60", "Your profile information" }
                        }
                    }
                    match &*details.read() {
                        None => rsx! {
                            p { role: "status", class: "rounded-sm bg-base-200 p-4 text-base-content/70", "Loading your account details…" }
                        },
                        Some(None) => rsx! {
                            div { role: "alert", class: "rounded-sm border border-error/30 bg-error/5 p-4",
                                p { class: "m-0 text-error", "We couldn't load your account details. Check your connection and try again." }
                                button {
                                    r#type: "button",
                                    class: "btn btn-outline btn-sm mt-4",
                                    onclick: move |_| details.restart(),
                                    "Try again"
                                }
                            }
                        },
                        Some(Some(user)) => rsx! {
                            dl { class: "not-prose grid gap-x-6 gap-y-4 break-words sm:grid-cols-[10rem_1fr]",
                                dt { class: "font-medium text-base-content/60", "Name" }
                                dd { class: "m-0 font-medium", {display_name(&user.name)} }
                                dt { class: "font-medium text-base-content/60", "Email" }
                                dd { class: "m-0 break-all", "{user.email}" }
                                if !user.slug.is_empty() {
                                    dt { class: "font-medium text-base-content/60", "User slug" }
                                    dd { class: "m-0 break-all", "{user.slug}" }
                                }
                                dt { class: "font-medium text-base-content/60", "User ID" }
                                dd { class: "m-0 break-all font-mono text-sm", "{user.id}" }
                            }
                        },
                    }
                }


                    }
                }
            }
        }
    }

    #[cfg(not(feature = "web"))]
    rsx! {}
}

#[cfg(feature = "web")]
fn display_name(name: &argentum_user_rest::dto::schema::UserName) -> String {
    let name = [
        Some(name.first.as_str()),
        name.additional.as_deref(),
        name.last.as_deref(),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .filter(|part| !part.is_empty())
    .collect::<Vec<_>>()
    .join(" ");

    if name.is_empty() {
        "Not provided".to_string()
    } else {
        name
    }
}

#[cfg(all(test, feature = "web"))]
#[test]
fn display_name_skips_missing_and_blank_parts() {
    use argentum_user_rest::dto::schema::UserName;

    let mut name = UserName::new("Alex".into(), None, None);
    assert_eq!(display_name(&name), "Alex");
    name.last = Some(" Rivera ".into());
    name.additional = Some(" ".into());
    assert_eq!(display_name(&name), "Alex Rivera");
    name.additional = Some("Lee".into());
    assert_eq!(display_name(&name), "Alex Lee Rivera");
}
