// dioxus-router 0.7.10's Routable derive emits an `unreachable!()` arm that
// rustc 1.100+ flags as unreachable_code (false positive in generated code,
// no fix in a stable dioxus-router release yet).
#![allow(unreachable_code)]

//! Calculators for homebrewers.
//!
//! Contains different useful calculators:
//! * [`components::prelude::AlcoholCalculator`] - alcohol by volume/weight calculator.
//! * [`components::prelude::IBUCalculator`] - Bitterness (IBU) calculator.
//! * [`components::prelude::EbcCalculator`] - beer color (EBC) calculator.
//! * [`components::prelude::BrewhouseEfficiencyCalculator`] - brewhouse efficiency calculator.
//!
use crate::components::prelude::*;
use common::prelude::*;
use dioxus::logger::tracing::Level;
use dioxus::prelude::*;
use dioxus_i18n::prelude::*;
use dioxus_i18n::t;
use dioxus_sdk_storage::{LocalStorage, use_storage};
use unic_langid::langid;

mod common;
mod components;

const FAVICON: Asset = asset!("../assets/images/favicon.ico");
const APP_CSS: Asset = asset!("../assets/css/app.css");
const EBC_CSS: Asset = asset!("../assets/css/ebc.css");
const FONTS_CSS: Asset = asset!("../assets/css/fonts.css");
const _FONTS: Asset = asset!("../assets/fonts", AssetOptions::folder());
const STORAGE_KEY: &str = "beercalc.state";

pub static STATE: GlobalSignal<CalcState> = Signal::global(CalcState::default);

fn i18n_config() -> I18nConfig {
    I18nConfig::new(langid!("en"))
        .with_locale((langid!("en"), include_str!("../assets/i18n/en.ftl")))
        .with_locale((langid!("de"), include_str!("../assets/i18n/de.ftl")))
        .with_locale((langid!("ru"), include_str!("../assets/i18n/ru.ftl")))
        .with_locale((langid!("it"), include_str!("../assets/i18n/it.ftl")))
        .with_locale((langid!("fr"), include_str!("../assets/i18n/fr.ftl")))
        .with_locale((langid!("es"), include_str!("../assets/i18n/es.ftl")))
        .with_locale((langid!("ro"), include_str!("../assets/i18n/ro.ftl")))
        .with_locale((langid!("hr"), include_str!("../assets/i18n/hr.ftl")))
        .with_locale((langid!("sr"), include_str!("../assets/i18n/sr.ftl")))
        .with_locale((langid!("el"), include_str!("../assets/i18n/el.ftl")))
        .with_locale((langid!("ja"), include_str!("../assets/i18n/ja.ftl")))
        .with_locale((langid!("zh"), include_str!("../assets/i18n/zh.ftl")))
        .with_locale((langid!("kk"), include_str!("../assets/i18n/kk.ftl")))
        .with_locale((langid!("uk"), include_str!("../assets/i18n/uk.ftl")))
        .with_locale((langid!("fi"), include_str!("../assets/i18n/fi.ftl")))
        .with_locale((langid!("nb"), include_str!("../assets/i18n/nb.ftl")))
        .with_locale((langid!("sv"), include_str!("../assets/i18n/sv.ftl")))
        .with_locale((langid!("da"), include_str!("../assets/i18n/da.ftl")))
}

/// Entry point for the web application.
/// Spawns a future for the main async function to run and wait for it to finish.
fn main() {
    dioxus::logger::init(Level::INFO).expect("unable to init logger");
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    set_body_classes(&format!("{} {}", LT_TEXT_CLASSES, DT_TEXT_CLASSES));
    use_init_i18n(i18n_config);

    let mut storage_state =
        use_storage::<LocalStorage, CalcState>(STORAGE_KEY.to_string(), CalcState::default);
    let mut initialized_from_storage = use_signal(|| false);

    if !*initialized_from_storage.read() {
        *STATE.write() = storage_state.read().clone();
        *initialized_from_storage.write() = true;
    }

    use_effect(move || {
        let current_state = STATE.read().clone();
        if *storage_state.read() != current_state {
            *storage_state.write() = current_state;
        }
    });

    // invalidate commit hash if it doesn't match in state
    if get_commit_hash() != STATE.read().commit_hash {
        let mut new_state = STATE.read().clone();
        new_state.commit_hash = get_commit_hash();
        *STATE.write() = new_state;
    }
    let mut i18n = i18n();
    i18n.set_language(STATE.read().language.into());
    apply(&STATE.read().theme);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: APP_CSS }
        document::Link { rel: "stylesheet", href: EBC_CSS }
        document::Link { rel: "stylesheet", href: FONTS_CSS }
        document::Title { {t!("title")} }

        div { class: "mx-auto min-h-screen max-w-5xl px-4 py-6 {LT_TEXT_CLASSES} {DT_TEXT_CLASSES}",
            div { class: "flex flex-col gap-6",
                Router::<Route> {}
                Footer {}
            }
        }
    }
}
