#![allow(dead_code)]
//! This module contains functions for various calculations related to brewing.
use crate::common::prelude::*;
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

pub fn brix_to_plato(brix: f64) -> f64 {
    brix / 1.03
}

pub fn plato_to_brix(plato: f64) -> f64 {
    plato * 1.03
}

pub fn plato_to_sg(plato: f64) -> f64 {
    1.0 + (plato / (258.6 - ((plato / 258.2) * 227.1)))
}

pub fn sg_to_plato(sg: f64) -> f64 {
    668.72 * sg - 463.37 - 205.347 * sg.powi(2)
}

pub fn sg_to_brix(sg: f64) -> f64 {
    plato_to_brix(sg_to_plato(sg))
}

pub fn brix_to_sg(brix: f64) -> f64 {
    plato_to_sg(brix_to_plato(brix))
}

pub fn oechsle_to_brix(oechsle: f64) -> f64 {
    sg_to_brix(oechsle_to_sg(oechsle))
}

pub fn brix_to_oechsle(brix: f64) -> f64 {
    sg_to_oechsle(brix_to_sg(brix))
}

pub fn oechsle_to_sg(oechsle: f64) -> f64 {
    1.0 + oechsle / 1000.0
}

pub fn oechsle_to_plato(oechsle: f64) -> f64 {
    brix_to_plato(oechsle_to_brix(oechsle))
}

pub fn plato_to_oechsle(plato: f64) -> f64 {
    brix_to_oechsle(plato_to_brix(plato))
}

pub fn sg_to_oechsle(sg: f64) -> f64 {
    (sg - 1.0) * 1000.0
}

#[derive(Clone, PartialEq)]
pub struct AlcCalcResult {
    pub apparent_extract: f64,
    pub real_extract: f64,
    pub apparent_attenuation: f64,
    pub real_attenuation: f64,
    pub alcohol_by_weight: f64,
    pub alcohol_by_volume: f64,
}

pub fn calc_apparent_extract_sg(
    original_gravity: &Gravity,
    final_gravity: &Gravity,
) -> Result<f64> {
    let og_plato = original_gravity.to_plato().value();
    let fg_brix = final_gravity.to_brix().value();

    if og_plato == 0.0 {
        return Err(anyhow!("original gravity is zero"));
    }

    let apparent_extract_sg = 1.001843
        - 0.002318474 * og_plato
        - 0.000007775 * og_plato.powi(2)
        - 0.000000034 * og_plato.powi(3)
        + 0.00574 * fg_brix
        + 0.00003344 * fg_brix.powi(2)
        + 0.000000086 * fg_brix.powi(3);

    if apparent_extract_sg <= 0.0 {
        return Err(anyhow!("apparent extract is less or equal zero"));
    }
    Ok(apparent_extract_sg)
}

pub fn calc_apparent_extract_sg_terrill(
    original_gravity: &Gravity,
    final_gravity: &Gravity,
) -> Result<f64> {
    let og_plato = original_gravity.to_plato().value();
    let fg_plato = final_gravity.to_plato().value();
    if og_plato == 0.0 {
        return Err(anyhow!("original gravity is zero"));
    }
    if og_plato <= fg_plato {
        return Err(anyhow!(
            "original gravity is less or equal than final gravity"
        ));
    }
    let result = 1.0000 - 0.00085683 * og_plato + 0.0034941 * fg_plato;
    if result <= 0.0 {
        return Err(anyhow!("apparent extract is less or equal zero"));
    }
    Ok(result)
}

pub fn calc_real_extract(original_gravity: &Gravity, apparent_extract_plato: f64) -> Result<f64> {
    let result = 0.1808 * original_gravity.to_plato().value() + 0.8192 * apparent_extract_plato;
    match result {
        r if r <= 0.0 => Err(anyhow!("real extract is less or equal zero")),
        r if r >= 100.0 => Err(anyhow!("real extract is greater or equal 100")),
        _ => Ok(result),
    }
}

