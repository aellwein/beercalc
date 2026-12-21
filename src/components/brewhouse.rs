use crate::STATE;
use crate::common::prelude::*;
use crate::components::prelude::*;
use dioxus::prelude::*;
use dioxus_i18n::t;

#[component]
pub fn BrewhouseEfficiencyCalculator() -> Element {
    let state = STATE.read().clone();
    let eff = calculate_brewhouse_efficiency(&state.original_gravity, &state.brewhouse);
    let gm = calculate_grain_mass_from_brewhouse(&state.brewhouse.grain_mass_from_brewhouse);

    rsx! {
        Fragment {
            Header { active: Route::BrewhouseEfficiencyCalculator }
            div { class: "flex flex-col gap-4",
                div { class: TITLE_CLASS, {t!("brewhouse_calculator")} }
                div { class: "flex flex-row gap-4 flex-wrap",
                    div { class: "flex flex-col gap-4 items-baseline grow {CARD_CLASS}",
                    div { class: SECTION_TITLE_CLASS, {t!("brewhouse_efficiency")} }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("grain_mass")} }
                        input {
                            class: INPUT_CLASS,
                            r#type: "number",
                            min: ".1",
                            max: "100000",
                            step: ".1",
                            value: format!("{:.1}", state.brewhouse.grain_mass),
                            onchange: move |evt| {
                                if let Ok(value) = evt.value().parse::<f64>() {
                                    update_state(|state| state.brewhouse.set_grain_mass(value));
                                }
                            },
                        }
                        select {
                            class: SELECT_CLASS,
                            onchange: move |evt| {
                                let unit: MassUnit = evt.value().into();
                                update_state(|state| state.brewhouse.grain_mass_unit = unit);
                            },
                            {[MassUnit::Kilogram, MassUnit::Gram].iter().map(|unit| rsx! {
                                option {
                                    value: "{unit.translator_key()}",
                                    key: "{unit.translator_key()}",
                                    selected: {unit == &STATE.read().brewhouse.grain_mass_unit},
                                    {t!(&unit.translator_key())}
                                }
                            })}
                        }
                    }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("original_gravity")} }
                        input {
                            class: INPUT_CLASS,
                            r#type: "number",
                            min: ".1",
                            max: "60",
                            step: ".1",
                            value: format!("{:.1}", state.original_gravity.value()),
                            onchange: move |evt| {
                                if let Ok(value) = evt.value().parse::<f64>() {
                                    update_state(|state| state.set_original_gravity(value));
                                }
                            },
                        }
                        select {
                            class: SELECT_CLASS,
                            onchange: move |evt| {
                                let unit = evt.value();
                                update_state(|state| state.switch_gravity_unit(&unit));
                            },
                            {[Gravity::Plato(0.0), Gravity::Brix(0.0)].iter().map(|g| rsx! {
                                option {
                                    value: "{g.translator_key()}",
                                    key: "{g.translator_key()}",
                                    selected: {matches!((&STATE.read().original_gravity, g), (Gravity::Plato(_), Gravity::Plato(_)) | (Gravity::Brix(_), Gravity::Brix(_)))},
                                    {t!(&g.translator_key())}
                                }
                            })}
                        }
                    }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("wort_volume")} }
                        input {
                            class: INPUT_CLASS,
                            r#type: "number",
                            min: ".1",
                            max: "1000",
                            step: ".1",
                            value: format!("{:.1}", state.brewhouse.wort_volume),
                            onchange: move |evt| {
                                if let Ok(value) = evt.value().parse::<f64>() {
                                    update_state(|state| state.brewhouse.set_wort_volume(value));
                                }
                            },
                        }
                        div { {t!("liter")} }
                    }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("volume_measured_at")} }
                        label {
                            input {
                                r#type: "radio",
                                class: "",
                                name: "vma",
                                checked: matches!(state.brewhouse.volume_measured_at, VolumeMeasuredAt::HundredDegreesCelsius),
                                onchange: move |_| {
                                    update_state(|state| {
                                        state.brewhouse.volume_measured_at =
                                            VolumeMeasuredAt::HundredDegreesCelsius;
                                    });
                                },
                            }
                            " 100 °C"
                        }
                        label {
                            input {
                                r#type: "radio",
                                class: "",
                                name: "vma",
                                checked: matches!(state.brewhouse.volume_measured_at, VolumeMeasuredAt::TwentyDegreesCelsius),
                                onchange: move |_| {
                                    update_state(|state| {
                                        state.brewhouse.volume_measured_at =
                                            VolumeMeasuredAt::TwentyDegreesCelsius;
                                    });
                                },
                            }
                            " 20 °C"
                        }
                    }
                    div { strong { {format!("{}: {:.1} %", t!("brewhouse_efficiency"), eff)} } }
                    }

                    div { class: "flex flex-col gap-4 items-baseline grow {CARD_CLASS}",
                    div { class: SECTION_TITLE_CLASS, {t!("grain_mass_relative_to_brewhouse_efficiency")} }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("brewhouse_efficiency")} }
                        input {
                            class: INPUT_CLASS,
                            r#type: "number",
                            min: ".1",
                            max: "100",
                            step: ".1",
                            value: format!(
                                "{:.1}",
                                state.brewhouse.grain_mass_from_brewhouse.brewhouse_efficiency
                            ),
                            onchange: move |evt| {
                                if let Ok(value) = evt.value().parse::<f64>() {
                                    update_state(|state| {
                                        state.brewhouse.grain_mass_from_brewhouse
                                            .set_brewhouse_efficiency(value);
                                    });
                                }
                            },
                        }
                        "%"
                    }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("original_gravity")} }
                        input {
                            class: INPUT_CLASS,
                            r#type: "number",
                            min: ".1",
                            max: "60",
                            step: ".1",
                            value: format!(
                                "{:.1}",
                                state
                                    .brewhouse
                                    .grain_mass_from_brewhouse
                                    .original_gravity
                                    .value()
                            ),
                            onchange: move |evt| {
                                if let Ok(value) = evt.value().parse::<f64>() {
                                    update_state(|state| {
                                        state.brewhouse.grain_mass_from_brewhouse
                                            .set_original_gravity(value);
                                    });
                                }
                            },
                        }
                        select {
                            class: SELECT_CLASS,
                            onchange: move |evt| {
                                let unit = evt.value();
                                update_state(|state| {
                                    state.brewhouse.grain_mass_from_brewhouse
                                        .switch_gravity_unit(&unit);
                                });
                            },
                            {[Gravity::Plato(0.0), Gravity::Brix(0.0)].iter().map(|g| rsx! {
                                option {
                                    value: "{g.translator_key()}",
                                    key: "{g.translator_key()}",
                                    selected: {matches!((&state.brewhouse.grain_mass_from_brewhouse.original_gravity, g), (Gravity::Plato(_), Gravity::Plato(_)) | (Gravity::Brix(_), Gravity::Brix(_)))},
                                    {t!(&g.translator_key())}
                                }
                            })}
                        }
                    }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("wort_volume")} }
                        input {
                            class: INPUT_CLASS,
                            r#type: "number",
                            min: ".1",
                            max: "1000",
                            step: ".1",
                            value: format!(
                                "{:.1}",
                                state.brewhouse.grain_mass_from_brewhouse.wort_volume
                            ),
                            onchange: move |evt| {
                                if let Ok(value) = evt.value().parse::<f64>() {
                                    update_state(|state| {
                                        state.brewhouse.grain_mass_from_brewhouse
                                            .set_wort_volume(value);
                                    });
                                }
                            },
                        }
                        div { {t!("liter")} }
                    }
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("volume_measured_at")} }
                        label {
                            input {
                                r#type: "radio",
                                class: "",
                                name: "vma2",
                                checked: matches!(state.brewhouse.grain_mass_from_brewhouse.volume_measured_at, VolumeMeasuredAt::HundredDegreesCelsius),
                                onchange: move |_| {
                                    update_state(|state| {
                                        state.brewhouse.grain_mass_from_brewhouse.volume_measured_at =
                                            VolumeMeasuredAt::HundredDegreesCelsius;
                                    });
                                },
                            }
                            " 100 °C"
                        }
                        label {
                            input {
                                r#type: "radio",
                                class: "",
                                name: "vma2",
                                checked: matches!(state.brewhouse.grain_mass_from_brewhouse.volume_measured_at, VolumeMeasuredAt::TwentyDegreesCelsius),
                                onchange: move |_| {
                                    update_state(|state| {
                                        state.brewhouse.grain_mass_from_brewhouse.volume_measured_at =
                                            VolumeMeasuredAt::TwentyDegreesCelsius;
                                    });
                                },
                            }
                            " 20 °C"
                        }
                    }
                    div { strong { {format!("{}: {:.1} {}", t!("grain_mass"), gm, t!("kg"))} } }
                    }
                }
            }
        }
    }
}
