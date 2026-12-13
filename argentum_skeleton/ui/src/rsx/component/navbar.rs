use argentum_standard_ui::rsx::component::dark_mode::{DarkModeToggle, ThemeConfig};
use argentum_user_account_ui::rsx::{AuthBar, AuthBarProps};

use dioxus::prelude::*;

#[derive(Clone, PartialEq, Props)]
pub struct NavBarProps<R>
where
    R: Routable + std::cmp::PartialEq,
{
    pub logo: Element,
    pub auth: Option<AuthBarProps<R>>,

    pub links: Vec<(String, R)>,
    pub theme_config: ThemeConfig,
}

#[component]
pub fn NavBar<R: Routable + std::cmp::PartialEq>(props: NavBarProps<R>) -> Element {
    let mut menu_open = use_signal(|| false);

    let menu_class = if menu_open() {
        "absolute top-full right-0 z-50 flex w-44 flex-col gap-4 bg-base-200 p-4 shadow-md md:static md:w-auto md:flex-row md:items-center md:gap-0 md:bg-transparent md:p-0 md:shadow-none md:ml-6"
    } else {
        "hidden md:flex md:flex-row md:items-center md:ml-6"
    };

    rsx! {
        if menu_open() {
            div {
                class: "fixed inset-0 z-40 md:hidden",
                onclick: move |_| menu_open.set(false),
            }
        }

        div { class: "shrink-0 px-2 mr-2 md:px-4 md:mr-6 bold whitespace-nowrap dark:text-white", {props.logo}}

        div {
            class: menu_class,

            nav {
                class: "flex flex-col gap-4 md:flex-row md:space-x-6 text-base-content",
                onclick: move |_| menu_open.set(false),

                for (label, route) in props.links.iter() {
                    Link {
                        class: "hover:text-primary focus:outline-none focus:ring-2 focus:ring-primary focus:ring-offset-2",
                        to: route.clone(),
                        "{label}"
                    }
                }
            }

            div { class: "md:hidden",
                DarkModeToggle { theme_config: props.theme_config.clone() }
            }
        }

        div {
            class: "flex items-center gap-2 md:gap-4 ml-auto whitespace-nowrap",

            match props.auth {
                Some(a) => rsx! { AuthBar<R> { ..a } },
                None => rsx! {},
            }

            div { class: "hidden md:block",
                DarkModeToggle { theme_config: props.theme_config }
            }

            button {
                class: "btn btn-ghost btn-square md:hidden",
                aria_label: "Toggle navigation menu",
                onclick: move |_| menu_open.set(!menu_open()),
                svg {
                    class: "h-6 w-6",
                    fill: "none",
                    view_box: "0 0 24 24",
                    stroke: "currentColor",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M4 6h16M4 12h16M4 18h16",
                    }
                }
            }
        }
    }
}
