use crate::route::Route;
use crate::rsx::shell::Shell;
use dioxus::prelude::*;

#[component]
pub(crate) fn SiteWrapper() -> Element {
    rsx! {
        Shell {
            main_class: "relative prose flex-grow p-6 w-full max-w-4xl",
            Outlet::<Route> {}
        }
    }
}

#[component]
pub(crate) fn AccountWrapper() -> Element {
    #[cfg(feature = "web")]
    let show_account = {
        use argentum_user_account_ui::security::ClientSideAuthenticator;

        let authenticator = use_context::<Signal<ClientSideAuthenticator>>();
        let navigator = use_navigator();
        let mut mounted = use_signal(|| false);
        use_effect(move || {
            if authenticator.read().get_user().is_none() {
                navigator.replace(Route::Login {});
            } else {
                mounted.set(true);
            }
        });

        mounted() && authenticator.read().get_user().is_some()
    };

    // The member session is only available in browser storage.
    #[cfg(not(feature = "web"))]
    let show_account = false;

    rsx! {
        Shell {
            main_class: "relative prose flex-grow p-6 w-full",
            if show_account {
                Outlet::<Route> {}
            } else {
                p { role: "status", "Checking sign-in…" }
            }
        }
    }
}
