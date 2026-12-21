//! Fires events at components rendered on the host, so the event handlers run under the tests.
use std::any::Any;
use std::rc::Rc;

use dioxus::core::{ElementId, Event, Mutation, Mutations};
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedMouseData,
    set_event_converter,
};
use dioxus_i18n::prelude::*;

use crate::STATE;
use crate::common::prelude::*;
use crate::components::prelude::*;
use crate::components::update_state;

/// A rendered component whose event listeners can be fired in document order.
struct Page {
    dom: VirtualDom,
    listeners: Vec<(String, ElementId)>,
}

impl Page {
    fn new(root: fn() -> Element) -> Self {
        Self::seeded(root, |_| {})
    }

    /// Like `new`, with the state edited before the first render.
    fn seeded(root: fn() -> Element, seed: impl FnOnce(&mut CalcState)) -> Self {
        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let mut dom = VirtualDom::new(root);
        dom.in_runtime(|| update_state(seed));
        let mut mutations = Mutations::default();
        dom.rebuild(&mut mutations);
        let listeners = mutations
            .edits
            .into_iter()
            .filter_map(|edit| match edit {
                Mutation::NewEventListener { name, id } => Some((name, id)),
                _ => None,
            })
            .collect();
        Page { dom, listeners }
    }

    fn fire(&mut self, listener: usize, value: &str) {
        let (name, id) = self.listeners[listener].clone();
        let payload: Box<dyn Any> = if name == "click" {
            Box::new(SerializedMouseData::default())
        } else {
            Box::new(SerializedFormData::new(value.to_string(), vec![]))
        };
        let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(payload));
        self.dom
            .runtime()
            .handle_event(&name, Event::new(data, true), id);
    }

    fn state(&self) -> CalcState {
        self.dom.in_runtime(|| STATE.read().clone())
    }
}

fn ibu_page() -> Element {
    use_init_i18n(crate::i18n_config);
    rsx! { IbuCalculator {} }
}

fn brewhouse_page() -> Element {
    use_init_i18n(crate::i18n_config);
    rsx! { BrewhouseEfficiencyCalculator {} }
}

fn color_page() -> Element {
    use_init_i18n(crate::i18n_config);
    rsx! { BeerColorCalculator {} }
}

fn seed(state: &mut CalcState) {
    state.ibu.add_hops();
    state.grain.add_malt();
}

/// Values a handler may receive: numbers, unit keys and nonsense.
const SWEEP: [&str; 9] = ["7", "0", "-4", "1e9", "abc", "plato", "brix", "g", "whole"];

/// Fires every listener of the page with every value. The handlers must not panic and must keep
/// the numbers inside their limits.
fn sweep(root: fn() -> Element) {
    let count = Page::seeded(root, seed).listeners.len();
    for listener in 0..count {
        for value in SWEEP {
            let mut page = Page::seeded(root, seed);
            page.fire(listener, value);
            let state = page.state();
            assert!((1.0..=600.0).contains(&state.ibu.boiling));
            assert!(
                state
                    .ibu
                    .hops
                    .iter()
                    .all(|h| h.boil_time <= state.ibu.boiling)
            );
        }
    }
}

#[test]
fn ibu_inputs_update_the_state() {
    let mut page = Page::seeded(ibu_page, seed);
    assert_eq!(page.listeners.len(), 13);
    page.fire(7, "14.5");
    page.fire(9, "45");
    page.fire(10, "30");
    page.fire(11, "10");
    page.fire(12, "90");
    let state = page.state();
    assert_eq!(state.original_gravity.value(), 14.5);
    assert_eq!(state.ibu.boiling, 45.0);
    assert_eq!(state.ibu.volume, 30.0);
    assert_eq!(state.ibu.flameout, 10.0);
    assert_eq!(state.ibu.flameout_temp, 90.0);
    assert_eq!(state.ibu.hops[0].boil_time, 45.0);
}

#[test]
fn ibu_gravity_unit_switch_converts_both_gravities() {
    let mut page = Page::seeded(ibu_page, seed);
    page.fire(8, "plato");
    let state = page.state();
    assert!(matches!(state.original_gravity, Gravity::Plato(_)));
    assert!(matches!(state.final_gravity, Gravity::Plato(_)));
}