pub fn calc_apparent_attenuation(
    original_gravity: &Gravity,
    apparent_extract_plato: f64,
) -> Result<f64> {
    let og_plato = original_gravity.to_plato().value();
    if og_plato == 0.0 {
        return Err(anyhow!("original gravity is zero"));
    }
    let result = (1.0 - apparent_extract_plato / og_plato) * 100.0;
    match result {
        r if r <= 0.0 => Err(anyhow!("apparent attenuation is less or equal zero")),
        r if r >= 100.0 => Err(anyhow!("apparent attenuation is greater or equal 100")),
        _ => Ok(result),
    }
}

pub fn calc_real_attenuation(original_gravity: &Gravity, real_extract_plato: f64) -> Result<f64> {
    let og_plato = original_gravity.to_plato().value();
    if og_plato == 0.0 {
        return Err(anyhow!("original gravity is zero"));
    }
    Ok((1.0 - real_extract_plato / og_plato) * 100.0)
}

pub fn calc_alcohol_by_weight(original_gravity: &Gravity, real_extract_plato: f64) -> Result<f64> {
    let og_plato = original_gravity.to_plato().value();
    if og_plato == 0.0 {
        return Err(anyhow!("original gravity is zero"));
    }
    if (og_plato - real_extract_plato) <= 0.0 {
        return Err(anyhow!("gravity difference is less or equal zero"));
    }
    let div = 2.0665 - (0.010665 * og_plato);
    if div <= 0.0 {
        return Err(anyhow!("division by zero"));
    }
    Ok((og_plato - real_extract_plato) / div)
}

pub fn calc_alcohol_by_volume(original_gravity: &Gravity, real_extract_plato: f64) -> Result<f64> {
    let og_plato = original_gravity.to_plato().value();
    if og_plato == 0.0 {
        return Err(anyhow!("original gravity is zero"));
    }
    if (og_plato - real_extract_plato) <= 0.0 {
        return Err(anyhow!("gravity difference is less or equal zero"));
    }
    let div = 2.0665 - (0.010665 * og_plato);
    if div <= 0.0 {
        return Err(anyhow!("division by zero"));
    }
    Ok(1.0 / 0.79 * (og_plato - real_extract_plato) / div)
}

pub fn calc_alcohol_standard_equation(
    original_gravity: &Gravity,
    final_gravity: &Gravity,
) -> Result<AlcCalcResult> {
    let apparent_extract_plato = if matches!(original_gravity, Gravity::Brix(_)) {
        // refractometer method is used here with SG conversion from Brix units
        let apparent_extract_sg = calc_apparent_extract_sg(original_gravity, final_gravity)?;
        sg_to_plato(apparent_extract_sg)
    } else if matches!(final_gravity, Gravity::Plato(_)) {
        // standard method for calculation with Plato units
        final_gravity.to_plato().value()
    } else {
        // calculation not possible for this combination of units
        return Err(anyhow!("calculation not possible"));
    };
    let real_extract_plato = calc_real_extract(original_gravity, apparent_extract_plato)?;
    let apparent_attenuation_plato =
        calc_apparent_attenuation(original_gravity, apparent_extract_plato)?;
    let real_attenuation_plato = calc_real_attenuation(original_gravity, real_extract_plato)?;
    let alcohol_by_weight = calc_alcohol_by_weight(original_gravity, real_extract_plato)?;
    let alcohol_by_volume = calc_alcohol_by_volume(original_gravity, real_extract_plato)?;

    Ok(AlcCalcResult {
        apparent_extract: apparent_extract_plato,
        real_extract: real_extract_plato,
        apparent_attenuation: apparent_attenuation_plato,
        real_attenuation: real_attenuation_plato,
        alcohol_by_weight,
        alcohol_by_volume,
    })
}

