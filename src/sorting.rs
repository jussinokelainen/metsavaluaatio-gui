use std::cmp::Ordering;
use std::fmt::Display;

use metsaval_core::model::{SpeciesSummary, StandValue};

use crate::{app::MetsavalApp, app::Tab, util};

pub struct Sorting {
    pub stand: StandSorting,
    pub species: SpeciesSorting,
}

impl Sorting {
    pub fn default() -> Self {
        Self {
            stand: StandSorting::Stand,
            species: SpeciesSorting::Stand,
        }
    }
}

#[derive(Clone, Copy)]
pub enum StandSorting {
    Stand,
    Cutting,
    StemCount,
    Area,
    GrowthPct,
    Loss,
    Gross,
    Net,
}

impl StandSorting {
    pub fn next(&mut self) {
        match &self {
            Self::Stand => *self = Self::Cutting,
            Self::Cutting => *self = Self::StemCount,
            Self::StemCount => *self = Self::Area,
            Self::Area => *self = Self::GrowthPct,
            Self::GrowthPct => *self = Self::Gross,
            Self::Gross => *self = Self::Loss,
            Self::Loss => *self = Self::Net,
            Self::Net => *self = Self::Stand,
        };
    }
    pub fn sorting(&self, a: &StandValue, b: &StandValue) -> Ordering {
        match self {
            Self::Stand => a.standnumber.cmp(&b.standnumber),
            Self::Cutting => util::cmp_cutting(b.cutting, a.cutting),
            Self::StemCount => util::cmp_opt(b.stemcount, a.stemcount),
            Self::Area => util::cmp_opt(b.area, a.area),
            Self::GrowthPct => util::cmp_opt(b.growth_pct, a.growth_pct),
            Self::Gross => b.income_eur.total_cmp(&a.income_eur),
            Self::Loss => b.costs_eur.total_cmp(&a.costs_eur),
            Self::Net => b.net_eur.total_cmp(&a.net_eur),
        }
    }
}

impl Display for StandSorting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stand => write!(f, "kuvio"),
            Self::Cutting => write!(f, "hakkuuehdotus"),
            Self::StemCount => write!(f, "runkoluku"),
            Self::Area => write!(f, "pinta-ala"),
            Self::GrowthPct => write!(f, "kasvu %"),
            Self::Gross => write!(f, "tulot"),
            Self::Loss => write!(f, "menot"),
            Self::Net => write!(f, "netto"),
        }
    }
}

#[derive(Clone, Copy)]
pub enum SpeciesSorting {
    Stand,
    Species,
    Cutting,
    Age,
    StemCount,
    Diameter,
    Height,
    GrowthPct,
    ValueGrowth,
    Net,
}

impl SpeciesSorting {
    pub fn next(&mut self) {
        match &self {
            Self::Stand => *self = Self::Species,
            Self::Species => *self = Self::Cutting,
            Self::Cutting => *self = Self::Age,
            Self::Age => *self = Self::StemCount,
            Self::StemCount => *self = Self::Diameter,
            Self::Diameter => *self = Self::Height,
            Self::Height => *self = Self::GrowthPct,
            Self::GrowthPct => *self = Self::ValueGrowth,
            Self::ValueGrowth => *self = Self::Net,
            Self::Net => *self = Self::Stand,
        };
    }

    pub fn sorting(&self, a: &SpeciesSummary, b: &SpeciesSummary) -> Ordering {
        match self {
            Self::Stand => a.standnumber.cmp(&b.standnumber),
            Self::Species => util::cmp_species(b.species, a.species),
            Self::Cutting => util::cmp_cutting(b.cutting, a.cutting),
            Self::Age => util::cmp_opt(b.age, a.age),
            Self::StemCount => b.stemcount.total_cmp(&a.stemcount),
            Self::Diameter => util::cmp_opt(b.meandiameter, a.meandiameter),
            Self::Height => util::cmp_opt(b.meanheight, a.meanheight),
            Self::GrowthPct => util::cmp_opt(b.growth_pct, a.growth_pct),
            Self::ValueGrowth => util::cmp_opt(b.value_growth_pct, a.value_growth_pct),
            Self::Net => b.value_eur.total_cmp(&a.value_eur),
        }
    }
}

impl Display for SpeciesSorting {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Stand => write!(f, "kuvio"),
            Self::Species => write!(f, "puulaji"),
            Self::Cutting => write!(f, "hakkuuehdotus"),
            Self::Age => write!(f, "ikä"),
            Self::StemCount => write!(f, "runkoluku"),
            Self::Diameter => write!(f, "läpimitta"),
            Self::Height => write!(f, "pituus"),
            Self::GrowthPct => write!(f, "tilavuuskasvu %"),
            Self::ValueGrowth => write!(f, "arvokasvu %"),
            Self::Net => write!(f, "tulot"),
        }
    }
}

impl MetsavalApp {
    pub fn get_sorting(&self) -> Box<dyn Display> {
        match self.tab {
            Tab::Stands => Box::new(self.sorting.stand),
            Tab::Species => Box::new(self.sorting.species),
            Tab::Log => Box::new(""),
        }
    }

    pub fn cycle_sorting(&mut self) {
        match self.tab {
            Tab::Stands => self.sorting.stand.next(),
            Tab::Species => self.sorting.species.next(),
            Tab::Log => {}
        }
    }
}