#[test]
fn hops_can_be_added_edited_and_removed() {
    let mut page = Page::seeded(ibu_page, seed);
    page.fire(3, "whole");
    page.fire(4, "12");
    page.fire(5, "9");
    page.fire(6, "20");
    let hop = page.state().ibu.hops[0].clone();
    assert!(matches!(hop.form, HopsForm::Whole));
    assert_eq!((hop.amount, hop.alpha, hop.boil_time), (12.0, 9.0, 20.0));
    page.fire(1, "");
    assert_eq!(page.state().ibu.hops.len(), 2);
    page.fire(2, "");
    assert_eq!(page.state().ibu.hops.len(), 1);
}

#[test]
fn every_ibu_input_survives_odd_values() {
    sweep(ibu_page);
}

#[test]
fn brewhouse_inputs_update_the_state() {
    let mut page = Page::new(brewhouse_page);
    assert_eq!(page.listeners.len(), 14);
    page.fire(1, "6.5");
    page.fire(2, "g");
    page.fire(3, "13");
    page.fire(5, "30");
    page.fire(7, "");
    page.fire(8, "70");
    page.fire(9, "14");
    page.fire(11, "25");
    page.fire(13, "");
    let state = page.state();
    let b = &state.brewhouse;
    assert_eq!(b.grain_mass, 6.5);
    assert!(matches!(b.grain_mass_unit, MassUnit::Gram));
    assert_eq!(state.original_gravity.value(), 13.0);
    assert_eq!(b.wort_volume, 30.0);
    assert!(matches!(
        b.volume_measured_at,
        VolumeMeasuredAt::TwentyDegreesCelsius
    ));
    let m = &b.grain_mass_from_brewhouse;
    assert_eq!(m.brewhouse_efficiency, 70.0);
    assert_eq!(m.original_gravity.value(), 14.0);
    assert_eq!(m.wort_volume, 25.0);
    assert!(matches!(
        m.volume_measured_at,
        VolumeMeasuredAt::TwentyDegreesCelsius
    ));
}

#[test]
fn brewhouse_unit_switches_and_radio_buttons() {
    let mut page = Page::new(brewhouse_page);
    page.fire(4, "plato");
    page.fire(10, "plato");
    page.fire(6, "");
    page.fire(12, "");
    let state = page.state();
    assert!(matches!(state.original_gravity, Gravity::Plato(_)));
    assert!(matches!(state.final_gravity, Gravity::Plato(_)));
    assert!(matches!(
        state.brewhouse.grain_mass_from_brewhouse.original_gravity,
        Gravity::Plato(_)
    ));
    assert!(matches!(
        state.brewhouse.volume_measured_at,
        VolumeMeasuredAt::HundredDegreesCelsius
    ));
    assert!(matches!(
        state.brewhouse.grain_mass_from_brewhouse.volume_measured_at,
        VolumeMeasuredAt::HundredDegreesCelsius
    ));
}

#[test]
fn every_brewhouse_input_survives_odd_values() {
    sweep(brewhouse_page);
}

#[test]
fn color_inputs_update_the_state() {
    let mut page = Page::seeded(color_page, seed);
    assert_eq!(page.listeners.len(), 9);
    page.fire(2, "plato");
    page.fire(1, "15");
    page.fire(3, "45");
    page.fire(6, "2.5");
    page.fire(7, "g");
    page.fire(8, "120");
    let state = page.state();
    assert_eq!(state.original_gravity.value(), 15.0);
    assert!(matches!(state.original_gravity, Gravity::Plato(_)));
    assert_eq!(state.ibu.boiling, 45.0);
    let malt = &state.grain.malt[0];
    assert_eq!(malt.amount, 2.5);
    assert!(matches!(malt.mass_unit, MassUnit::Gram));
    assert_eq!(malt.color, 120.0);
}

#[test]
fn malt_can_be_added_and_removed() {
    let mut page = Page::seeded(color_page, seed);
    page.fire(4, "");
    assert_eq!(page.state().grain.malt.len(), 2);
    page.fire(5, "");
    assert_eq!(page.state().grain.malt.len(), 1);
}

#[test]
fn every_color_input_survives_odd_values() {
    sweep(color_page);
}