pub fn calc_alcohol_terrill_equation(
    original_gravity: &Gravity,
    final_gravity: &Gravity,
) -> Result<AlcCalcResult> {
    if !matches!(original_gravity, Gravity::Brix(_)) {
        return Err(anyhow!("this equation requires Brix units"));
    }
    let apparent_extract_sg = calc_apparent_extract_sg_terrill(original_gravity, final_gravity)?;
    let apparent_extract_plato = sg_to_plato(apparent_extract_sg);
    let real_extract_plato = calc_real_extract(original_gravity, apparent_extract_plato)?;
    let apparent_attenuation_plato =
        calc_apparent_attenuation(original_gravity, apparent_extract_plato)?;
    let real_attenuation_plato = calc_real_attenuation(original_gravity, real_extract_plato)?;
    let alcohol_by_weight = calc_alcohol_by_weight(original_gravity, real_extract_plato)?;
    let alcohol_by_volume = calc_alcohol_by_volume(original_gravity, real_extract_plato)?;

    Ok(AlcCalcResult {
        apparent_extract: apparent_extract_plato,
        real_extract: real_extract_plato,
        apparent_attenuation: apparent_attenuation_plato,
        real_attenuation: real_attenuation_plato,
        alcohol_by_weight,
        alcohol_by_volume,
    })
}

pub fn calculate_ebc(original_gravity: &Gravity, grain: &Vec<Malt>, boiling_time: f64) -> f64 {
    let mut total_mass_kg = 0.0;
    let og_plato = original_gravity.to_plato().value();
    let mut prod_mass_ebc = 0.0;
    for malt in grain {
        let factor = match malt.mass_unit {
            MassUnit::Kilogram => 1.0,
            MassUnit::Gram => 0.001,
        };
        total_mass_kg += malt.amount * factor;
        prod_mass_ebc += malt.color * malt.amount * factor;
    }
    (prod_mass_ebc / total_mass_kg) * og_plato / 10.0 + 1.5 * boiling_time / 60.0
}

pub fn calculate_brewhouse_efficiency(original_gravity: &Gravity, brewhouse: &Brewhouse) -> f64 {
    let og_plato = original_gravity.to_plato().value();
    let og_sg = plato_to_sg(og_plato);
    let temp_factor = match brewhouse.volume_measured_at {
        VolumeMeasuredAt::HundredDegreesCelsius => 0.96,
        VolumeMeasuredAt::TwentyDegreesCelsius => 1.0,
    };
    let grain_mass_kg = match brewhouse.grain_mass_unit {
        MassUnit::Kilogram => brewhouse.grain_mass,
        MassUnit::Gram => brewhouse.grain_mass * 0.001,
    };
    (brewhouse.wort_volume * og_sg * (og_plato / 100.0) * temp_factor / grain_mass_kg) * 100.0
}

pub fn calculate_grain_mass_from_brewhouse(gmvb: &GrainMassFromBrewhouse) -> f64 {
    let temp_factor = match gmvb.volume_measured_at {
        VolumeMeasuredAt::HundredDegreesCelsius => 0.96,
        VolumeMeasuredAt::TwentyDegreesCelsius => 1.0,
    };
    let og_plato = gmvb.original_gravity.to_plato().value();
    let og_sg = plato_to_sg(og_plato);
    (gmvb.wort_volume * og_sg * (og_plato / 100.0) * temp_factor / gmvb.brewhouse_efficiency)
        * 100.0
}

pub fn srm_to_ebc(srm: f64) -> f64 {
    srm * 1.97
}

pub fn lovibond_to_ebc(lovibond: f64) -> f64 {
    srm_to_ebc(lovibond_to_srm(lovibond))
}

pub fn ebc_to_srm(ebc: f64) -> f64 {
    ebc * 0.508
}

pub fn lovibond_to_srm(lovibond: f64) -> f64 {
    lovibond * 1.3546 - 0.76
}

pub fn ebc_to_lovibond(ebc: f64) -> f64 {
    srm_to_lovibond(ebc_to_srm(ebc))
}

pub fn srm_to_lovibond(srm: f64) -> f64 {
    (srm + 0.76) / 1.3546
}

/// Factor `f(T)` in `CO2 [g/L] = (P [bar] + 1.013) * f(T)`, from the
/// Braukaiser carbonation table formula used by maischemalzundmehr.de.
pub fn co2_solubility_factor(temperature: f64) -> f64 {
    10.0 * (-10.73797 + 2617.25 / (temperature + 273.15)).exp()
}

