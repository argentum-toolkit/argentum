use dioxus::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct AuthMenuProps<R>
where
    R: Routable + std::cmp::PartialEq,
{
    pub name: String,
    pub logout_redirect: R,
    pub links: Vec<(String, R)>,
}

#[component]
pub(crate) fn AuthMenu<R: Routable + std::cmp::PartialEq>(props: AuthMenuProps<R>) -> Element {
    use crate::security::ClientSideAuthenticator;
    use argentum_standard_ui::service::redirect;
    let authenticator = use_context::<Signal<ClientSideAuthenticator>>();
    let mut menu_open = use_signal(|| false);
    let initial = props
        .name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();

    let dropdown_class = if menu_open() {
        "dropdown dropdown-end dropdown-open sm:dropdown-hover"
    } else {
        "dropdown dropdown-end sm:dropdown-hover"
    };

    rsx! {
        if menu_open() {
            div {
                class: "fixed inset-0 z-40",
                onclick: move |_| menu_open.set(false),
            }
        }

        div {
            class: dropdown_class,
            div {
                class: "m-1 flex items-center",
                role: "button",
                aria_label: "Account menu",
                onclick: move |_| menu_open.set(!menu_open()),
                span {
                    class: "flex h-8 w-8 items-center justify-center rounded-full bg-primary text-xl font-bold leading-none text-white sm:hidden",
                    "{initial}"
                }
                span { class: "hidden sm:inline", "Hello, {props.name}" }
            }
            ul {
                class: "dropdown-content menu z-50 w-36 rounded-box bg-base-300 p-1 shadow-sm sm:w-52 sm:p-2",
                tabindex: 0,
                onclick: move |_| menu_open.set(false),
                for (title, route) in props.links.iter() {
                    li {
                        Link { to: route.clone(), "{title}" }
                    }
                }
                div { class: "divider" }
                li {
                    link {
                        onclick: move |_| {
                            let mut authenticator = authenticator;
                            let redirect_to = props.logout_redirect.clone();
                            spawn(async move {
                                if let Err(error) = authenticator.write().logout().await {
                                    dioxus_logger::tracing::error!("Logout failed: {error}");
                                }
                                let _ = redirect(redirect_to);
                            });
                        },
                        href: "javascript:void(0)",
                        "Sign out",
                    }
                }
            }
        }
    }
}
