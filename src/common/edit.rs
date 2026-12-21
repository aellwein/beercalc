//! State edits made by the calculator inputs.
//!
//! The components call these methods from their event handlers. Keeping the rules (limits, unit
//! switching, index checks) here means they run in plain unit tests, without a browser.
use crate::common::prelude::*;

impl CalcState {
    /// Sets the value of the original gravity and keeps its unit.
    pub fn set_original_gravity(&mut self, value: f64) {
        self.original_gravity = self.original_gravity.new_with_updated_value(value);
    }

    /// Switches original and final gravity to `unit` (`plato` or `brix`). Other values change nothing.
    pub fn switch_gravity_unit(&mut self, unit: &str) {
        self.original_gravity = self.original_gravity.converted_to(unit);
        self.final_gravity = self.final_gravity.converted_to(unit);
    }
}

impl Brewhouse {
    pub fn set_grain_mass(&mut self, value: f64) {
        self.grain_mass = value.max(0.1);
    }

    pub fn set_wort_volume(&mut self, value: f64) {
        self.wort_volume = value.max(0.1);
    }
}

impl GrainMassFromBrewhouse {
    pub fn set_brewhouse_efficiency(&mut self, value: f64) {
        self.brewhouse_efficiency = value.max(0.1);
    }

    pub fn set_wort_volume(&mut self, value: f64) {
        self.wort_volume = value.max(0.1);
    }

    /// Sets the value of the original gravity and keeps its unit.
    pub fn set_original_gravity(&mut self, value: f64) {
        self.original_gravity = self.original_gravity.new_with_updated_value(value);
    }

    /// Switches the original gravity to `unit` (`plato` or `brix`). Other values change nothing.
    pub fn switch_gravity_unit(&mut self, unit: &str) {
        self.original_gravity = self.original_gravity.converted_to(unit);
    }
}

impl Ibu {
    /// Sets the boiling time and shortens hops additions that would start before the boil.
    pub fn set_boiling(&mut self, value: f64) {
        let boiling = value.clamp(1.0, 600.0);
        self.boiling = boiling;
        for hop in &mut self.hops {
            if hop.boil_time > boiling {
                hop.boil_time = boiling;
            }
        }
    }

    pub fn set_volume(&mut self, value: f64) {
        self.volume = value.max(1.0);
    }

    pub fn set_flameout(&mut self, value: f64) {
        self.flameout = value.max(0.0);
    }

    pub fn set_flameout_temp(&mut self, value: f64) {
        self.flameout_temp = value.clamp(0.0, 100.0);
    }

    /// Adds pellets for the whole boil.
    pub fn add_hops(&mut self) {
        self.hops.push(Hops {
            form: HopsForm::Pellets,
            amount: 5.0,
            alpha: 7.0,
            boil_time: self.boiling,
            ibu: 0.0,
        });
    }

    pub fn remove_hops(&mut self, idx: usize) {
        if idx < self.hops.len() {
            self.hops.remove(idx);
        }
    }

    pub fn set_hops_form(&mut self, idx: usize, form: HopsForm) {
        if let Some(item) = self.hops.get_mut(idx) {
            item.form = form;
        }
    }

    pub fn set_hops_amount(&mut self, idx: usize, value: f64) {
        if let Some(item) = self.hops.get_mut(idx) {
            item.amount = value.max(0.0);
        }
    }

    pub fn set_hops_alpha(&mut self, idx: usize, value: f64) {
        if let Some(item) = self.hops.get_mut(idx) {
            item.alpha = value.clamp(0.0, 90.0);
        }
    }

    /// Sets the boil time of one addition, at most the boiling time.
    pub fn set_hops_boil_time(&mut self, idx: usize, value: f64) {
        let max = self.boiling;
        if let Some(item) = self.hops.get_mut(idx) {
            item.boil_time = value.clamp(0.0, max);
        }
    }
}

impl Grain {
    pub fn add_malt(&mut self) {
        self.malt.push(Malt {
            amount: 5.0,
            mass_unit: MassUnit::Kilogram,
            color: 8.0,
        });
    }

    pub fn remove_malt(&mut self, idx: usize) {
        if idx < self.malt.len() {
            self.malt.remove(idx);
        }
    }