/// Dissolved CO2 in beer in g/L at gauge pressure `pressure_bar` and `temperature` in °C.
pub fn dissolved_co2(pressure_bar: f64, temperature: f64) -> f64 {
    (pressure_bar + 1.013) * co2_solubility_factor(temperature)
}

/// Gauge pressure in bar needed to reach `co2_target` g/L at `temperature` in °C.
/// Fails when the target is below the CO2 dissolved at atmospheric pressure.
pub fn spunding_pressure(co2_target: f64, temperature: f64) -> Result<f64> {
    let pressure = co2_target / co2_solubility_factor(temperature) - 1.013;
    if pressure < 0.0 {
        return Err(anyhow!(
            "target CO2 is below the dissolved CO2 at atmospheric pressure"
        ));
    }
    Ok(pressure)
}

#[cfg(test)]
mod carbonation_tests {
    use super::*;

    #[test]
    fn dissolved_co2_matches_reference_values() {
        // maischemalzundmehr page / Braukaiser table: ~1.7 g/L at 20 °C, ~2.3 g/L at 10 °C, 0 bar.
        assert!((dissolved_co2(0.0, 20.0) - 1.66).abs() < 0.01);
        assert!((dissolved_co2(0.0, 10.0) - 2.27).abs() < 0.01);
    }

    #[test]
    fn spunding_pressure_round_trips_dissolved_co2() {
        for &(pressure, temperature) in &[(0.0, 20.0), (1.1, 12.0), (2.5, 8.0)] {
            let co2 = dissolved_co2(pressure, temperature);
            let back = spunding_pressure(co2, temperature).unwrap();
            assert!((back - pressure).abs() < 1e-9);
        }
    }

    #[test]
    fn spunding_pressure_rejects_target_below_atmospheric() {
        assert!(spunding_pressure(0.5, 20.0).is_err());
    }
}

pub const MW_CA: f64 = 40.08;
pub const MW_MG: f64 = 24.31;
pub const MW_NA: f64 = 22.99;
pub const MW_SO4: f64 = 96.06;
pub const MW_CL: f64 = 35.45;
pub const MW_HCO3: f64 = 61.02;

/// Residual alkalinity in mmol/l from HCO3- (mmol/l) and Ca and Mg (mg/l), using the
/// Kolbach factors 1.75 (Ca) and 3.5 (Mg) from the maischemalzundmehr water calculator.
pub fn residual_alkalinity(hco3_mmol: f64, ca_mg: f64, mg_mg: f64) -> f64 {
    hco3_mmol - (ca_mg / MW_CA) / 1.75 - (mg_mg / MW_MG) / 3.5
}

/// Converts mmol/l into German degrees of carbonate hardness (°dH), as used on the page.
pub fn mmol_to_dh(mmol: f64) -> f64 {
    mmol / 0.3566
}

/// Alkalinity reduction in mmol/l from adding `ml` of lactic acid with mass fraction
/// `concentration_percent` (%) to `volume_l` litres of water. Density 1.206 g/ml, molar mass 90.08 g/mol.
pub fn lactic_acid_reduction(ml: f64, concentration_percent: f64, volume_l: f64) -> f64 {
    ml * 1.206 * (concentration_percent / 100.0) * 1000.0 / 90.08 / volume_l
}

/// Source water and additions for a mash water volume.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WaterInput {
    pub hco3_mmol: f64,
    pub ca_mg: f64,
    pub mg_mg: f64,
    pub so4_mg: f64,
    pub cl_mg: f64,
    pub na_mg: f64,
    pub volume_l: f64,
    /// grams of CaSO4 x 2H2O, CaCl2 x 2H2O, MgSO4 x 7H2O, NaCl, NaHCO3
    pub caso4_g: f64,
    pub cacl2_g: f64,
    pub mgso4_g: f64,
    pub nacl_g: f64,
    pub nahco3_g: f64,
    pub lactic_ml: f64,
    pub lactic_percent: f64,
}

