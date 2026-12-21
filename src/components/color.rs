use crate::STATE;
use crate::common::prelude::*;
use crate::components::prelude::*;
use dioxus::prelude::*;
use dioxus_i18n::t;

#[component]
pub fn BeerColorCalculator() -> Element {
    let ebc = calculate_ebc(
        &STATE.read().original_gravity,
        &STATE.read().grain.malt,
        STATE.read().ibu.boiling,
    );
    rsx! {
        Fragment {
            Header { active: Route::BeerColorCalculator }
            div { class: "flex flex-col gap-4",
                div { class: TITLE_CLASS, {t!("color_calculator")} }
                div { class: "flex flex-col gap-4 {CARD_CLASS}",
                    div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                        div { {t!("original_gravity")} }
                        input {
                        class: INPUT_CLASS,
                        r#type: "number",
                        min: ".1",
                        max: "40",
                        step: ".1",
                        value: format!("{:.1}", STATE.read().original_gravity.value()),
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
                        div { {t!("boiling_time")} }
                        input {
                        class: INPUT_CLASS,
                        r#type: "number",
                        min: "1",
                        max: "600",
                        step: "1",
                        value: format!("{:.0}", STATE.read().ibu.boiling),
                        onchange: move |evt| {
                            if let Ok(value) = evt.value().parse::<f64>() {
                                update_state(|state| state.ibu.set_boiling(value));
                            }
                        },
                        }
                        div { {t!("minutes")} }
                    }
                }
                MaltAdder {}
                EbcColorDisplay { ebc }
            }
        }
    }
}

#[component]
fn MaltAdder() -> Element {
    let malts = STATE.read().grain.malt.clone();
    rsx! {
        div { class: "flex flex-col gap-4 {CARD_CLASS}",
            {
                malts.iter().enumerate().map(|(idx, grain)| {
                    rsx! {
                        div { key: "malt-{idx}", class: "flex flex-col gap-4",
                            div { class: "flex flex-row gap-4 items-baseline flex-wrap",
                                div { {format!("{} #{}", t!("malt"), idx + 1)} }
                                button {
                                    class: BUTTON_DANGER_CLASS,
                                    onclick: move |_| {
                                        update_state(|state| state.grain.remove_malt(idx));
                                    },
                                    "X"
                                }
                            }
                            div { class: "flex flex-row items-baseline gap-4",
                                div { {t!("mass")} }
                                input {
                                    class: INPUT_CLASS,
                                    r#type: "number",
                                    min: "0",
                                    max: "100000",
                                    step: ".1",
                                    value: format!("{:.1}", grain.amount),
                                    onchange: move |evt| {
                                        if let Ok(value) = evt.value().parse::<f64>() {
                                            update_state(|state| state.grain.set_malt_amount(idx, value));
                                        }
                                    },
                                }
                            }
                            div { class: "flex flex-row items-baseline gap-4",
                                div { {t!("mass_unit")} }
                                select {
                                    class: SELECT_CLASS,
                                    onchange: move |evt| {
                                        let unit: MassUnit = evt.value().into();
                                        update_state(|state| state.grain.set_malt_unit(idx, unit));
                                    },
                                    {[MassUnit::Kilogram, MassUnit::Gram].iter().map(|unit| rsx! {
                                        option {
                                            value: "{unit.translator_key()}",
                                            key: "{unit.translator_key()}",
                                            selected: {unit == &grain.mass_unit},
                                            {t!(&unit.translator_key())}
                                        }
                                    })}
                                }
                            }
                            div { class: "flex flex-row items-baseline gap-4",
                                div { {t!("color_ebc")} }
                                input {
                                    class: INPUT_CLASS,
                                    r#type: "number",
                                    min: "1",
                                    max: "10000",
                                    step: "1",
                                    value: format!("{:.0}", grain.color),
                                    onchange: move |evt| {
                                        if let Ok(value) = evt.value().parse::<f64>() {
                                            update_state(|state| state.grain.set_malt_color(idx, value));
                                        }
                                    },
                                }
                            }
                        }
                    }
                })
            }
            div { class: "mr-auto",
                button {
                    class: BUTTON_PRIMARY_CLASS,
                    onclick: move |_| {
                        update_state(|state| state.grain.add_malt());
                    },
                    {t!("add_malt")}
                }
            }
        }
    }
}

#[component]
pub fn EbcColorDisplay(ebc: f64) -> Element {
    let ebc_value = ebc.round() as i32;
    let class_name = if ebc_value < 100 {
        format!("ebc-{}", ebc_value.max(0))
    } else {
        "ebc-100".to_string()
    };
    rsx! {
        div { class: "flex flex-row gap-4 items-baseline {CARD_CLASS}",
            div { class: "my-auto grow", strong { {format!("{} EBC", ebc_value)} } }
            div { class: "{class_name} grow", style: "height: 100px" }
        }
    }
}
