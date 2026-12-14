use crate::DeleteAccountUrl;
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum AccountMenuPage {
    UserAccount,
    DeleteAccount,
}

#[component]
pub fn AccountMenu(active: AccountMenuPage) -> Element {
    let delete_account_url = use_context::<DeleteAccountUrl>().0;
    let user_account_active = active == AccountMenuPage::UserAccount;
    let delete_account_active = active == AccountMenuPage::DeleteAccount;

    rsx! {
        nav { class: "shrink-0 border-b border-base-300 pb-4 md:w-48 md:border-b-0 md:border-r md:pb-0 md:pr-4 lg:w-52",
            p { class: "menu-title px-3 text-xs uppercase tracking-wider text-base-content/50", "Account settings" }
            ul { class: "menu menu-horizontal text-base w-full flex-wrap bg-base-100 p-0 md:flex-col",
                li {
                    Link {
                        to: "/user-account",
                        aria_current: if user_account_active { "page" } else { "false" },
                        class: if user_account_active { "active rounded-sm" } else { "rounded-sm" },
                        "My account"
                    }
                }
                li {
                    Link {
                        to: delete_account_url,
                        aria_current: if delete_account_active { "page" } else { "false" },
                        class: if delete_account_active { "active rounded-sm" } else { "rounded-sm" },
                        "Delete account"
                    }
                }
            }
        }
    }
}