/// Resulting mash water: ion profile in mg/l and alkalinity before and after additions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MashWater {
    pub ra_source_mmol: f64,
    pub ra_mash_mmol: f64,
    pub ca_mg: f64,
    pub mg_mg: f64,
    pub so4_mg: f64,
    pub cl_mg: f64,
    pub na_mg: f64,
    pub hco3_mg: f64,
}

/// Mash water chemistry: salt additions and lactic acid applied to the source water.
pub fn mash_water(input: &WaterInput) -> Result<MashWater> {
    if input.volume_l <= 0.0 {
        return Err(anyhow!("water volume must be positive"));
    }
    let v = input.volume_l;
    // mmol/l added by each salt: grams / molar mass * 1000 / volume.
    let mmol = |grams: f64, molar_mass: f64| grams / molar_mass * 1000.0 / v;

    let caso4 = mmol(input.caso4_g, 172.17);
    let cacl2 = mmol(input.cacl2_g, 147.01);
    let mgso4 = mmol(input.mgso4_g, 246.47);
    let nacl = mmol(input.nacl_g, 58.44);
    let nahco3 = mmol(input.nahco3_g, 84.01);

    let ca_mg = input.ca_mg + (caso4 + cacl2) * MW_CA;
    let mg_mg = input.mg_mg + mgso4 * MW_MG;
    let so4_mg = input.so4_mg + (caso4 + mgso4) * MW_SO4;
    let cl_mg = input.cl_mg + (2.0 * cacl2 + nacl) * MW_CL;
    let na_mg = input.na_mg + (nacl + nahco3) * MW_NA;
    let hco3_mmol = input.hco3_mmol + nahco3;

    let ra_source_mmol = residual_alkalinity(input.hco3_mmol, input.ca_mg, input.mg_mg);
    let ra_after_salts = residual_alkalinity(hco3_mmol, ca_mg, mg_mg);
    let lactic = lactic_acid_reduction(input.lactic_ml, input.lactic_percent, v);
    let ra_mash_mmol = ra_after_salts - lactic;
    let hco3_mg = (hco3_mmol - lactic) * MW_HCO3;

    Ok(MashWater {
        ra_source_mmol,
        ra_mash_mmol,
        ca_mg,
        mg_mg,
        so4_mg,
        cl_mg,
        na_mg,
        hco3_mg,
    })
}

#[cfg(test)]
mod water_tests {
    use super::*;

    #[test]
    fn residual_alkalinity_uses_kolbach_factors() {
        // 3 mmol/l HCO3-, no hardness -> RA = 3.
        assert!((residual_alkalinity(3.0, 0.0, 0.0) - 3.0).abs() < 1e-9);
        // 45 mg Ca = 1.12 mmol, 45 mg Mg = 1.85 mmol (page examples).
        let ra = residual_alkalinity(3.0, 45.0, 45.0);
        assert!((ra - (3.0 - 1.12 / 1.75 - 1.85 / 3.5)).abs() < 0.01);
    }

    #[test]
    fn lactic_acid_matches_page_example() {
        // Page: 3.3 ml of 80% lactic acid in 100 L lowers RA by about 1 °dH.
        let dh = mmol_to_dh(lactic_acid_reduction(3.3, 80.0, 100.0));
        assert!((dh - 1.0).abs() < 0.05);
    }

    #[test]
    fn nacl_adds_sodium_and_chloride() {
        let input = WaterInput {
            volume_l: 10.0,
            nacl_g: 1.0,
            lactic_percent: 80.0,
            ..Default::default()
        };
        let mash = mash_water(&input).unwrap();
        // 1 g NaCl in 10 L = 1.711 mmol/l -> 39.3 mg/l Na and 60.7 mg/l Cl.
        assert!((mash.na_mg - 39.3).abs() < 0.1);
        assert!((mash.cl_mg - 60.7).abs() < 0.1);
    }

    #[test]
    fn zero_volume_is_rejected() {
        assert!(mash_water(&WaterInput::default()).is_err());
    }
}

#[cfg(test)]
mod brewing_tests {
    use super::*;

