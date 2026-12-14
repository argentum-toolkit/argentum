use argentum_standard_ui::RegistrationUrl;
use argentum_user_account_rest::ui::callbacks::MemberLoginsWithPasswordCallbacks;
use argentum_user_account_rest::ui::form::MemberLoginsWithPasswordForm;
use argentum_user_account_rest::ui::form_processor::MemberLoginsWithPasswordFormProcessor;
use dioxus::prelude::*;

use crate::AdditionalLoginBlock;

#[component]
pub fn Login() -> Element {
    #[cfg(feature = "web")]
    let mut auth_token: Signal<Option<String>> = use_signal(|| None);

    #[cfg(not(feature = "web"))]
    let auth_token: Signal<Option<String>> = use_signal(|| None);

    #[cfg(feature = "web")]
    {
        use crate::security::ClientSideAuthenticator;
        let authenticator = use_context::<Signal<ClientSideAuthenticator>>();

        use_effect(move || {
            auth_token.set(authenticator.read().get_token());
        });
    }

    #[cfg(feature = "web")]
    let callbacks = {
        let home_url = use_context::<HomePageUrl>();
        use crate::security::ClientSideAuthenticator;
        use argentum_standard_ui::HomePageUrl;
        use argentum_user_account_rest::dto::response::MemberLoggedInSuccessfullyResponse;

        let mut authenticator = use_context::<Signal<ClientSideAuthenticator>>();

        let on_member_logged_in_successfully = EventHandler::new(
            move |response: MemberLoggedInSuccessfullyResponse| match response {
                MemberLoggedInSuccessfullyResponse::ApplicationJson(j) => {
                    use argentum_standard_ui::service::external_redirect;

                    authenticator.write().auth_user(j.0.token, j.0.user_id);

                    let _ = external_redirect(&home_url.0);
                }
            },
        );

        MemberLoginsWithPasswordCallbacks {
            on_member_logged_in_successfully,
            ..Default::default()
        }
    };

    #[cfg(not(feature = "web"))]
    let callbacks = MemberLoginsWithPasswordCallbacks {
        ..Default::default()
    };

    let processor = MemberLoginsWithPasswordFormProcessor::new(callbacks, Default::default());

    let additional = use_context::<AdditionalLoginBlock>().0;
    let registration_url = use_context::<RegistrationUrl>().0;

    rsx! {
        section {
            div { class: "container flex justify-center",
                div { class:"pb-40 w-full max-w-sm",
                    h2 { "Sign in to your account" }

                    if let Some(auth_token) = auth_token() {
                        MemberLoginsWithPasswordForm {
                            processor,
                            auth_token,
                        }
                    } else {
                        p { "Preparing secure sign-in..." }
                    }

                    div { class: "text-base mt-10",
                        a {href:"/user-account/forgot-password", class:"text-sm text-primary hover:underline", "Forgot password?"}
                    }
                    div { class: "text-center text-sm mt-2 mb-3",
                        "Don't you have an account?"
                        Link { class: "text-primary hover:underline pl-2", to: registration_url, "Sign Up" }
                    }

                    {additional}
                }
            }
        }
    }
}
