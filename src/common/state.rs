//! This module contains the state of the application.
use crate::common::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct CalcState {
    /// Theme id, or [`SYSTEM`]. Older states stored `Light`/`Dark`; they still resolve, see `resolve`.
    #[serde(default = "default_theme")]
    pub theme: String,
    pub language: Language,
    pub original_gravity: Gravity,
    pub final_gravity: Gravity,
    pub ibu: Ibu,
    pub grain: Grain,
    pub brewhouse: Brewhouse,
    pub color_conversion: ColorConversion,
    #[serde(default)]
    pub carbonation: Carbonation,
    #[serde(default = "default_water")]
    pub water: WaterInput,
    pub commit_hash: String,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Carbonation {
    pub batch_volume: f64,
    pub target_co2: f64,
    pub spunding_temperature: f64,
    pub vessel_pressure: f64,
    pub co2_temperature: f64,
}

impl Default for Carbonation {
    fn default() -> Self {
        Carbonation {
            batch_volume: 23.0,
            target_co2: 4.5,
            spunding_temperature: 20.0,
            vessel_pressure: 1.0,
            co2_temperature: 20.0,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Ibu {
    pub boiling: f64,
    pub volume: f64,
    pub flameout: f64,
    pub flameout_temp: f64,
    pub hops: Vec<Hops>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Grain {
    pub malt: Vec<Malt>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum HopsForm {
    Whole,
    Pellets,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Hops {
    pub form: HopsForm,
    pub amount: f64,
    pub alpha: f64,
    pub boil_time: f64,
    pub ibu: f64,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Malt {
    pub amount: f64,
    pub mass_unit: MassUnit,
    pub color: f64,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum MassUnit {
    Kilogram,
    Gram,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub enum VolumeMeasuredAt {
    HundredDegreesCelsius,
    TwentyDegreesCelsius,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Brewhouse {
    pub grain_mass: f64,
    pub grain_mass_unit: MassUnit,
    pub volume_measured_at: VolumeMeasuredAt,
    pub wort_volume: f64,
    pub grain_mass_from_brewhouse: GrainMassFromBrewhouse,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct GrainMassFromBrewhouse {
    pub original_gravity: Gravity,
    pub wort_volume: f64,
    pub volume_measured_at: VolumeMeasuredAt,
    pub brewhouse_efficiency: f64,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct ColorConversion {
    pub color: ColorUnit,
}

fn default_theme() -> String {
    SYSTEM.to_string()
}

fn default_water() -> WaterInput {
    WaterInput {
        volume_l: 20.0,
        lactic_percent: 80.0,
        ..Default::default()
    }
}

impl Default for CalcState {
    fn default() -> Self {
        CalcState {
            theme: default_theme(),
            language: get_preferred_language(),
            original_gravity: Gravity::Brix(12.0),
            final_gravity: Gravity::Brix(6.0),
            ibu: Ibu {
                boiling: 90.0,
                volume: 50.0,
                flameout: 5.0,
                flameout_temp: 85.0,
                hops: vec![],
            },
            grain: Grain { malt: vec![] },
            brewhouse: Brewhouse {
                volume_measured_at: VolumeMeasuredAt::HundredDegreesCelsius,
                grain_mass: 5.0,
                grain_mass_unit: MassUnit::Kilogram,
                wort_volume: 28.0,
                grain_mass_from_brewhouse: GrainMassFromBrewhouse {
                    original_gravity: Gravity::Brix(12.0),
                    wort_volume: 28.0,
                    volume_measured_at: VolumeMeasuredAt::HundredDegreesCelsius,
                    brewhouse_efficiency: 65.6,
                },
            },
            color_conversion: ColorConversion {
                color: ColorUnit::Ebc(12.0),
            },
            carbonation: Carbonation::default(),
            water: default_water(),
            commit_hash: String::new(),
        }
    }
}

impl HopsForm {
    pub fn translator_key(&self) -> String {
        match self {
            HopsForm::Whole => "whole".to_string(),
            HopsForm::Pellets => "pellets".to_string(),
        }
    }
}

impl From<String> for HopsForm {
    fn from(value: String) -> Self {
        match value.as_str() {
            "whole" => HopsForm::Whole,
            "pellets" => HopsForm::Pellets,
            _ => HopsForm::Whole,
        }
    }
}

impl MassUnit {
    pub fn translator_key(&self) -> String {
        match self {
            MassUnit::Kilogram => "kg".to_string(),
            MassUnit::Gram => "g".to_string(),
        }
    }
}

impl From<String> for MassUnit {
    fn from(value: String) -> Self {
        match value.as_str() {
            "kg" => MassUnit::Kilogram,
            "g" => MassUnit::Gram,
            _ => MassUnit::Kilogram,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hops_form_parses_known_values_and_falls_back_to_whole() {
        assert!(matches!(
            HopsForm::from("pellets".to_string()),
            HopsForm::Pellets
        ));
        assert!(matches!(
            HopsForm::from("whole".to_string()),
            HopsForm::Whole
        ));
        assert!(matches!(
            HopsForm::from("unknown".to_string()),
            HopsForm::Whole
        ));
        assert_eq!(HopsForm::Pellets.translator_key(), "pellets");
        assert_eq!(HopsForm::Whole.translator_key(), "whole");
    }

    #[test]
    fn mass_unit_parses_known_values_and_falls_back_to_kilogram() {
        assert!(matches!(MassUnit::from("g".to_string()), MassUnit::Gram));
        assert!(matches!(
            MassUnit::from("kg".to_string()),
            MassUnit::Kilogram
        ));
        assert!(matches!(
            MassUnit::from("lb".to_string()),
            MassUnit::Kilogram
        ));
        assert_eq!(MassUnit::Gram.translator_key(), "g");
        assert_eq!(MassUnit::Kilogram.translator_key(), "kg");
    }

    #[test]
    fn carbonation_defaults_are_the_documented_values() {
        let c = Carbonation::default();
        assert_eq!(c.batch_volume, 23.0);
        assert_eq!(c.target_co2, 4.5);
        assert_eq!(c.spunding_temperature, 20.0);
        assert_eq!(c.vessel_pressure, 1.0);
        assert_eq!(c.co2_temperature, 20.0);
    }

    #[test]
    fn default_theme_is_system() {
        assert_eq!(default_theme(), SYSTEM);
    }

    #[test]
    fn default_water_uses_20_litres_and_80_percent_lactic_acid() {
        let water = default_water();
        assert_eq!(water.volume_l, 20.0);
        assert_eq!(water.lactic_percent, 80.0);
    }
}
