use crate::rsx::{AccountMenu, AccountMenuPage};
use argentum_standard_ui::LoginUrl;
use argentum_user_account_rest::dto::path_params::MemberDeletesAccountPathParams;
use argentum_user_account_rest::ui::callbacks::MemberDeletesAccountCallbacks;
use argentum_user_account_rest::ui::form::MemberDeletesAccountForm;
use argentum_user_account_rest::ui::form_processor::MemberDeletesAccountFormProcessor;
use dioxus::prelude::*;

#[component]
pub fn DeleteAccount() -> Element {
    let mut confirmed = use_signal(|| false);
    let login_url = use_context::<LoginUrl>().0;

    #[cfg(feature = "web")]
    let (member_token, member_id) = {
        use crate::security::ClientSideAuthenticator;
        let authenticator = use_context::<Signal<ClientSideAuthenticator>>();

        match authenticator.read().get_user() {
            Some((token, id)) => (Some(token), Some(id)),
            None => (None, None),
        }
    };

    #[cfg(not(feature = "web"))]
    let (member_token, member_id) = (
        Some("Server side rendering can't submit forms".to_string()),
        None,
    );

    #[cfg(feature = "web")]
    let callbacks = {
        use crate::security::ClientSideAuthenticator;
        use argentum_standard_ui::service::external_redirect;
        use argentum_user_account_rest::dto::response::Status204Response;

        let mut authenticator = use_context::<Signal<ClientSideAuthenticator>>();
        let redirect_url = login_url.clone();

        let on_status_204 = EventHandler::new(move |_response: Status204Response| {
            authenticator.write().logout();

            let _ = external_redirect(&redirect_url);
        });

        MemberDeletesAccountCallbacks {
            on_status_204,
            ..Default::default()
        }
    };

    #[cfg(not(feature = "web"))]
    let callbacks = MemberDeletesAccountCallbacks {
        ..Default::default()
    };

    let processor = MemberDeletesAccountFormProcessor::new(callbacks, Default::default());

    rsx! {
        section { class: "mx-auto w-full max-w-6xl pb-16",
            div { class: "flex flex-col gap-8 md:flex-row md:gap-10",
                AccountMenu { active: AccountMenuPage::DeleteAccount }

                div { class: "min-w-0 flex-1",
                    div { class: "mb-6",
                        p { class: "text-sm font-semibold uppercase tracking-wider text-error", "Account security" }
                        h2 { class: "mb-2 mt-1", "Delete your account" }
                        p { class: "text-base-content/70", "Review the consequences before continuing." }
                    }

                    div { class: "card rounded-sm border border-error/30 bg-base-100 p-6 shadow-sm sm:p-8",
                match member_token {
                    None => rsx! {
                        p { class: "mb-5 text-base-content/70", "Sign in before you can delete your account." }
                        Link { class: "btn btn-primary", to: login_url, "Sign in" }
                    },
                    Some(auth_token) => rsx! {
                        div { role: "alert", class: "mb-6 rounded-sm border border-error/30 bg-error/5 p-4",
                            p { class: "m-0 font-semibold text-error", "This action is permanent" }
                            p { class: "mb-0 mt-2 text-sm text-base-content/80",
                                "Deleting your account permanently removes your account and associated data. You won't be able to undo this."
                            }
                        }

                        if confirmed() {
                            p { class: "mb-5 text-base-content/80", "Enter your current password to confirm account deletion." }
                            div { class: "flex flex-wrap items-end gap-3 [&_form]:min-w-0 [&_form]:flex-1 [&_form>div:last-child]:flex [&_form>div:last-child]:justify-start",
                                MemberDeletesAccountForm {
                                    processor,
                                    auth_token,
                                    path_params: member_id.map(|user_id| MemberDeletesAccountPathParams::new(user_id)).unwrap_or_default(),
                                    delete_account_schema: None,
                                }
                                a { href: "/user-account", class: "btn btn-outline rounded-sm no-underline", "Cancel" }
                            }
                        } else {
                            p { class: "mb-6 text-base-content/80", "To continue, confirm that you understand your account and data will be permanently deleted." }
                            div { class: "flex flex-wrap gap-3",
                                button {
                                    r#type: "button",
                                    class: "btn btn-error rounded-sm",
                                    onclick: move |_| confirmed.set(true),
                                    "Continue to confirmation"
                                }
                            }
                        }
                    },
                }
                    }
                }
            }
        }
    }
}
