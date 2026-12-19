//! Renders components on the host with dioxus-ssr, so the markup code runs under the tests.
use crate::common::prelude::*;
use crate::components::prelude::*;
use dioxus::prelude::*;
use dioxus_i18n::prelude::*;

/// Renders `$component` with the given props inside an i18n context and returns the HTML.
macro_rules! render {
    ($component:ident $(, $prop:ident = $value:expr)* $(,)?) => {{
        fn harness() -> Element {
            use_init_i18n(crate::i18n_config);
            rsx! { $component { $($prop: $value,)* } }
        }
        let mut dom = VirtualDom::new(harness);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }};
}

#[test]
fn water_calculator_renders_default_results() {
    let html = render!(WaterCalculator);
    assert!(html.contains("Ca"));
    assert!(html.contains("mg/l"));
}

#[test]
fn calculators_render_with_default_state() {
    assert!(!render!(AlcoholCalculator).is_empty());
    assert!(!render!(BrewhouseEfficiencyCalculator).is_empty());
    assert!(!render!(CarbonationCalculator).is_empty());
    assert!(!render!(BeerColorCalculator).is_empty());
    assert!(!render!(ColorConversionCalculator).is_empty());
    assert!(!render!(IbuCalculator).is_empty());
}

#[test]
fn pickers_and_switchers_render() {
    assert!(!render!(GravityPicker).is_empty());
    assert!(!render!(GravityUnitPicker).is_empty());
    assert!(!render!(LanguageSwitcher).is_empty());
    assert!(!render!(Footer).is_empty());
}

#[test]
fn display_components_render_their_props() {
    assert!(!render!(EbcColorDisplay, ebc = 12.0).is_empty());
    assert!(!render!(ShowUnits, gravity = Gravity::Plato(12.0)).is_empty());
}