    pub fn set_malt_amount(&mut self, idx: usize, value: f64) {
        if let Some(item) = self.malt.get_mut(idx) {
            item.amount = value.max(0.0);
        }
    }

    pub fn set_malt_unit(&mut self, idx: usize, unit: MassUnit) {
        if let Some(item) = self.malt.get_mut(idx) {
            item.mass_unit = unit;
        }
    }

    pub fn set_malt_color(&mut self, idx: usize, value: f64) {
        if let Some(item) = self.malt.get_mut(idx) {
            item.color = value.max(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> CalcState {
        CalcState {
            original_gravity: Gravity::Plato(12.0),
            final_gravity: Gravity::Plato(3.0),
            ..CalcState::default()
        }
    }

    fn ibu_with_hops() -> Ibu {
        let mut ibu = state().ibu;
        ibu.set_boiling(60.0);
        ibu.add_hops();
        ibu.add_hops();
        ibu
    }

    #[test]
    fn original_gravity_keeps_its_unit() {
        let mut s = state();
        s.set_original_gravity(14.5);
        assert_eq!(s.original_gravity, Gravity::Plato(14.5));
        s.original_gravity = Gravity::Brix(10.0);
        s.set_original_gravity(11.0);
        assert_eq!(s.original_gravity, Gravity::Brix(11.0));
    }

    #[test]
    fn gravity_unit_switch_converts_both_gravities() {
        let mut s = state();
        s.switch_gravity_unit("brix");
        assert!(matches!(s.original_gravity, Gravity::Brix(_)));
        assert!(matches!(s.final_gravity, Gravity::Brix(_)));
        s.switch_gravity_unit("plato");
        assert!(matches!(s.original_gravity, Gravity::Plato(_)));
        assert!((s.original_gravity.value() - 12.0).abs() < 0.05);
        assert!((s.final_gravity.value() - 3.0).abs() < 0.05);
    }

    #[test]
    fn unknown_gravity_unit_changes_nothing() {
        let mut s = state();
        s.switch_gravity_unit("sg");
        assert_eq!(s.original_gravity, Gravity::Plato(12.0));
        assert_eq!(s.final_gravity, Gravity::Plato(3.0));
    }

    #[test]
    fn brewhouse_inputs_have_a_lower_limit() {
        let mut b = state().brewhouse;
        b.set_grain_mass(6.5);
        b.set_wort_volume(30.0);
        assert_eq!((b.grain_mass, b.wort_volume), (6.5, 30.0));
        b.set_grain_mass(-3.0);
        b.set_wort_volume(0.0);
        assert_eq!((b.grain_mass, b.wort_volume), (0.1, 0.1));
    }

    #[test]
    fn grain_mass_from_brewhouse_inputs_are_limited_and_convert_units() {
        let mut g = state().brewhouse.grain_mass_from_brewhouse;
        g.set_brewhouse_efficiency(70.0);
        g.set_wort_volume(25.0);
        assert_eq!((g.brewhouse_efficiency, g.wort_volume), (70.0, 25.0));
        g.set_brewhouse_efficiency(0.0);
        g.set_wort_volume(-1.0);
        assert_eq!((g.brewhouse_efficiency, g.wort_volume), (0.1, 0.1));

        g.set_original_gravity(13.0);
        assert_eq!(g.original_gravity, Gravity::Brix(13.0));
        g.switch_gravity_unit("plato");
        assert!(matches!(g.original_gravity, Gravity::Plato(_)));
        g.switch_gravity_unit("other");
        assert!(matches!(g.original_gravity, Gravity::Plato(_)));
    }

    #[test]
    fn shorter_boiling_time_shortens_hops_additions() {
        let mut ibu = ibu_with_hops();
        ibu.set_hops_boil_time(1, 20.0);
        ibu.set_boiling(30.0);
        assert_eq!(ibu.boiling, 30.0);
        assert_eq!(ibu.hops[0].boil_time, 30.0);
        assert_eq!(ibu.hops[1].boil_time, 20.0);
    }

    #[test]
    fn boiling_time_stays_between_one_and_600_minutes() {
        let mut ibu = state().ibu;
        ibu.set_boiling(0.0);
        assert_eq!(ibu.boiling, 1.0);
        ibu.set_boiling(10_000.0);
        assert_eq!(ibu.boiling, 600.0);
    }

    #[test]
    fn ibu_inputs_are_limited() {
        let mut ibu = state().ibu;
        ibu.set_volume(0.0);
        ibu.set_flameout(-5.0);
        ibu.set_flameout_temp(250.0);
        assert_eq!(
            (ibu.volume, ibu.flameout, ibu.flameout_temp),
            (1.0, 0.0, 100.0)
        );
        ibu.set_volume(23.0);
        ibu.set_flameout(10.0);
        ibu.set_flameout_temp(-4.0);
        assert_eq!(
            (ibu.volume, ibu.flameout, ibu.flameout_temp),
            (23.0, 10.0, 0.0)
        );
    }

    #[test]
    fn new_hops_boil_for_the_whole_time() {
        let ibu = ibu_with_hops();
        assert_eq!(ibu.hops.len(), 2);
        assert_eq!(ibu.hops[0].boil_time, 60.0);
        assert!(matches!(ibu.hops[0].form, HopsForm::Pellets));
    }

    #[test]
    fn hops_values_are_limited() {
        let mut ibu = ibu_with_hops();
        ibu.set_hops_amount(0, -2.0);
        ibu.set_hops_alpha(0, 120.0);
        ibu.set_hops_boil_time(0, 90.0);
        ibu.set_hops_form(0, HopsForm::Whole);
        let hop = &ibu.hops[0];
        assert_eq!((hop.amount, hop.alpha, hop.boil_time), (0.0, 90.0, 60.0));
        assert!(matches!(hop.form, HopsForm::Whole));
        ibu.set_hops_boil_time(0, -1.0);
        ibu.set_hops_alpha(0, 5.5);
        ibu.set_hops_amount(0, 12.0);
        let hop = &ibu.hops[0];
        assert_eq!((hop.amount, hop.alpha, hop.boil_time), (12.0, 5.5, 0.0));
    }

    #[test]
    fn hops_edits_outside_the_list_are_ignored() {
        let mut ibu = ibu_with_hops();
        let before = ibu.clone();
        ibu.set_hops_form(5, HopsForm::Whole);
        ibu.set_hops_amount(5, 1.0);
        ibu.set_hops_alpha(5, 1.0);
        ibu.set_hops_boil_time(5, 1.0);
        ibu.remove_hops(5);
        assert!(ibu == before);
    }

    #[test]
    fn hops_can_be_removed() {
        let mut ibu = ibu_with_hops();
        ibu.set_hops_amount(1, 9.0);
        ibu.remove_hops(0);
        assert_eq!(ibu.hops.len(), 1);
        assert_eq!(ibu.hops[0].amount, 9.0);
    }

    #[test]
    fn malt_can_be_added_edited_and_removed() {
        let mut grain = state().grain;
        grain.add_malt();
        grain.add_malt();
        assert_eq!(grain.malt.len(), 2);
        assert_eq!(grain.malt[0].amount, 5.0);
        assert_eq!(grain.malt[0].color, 8.0);

        grain.set_malt_amount(1, 2.5);
        grain.set_malt_unit(1, MassUnit::Gram);
        grain.set_malt_color(1, 120.0);
        assert_eq!(grain.malt[1].amount, 2.5);
        assert!(matches!(grain.malt[1].mass_unit, MassUnit::Gram));
        assert_eq!(grain.malt[1].color, 120.0);

        grain.set_malt_amount(1, -1.0);
        grain.set_malt_color(1, 0.0);
        assert_eq!((grain.malt[1].amount, grain.malt[1].color), (0.0, 1.0));

        grain.remove_malt(0);
        assert_eq!(grain.malt.len(), 1);
        assert_eq!(grain.malt[0].amount, 0.0);
    }

    #[test]
    fn malt_edits_outside_the_list_are_ignored() {
        let mut grain = state().grain;
        grain.add_malt();
        let before = grain.clone();
        grain.set_malt_amount(3, 1.0);
        grain.set_malt_unit(3, MassUnit::Gram);
        grain.set_malt_color(3, 50.0);
        grain.remove_malt(3);
        assert!(grain == before);
    }
}