    fn malt(amount: f64, mass_unit: MassUnit, color: f64) -> Malt {
        Malt {
            amount,
            mass_unit,
            color,
        }
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "expected {expected} ± {tolerance}, got {actual}"
        );
    }

    #[test]
    fn plato_and_sg_match_brewing_table() {
        // 12 °P is SG 1.048 in the standard table.
        assert_close(plato_to_sg(12.0), 1.0484, 0.0003);
        assert_close(sg_to_plato(1.0484), 12.0, 0.1);
    }

    #[test]
    fn brix_plato_round_trip() {
        assert_close(brix_to_plato(plato_to_brix(10.0)), 10.0, 1e-9);
        assert_close(plato_to_brix(brix_to_plato(12.0)), 12.0, 1e-9);
    }

    #[test]
    fn oechsle_is_sg_minus_one_times_1000() {
        assert_close(sg_to_oechsle(1.050), 50.0, 1e-9);
        assert_close(oechsle_to_sg(50.0), 1.050, 1e-9);
        // 12 Brix is about 47 °Oe, not 51 (the old 4.25 factor).
        assert_close(brix_to_oechsle(12.0), 46.9, 0.1);
    }

    #[test]
    fn oechsle_and_brix_round_trip() {
        assert_close(oechsle_to_brix(brix_to_oechsle(12.0)), 12.0, 0.02);
    }

    #[test]
    fn srm_and_ebc_are_consistent() {
        assert_close(srm_to_ebc(1.0), 1.97, 1e-9);
        // ebc_to_srm uses 0.508 while 1 / 1.97 = 0.5076, so allow 0.2 %.
        assert_close(ebc_to_srm(srm_to_ebc(7.0)), 7.0, 7.0 * 0.002);
    }

    #[test]
    fn lovibond_and_ebc_agree_through_srm() {
        // 2 °L -> 1.9492 SRM -> 3.84 EBC.
        assert_close(lovibond_to_ebc(2.0), 3.84, 0.01);
        // Same 0.508 vs 1 / 1.97 difference as above, so allow 0.5 %.
        for lovibond in [2.0, 10.0, 40.0] {
            assert_close(
                ebc_to_lovibond(lovibond_to_ebc(lovibond)),
                lovibond,
                lovibond * 0.005,
            );
        }
    }

    #[test]
    fn ebc_single_malt() {
        // 4 EBC malt at 12 °P, 60 min boil: 4 * 12 / 10 + 1.5 = 6.3.
        let grain = vec![malt(5.0, MassUnit::Kilogram, 4.0)];
        assert_close(
            calculate_ebc(&Gravity::Plato(12.0), &grain, 60.0),
            6.3,
            1e-9,
        );
    }

    #[test]
    fn ebc_uses_every_malt() {
        // Regression: only the last malt used to count.
        // Mass-weighted colour is (5 * 4 + 1 * 40) / 6 = 10 -> 10 * 12 / 10 + 1.5 = 13.5.
        let grain = vec![
            malt(5.0, MassUnit::Kilogram, 4.0),
            malt(1.0, MassUnit::Kilogram, 40.0),
        ];
        assert_close(
            calculate_ebc(&Gravity::Plato(12.0), &grain, 60.0),
            13.5,
            1e-9,
        );
    }

    #[test]
    fn ebc_mixes_units() {
        // 5000 g of 4 EBC is the same as 5 kg.
        let grain = vec![malt(5000.0, MassUnit::Gram, 4.0)];
        assert_close(
            calculate_ebc(&Gravity::Plato(12.0), &grain, 60.0),
            6.3,
            1e-9,
        );
    }

    #[test]
    fn ebc_without_malt_is_nan_not_panic() {
        // An empty recipe divides by zero; the display converts NaN to 0.
        assert!(calculate_ebc(&Gravity::Plato(12.0), &vec![], 60.0).is_nan());
    }

    #[test]
    fn standard_alcohol_equation_from_plato() {
        // OG 12 °P, FG 3 °P: real extract 4.6272 °P, attenuation 75 %, ABV about 4.8.
        let result =
            calc_alcohol_standard_equation(&Gravity::Plato(12.0), &Gravity::Plato(3.0)).unwrap();
        assert_close(result.apparent_extract, 3.0, 1e-9);
        assert_close(result.real_extract, 4.6272, 1e-9);
        assert_close(result.apparent_attenuation, 75.0, 1e-9);
        assert_close(result.real_attenuation, 61.44, 1e-9);
        assert_close(result.alcohol_by_volume, 4.8143, 0.001);
        assert_close(result.alcohol_by_weight, 3.8033, 0.001);
    }

    #[test]
    fn standard_alcohol_equation_rejects_zero_gravity() {
        assert!(
            calc_alcohol_standard_equation(&Gravity::Plato(0.0), &Gravity::Plato(3.0)).is_err()
        );
    }

    #[test]
    fn terrill_requires_brix() {
        assert!(
            calc_alcohol_terrill_equation(&Gravity::Plato(12.0), &Gravity::Plato(3.0)).is_err()
        );
        assert!(calc_alcohol_terrill_equation(&Gravity::Brix(12.0), &Gravity::Brix(4.0)).is_ok());
    }

    #[test]
    fn real_extract_out_of_range_is_error() {
        // 0.1808 * 12 + 0.8192 * (-20) is negative.
        assert!(calc_real_extract(&Gravity::Plato(12.0), -20.0).is_err());
    }

    #[test]
    fn brewhouse_efficiency_matches_formula() {
        // 20 L of 12 °P wort from 5 kg grain: extract = 20 * SG * 0.12 kg -> 50.3 %.
        let brewhouse = Brewhouse {
            grain_mass: 5.0,
            grain_mass_unit: MassUnit::Kilogram,
            volume_measured_at: VolumeMeasuredAt::TwentyDegreesCelsius,
            wort_volume: 20.0,
            grain_mass_from_brewhouse: GrainMassFromBrewhouse {
                original_gravity: Gravity::Plato(12.0),
                wort_volume: 20.0,
                volume_measured_at: VolumeMeasuredAt::TwentyDegreesCelsius,
                brewhouse_efficiency: 65.6,
            },
        };
        assert_close(
            calculate_brewhouse_efficiency(&Gravity::Plato(12.0), &brewhouse),
            50.32,
            0.01,
        );
    }

    #[test]
    fn brewhouse_efficiency_hot_volume_is_lower() {
        // Wort measured at 100 °C is corrected by 0.96.
        let mut brewhouse = Brewhouse {
            grain_mass: 5.0,
            grain_mass_unit: MassUnit::Kilogram,
            volume_measured_at: VolumeMeasuredAt::TwentyDegreesCelsius,
            wort_volume: 20.0,
            grain_mass_from_brewhouse: GrainMassFromBrewhouse {
                original_gravity: Gravity::Plato(12.0),
                wort_volume: 20.0,
                volume_measured_at: VolumeMeasuredAt::TwentyDegreesCelsius,
                brewhouse_efficiency: 65.6,
            },
        };
        let cold = calculate_brewhouse_efficiency(&Gravity::Plato(12.0), &brewhouse);
        brewhouse.volume_measured_at = VolumeMeasuredAt::HundredDegreesCelsius;
        let hot = calculate_brewhouse_efficiency(&Gravity::Plato(12.0), &brewhouse);
        assert_close(hot, cold * 0.96, 1e-9);
    }

    #[test]
    fn grain_mass_round_trips_with_efficiency() {
        // Efficiency from 5 kg of grain gives back 5 kg when used to solve for grain mass.
        let efficiency = 50.32215562;
        let gmvb = GrainMassFromBrewhouse {
            original_gravity: Gravity::Plato(12.0),
            wort_volume: 20.0,
            volume_measured_at: VolumeMeasuredAt::TwentyDegreesCelsius,
            brewhouse_efficiency: efficiency,
        };
        assert_close(calculate_grain_mass_from_brewhouse(&gmvb), 5.0, 1e-4);
    }
}

