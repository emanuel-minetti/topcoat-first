use crate::app::_pages::home::page;
use crate::app::_pages::imprint::imprint;
use crate::app::_pages::{current_user, current_user_with_expiry};
use crate::app::models::language::Language;
use crate::app::t;
use crate::components::navigation_menu::*;
use crate::components::select::select;
use crate::components::tooltip::{tooltip, tooltip_content};
use crate::db::db;

use std::convert::Into;
use jiff::Timestamp;
use topcoat::Result;
use topcoat::asset::{Asset, asset};
use topcoat::context::Cx;
use topcoat::cookie::{Cookies, cookies};
use topcoat::icon::{IconData, icon, iconify};
use topcoat::l10n::locale;
use topcoat::router::error::redirect;
use topcoat::router::href;
use topcoat::runtime::{Event, shard, signal};
use topcoat::view::{View, attributes, class, component, view};

const LOGO: Asset = asset!("assets/logo.svg");
const GERMAN_FLAG: IconData = iconify::iconify_icon!("openmoji:flag-germany");
const ENGLISH_FLAG: IconData = iconify::iconify_icon!("openmoji:flag-united-kingdom");

#[component]
pub async fn header(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        navigation_menu(
            attrs: attributes! { class="list-none bg-(--sidebar) pt-3 pb-7 mb-13" },
            navigation_menu_item(
                navigation_menu_link(
                    variant: NavigationMenuLinkVariant::Trigger,
                    active: href!(page).is_current(cx),
                    attrs: attributes! { href=(href!(page)) class="mr-10" },
                    <img class=(class!("h-9")) src=(LOGO) alt="the logo">
                    "Topcoat First"
                )
            )
            navigation_menu_item(
                navigation_menu_link(
                    variant: NavigationMenuLinkVariant::Trigger,
                    active: href!(page).is_current(cx),
                    attrs: attributes! { href=(href!(page)) },
                    (t!(home))
                )
            )
            navigation_menu_item(
                navigation_menu_link(
                    variant: NavigationMenuLinkVariant::Trigger,
                    active: href!(imprint).is_current(cx),
                    attrs: attributes! { href=(href!(imprint)) },
                    (t!(imprint))
                )
            )
            navigation_menu_item(
                attrs: attributes! { class=(class!("ml-auto font-semibold")) },
                login_timer()
            )
            navigation_menu_item(
                attrs: attributes! { class=(class!("ml-4")) },
                lang_select()
            )
        )
    })
}

#[component]
async fn login_timer(cx: &Cx) -> Result<impl View> {
    let (render_string, expires_at_millis) = match current_user_with_expiry(cx).await? {
        Some((_, expires_at)) => {
            let remaining_millis = expires_at
                .as_millisecond()
                .saturating_sub(Timestamp::now().as_millisecond())
                .max(0);
            let minutes_to_expiration = remaining_millis / 60_000
                + if remaining_millis % 60_000 > 0 { 1 } else { 0 };

            (
                format!("{minutes_to_expiration}"),
                Some(expires_at.as_millisecond()),
            )
        }
        None => ("-".to_owned(), None),
    };

    Ok(view!(
        tooltip(
        <span data-expires-at=(expires_at_millis)>(render_string)</span>
        tooltip_content((t!(timer_tooltip)))
        )
    ))
}

#[component]
async fn lang_select(cx: &Cx) -> Result<impl View> {
    let locale = locale(cx);
    let locale_str = locale.to_string();
    let locale_icon = if locale_str == "de" {
        GERMAN_FLAG
    } else {
        ENGLISH_FLAG
    };
    let show_lang_select = signal(cx, || false);
    let lang_signal = signal(cx, String::new);

    Ok(view!(
        tooltip(
            <span
                class="mr-15 text-2xl align-middle inline-block"
                :hidden=$(show_lang_select.get())
                @click=$(|_e| {
                    show_lang_select.set(!show_lang_select.get());
                })
            >
                icon(data: locale_icon, label: "language selector")
            </span>
            tooltip_content((t!(lang_tooltip)))
        )
        <span :hidden=$(!show_lang_select.get())>
            select(
                attrs: attributes! {
                    @change=$(|e: Event| {
                        lang_signal.set(e.target.value);
                    })
                },
                <option
                    value="en"
                    selected=(locale.to_string() == "en")
                    @click=$(|_e: Event| {
                        show_lang_select.set(!show_lang_select.get());
                    })
                >
                    (t!(english))
                </option>
                <option
                    value="de"
                    selected=(locale.to_string() == "de")
                    @click=$(|_e: Event| {
                        show_lang_select.set(!show_lang_select.get());
                    })
                >
                    (t!(german))
                </option>
            )
        </span>
        set_lang_cookie_and_update_user(lang: lang_signal.get())
    ))
}

#[shard]
async fn set_lang_cookie_and_update_user(cx: &Cx, lang: String) -> Result<impl View> {
    if lang != topcoat::l10n::locale(cx).to_string()
        && ["en", "de"].contains(&lang.to_lowercase().as_str())
    {
        cookies(cx).add(("lang", lang.to_owned()));
        // update lang in DB
        let user_option = current_user(cx).await?;
        if user_option.is_some() {
            user_option.unwrap().update()
                .language(Language::from(lang))
                .exec(&mut db(cx))
                .await?;
        }
        return Err::<(), topcoat::Error>(redirect("/home").into());
    }
    Ok(())
}