#[cfg(test)]
mod conversion_tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() < tol
    }

    #[test]
    fn gravity_conversions_round_trip() {
        for v in [4.0, 12.0, 18.0] {
            assert!(close(plato_to_brix(brix_to_plato(v)), v, 1e-3));
            let sg = 1.0 + v / 1000.0;
            assert!(close(oechsle_to_sg(sg_to_oechsle(sg)), sg, 1e-6));
        }
    }

    #[test]
    fn plato_and_sg_match_the_brewing_table() {
        // The Plato/SG formulas are approximations, so check them against table values.
        assert!(close(plato_to_sg(12.0), 1.048, 1e-3));
        assert!(close(sg_to_plato(1.048), 12.0, 0.1));
    }

    #[test]
    fn color_factors_are_the_documented_ones() {
        assert!(close(srm_to_ebc(10.0), 19.7, 1e-9));
        assert!(close(ebc_to_srm(100.0), 50.8, 1e-9));
        assert!(close(srm_to_lovibond(lovibond_to_srm(3.0)), 3.0, 1e-9));
        assert!(close(
            lovibond_to_ebc(3.0),
            srm_to_ebc(lovibond_to_srm(3.0)),
            1e-9
        ));
        assert!(close(
            ebc_to_lovibond(20.0),
            srm_to_lovibond(ebc_to_srm(20.0)),
            1e-9
        ));
    }

    #[test]
    fn real_extract_rejects_out_of_range_values() {
        assert!(calc_real_extract(&Gravity::Plato(0.0), 0.0).is_err());
        assert!(calc_real_extract(&Gravity::Plato(0.0), 200.0).is_err());
        assert!(calc_real_extract(&Gravity::Plato(12.0), 3.0).is_ok());
    }

    #[test]
    fn apparent_attenuation_rejects_out_of_range_values() {
        assert!(calc_apparent_attenuation(&Gravity::Plato(0.0), 3.0).is_err());
        assert!(calc_apparent_attenuation(&Gravity::Plato(12.0), 13.0).is_err());
        assert!(calc_apparent_attenuation(&Gravity::Plato(12.0), 0.0).is_err());
        let att = calc_apparent_attenuation(&Gravity::Plato(12.0), 3.0).unwrap();
        assert!(close(att, 75.0, 1e-9));
    }

    #[test]
    fn real_attenuation_needs_a_non_zero_original_gravity() {
        assert!(calc_real_attenuation(&Gravity::Plato(0.0), 3.0).is_err());
        let att = calc_real_attenuation(&Gravity::Plato(12.0), 3.0).unwrap();
        assert!(close(att, 75.0, 1e-9));
    }

    #[test]
    fn alcohol_rejects_invalid_gravities() {
        for f in [calc_alcohol_by_weight, calc_alcohol_by_volume] {
            // zero original gravity
            assert!(f(&Gravity::Plato(0.0), 3.0).is_err());
            // no gravity difference
            assert!(f(&Gravity::Plato(12.0), 12.0).is_err());
            // division by zero for very high original gravity
            assert!(f(&Gravity::Plato(200.0), 10.0).is_err());
            assert!(f(&Gravity::Plato(12.0), 3.0).unwrap() > 0.0);
        }
    }

    #[test]
    fn standard_equation_needs_a_supported_unit_combination() {
        assert!(calc_alcohol_standard_equation(&Gravity::SG(1.05), &Gravity::SG(1.01)).is_err());
    }

    #[test]
    fn terrill_rejects_invalid_gravities() {
        assert!(
            calc_apparent_extract_sg_terrill(&Gravity::Plato(0.0), &Gravity::Plato(0.0)).is_err()
        );
        assert!(
            calc_apparent_extract_sg_terrill(&Gravity::Plato(10.0), &Gravity::Plato(10.0)).is_err()
        );
        assert!(
            calc_apparent_extract_sg_terrill(&Gravity::Plato(12.0), &Gravity::Plato(3.0)).is_ok()
        );
    }

    #[test]
    fn apparent_extract_sg_rejects_zero_original_gravity() {
        assert!(calc_apparent_extract_sg(&Gravity::Plato(0.0), &Gravity::Brix(6.0)).is_err());
        let sg = calc_apparent_extract_sg(&Gravity::Brix(12.0), &Gravity::Brix(6.0)).unwrap();
        assert!(sg > 0.0 && sg < 1.1);
    }
}
