use gpui_kit::base::{Checkbox, CheckboxIndicator, CheckboxState, Popup};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{AnyElement, AppContext, Context, Entity, IntoElement, Window, div, prelude::*};
use metsaval_core::consts::{Cutting, Species};
use metsaval_core::model::{SpeciesSummary, StandValue};

use crate::app::{MetsavalApp, Tab};
use crate::ui::small_button;

#[derive(Clone)]
pub struct CuttingFilters {
    pub harvennus: bool,
    pub ensiharvennus: bool,
    pub uudistus: bool,
    pub muu: bool,
}

#[derive(Clone)]
pub struct WoodSpeciesFilter {
    pub kuusi: bool,
    pub manty: bool,
    pub koivu: bool,
    pub muu: bool,
}

#[derive(Clone)]
pub struct SpeciesFilters {
    pub stands: Vec<Option<i64>>,
    pub stands_input: Entity<InputState>,
    pub cutting: CuttingFilters,
    pub species: WoodSpeciesFilter,
}

impl SpeciesFilters {
    pub fn new(window: &mut Window, cx: &mut Context<MetsavalApp>) -> Self {
        Self {
            stands: Vec::new(),
            stands_input: cx.new(|cx| InputState::new(window, cx).placeholder("kuviot")),
            cutting: CuttingFilters {
                harvennus: false,
                ensiharvennus: false,
                uudistus: false,
                muu: false,
            },
            species: WoodSpeciesFilter {
                kuusi: false,
                manty: false,
                koivu: false,
                muu: false,
            },
        }
    }
}

// SIIRRÄ TÄÄ STRUCTI MUUALLE
#[derive(Clone)]
pub struct StandFilters {
    pub stands: Vec<Option<i64>>,
    pub stands_input: Entity<InputState>,
    pub cutting: CuttingFilters,
}

impl StandFilters {
    pub fn new(window: &mut Window, cx: &mut Context<MetsavalApp>) -> Self {
        Self {
            stands: Vec::new(),
            stands_input: cx.new(|cx| InputState::new(window, cx).placeholder("kuviot")),
            cutting: CuttingFilters {
                harvennus: false,
                ensiharvennus: false,
                uudistus: false,
                muu: false,
            },
        }
    }
}

#[derive(Clone)]
pub struct Filters {
    pub open: bool,
    pub stand: StandFilters,
    pub species: SpeciesFilters,
}

impl Filters {
    pub fn new(window: &mut Window, cx: &mut Context<MetsavalApp>) -> Self {
        Self {
            open: false,
            stand: StandFilters::new(window, cx),
            species: SpeciesFilters::new(window, cx),
        }
    }
}

pub fn apply_stand_filters(filters: &StandFilters, input: &[StandValue]) -> Vec<StandValue> {
    let mut output = if filters.stands.is_empty() {
        input.to_owned()
    } else {
        input
            .iter()
            .filter(|stand| filters.stands.contains(&stand.standnumber))
            .cloned()
            .collect()
    };

    let included_cuttings = [
        (filters.cutting.harvennus, Some(Cutting::Harvennus)),
        (filters.cutting.ensiharvennus, Some(Cutting::Ensiharvennus)),
        (filters.cutting.uudistus, Some(Cutting::Uudistus)),
        (filters.cutting.muu, None),
    ]
    .into_iter()
    .filter(|(enabled, _)| {
        !filters.cutting.harvennus
            && !filters.cutting.ensiharvennus
            && !filters.cutting.uudistus
            && !filters.cutting.muu
            || *enabled
    })
    .map(|(_, cutting)| cutting)
    .collect::<Vec<_>>();

    output.retain(|s| included_cuttings.contains(&s.cutting));

    output
}

pub fn apply_species_filters(
    filters: &SpeciesFilters,
    input: &[SpeciesSummary],
) -> Vec<SpeciesSummary> {
    let mut output = if filters.stands.is_empty() {
        input.to_owned()
    } else {
        input
            .iter()
            .filter(|stand| filters.stands.contains(&stand.standnumber))
            .cloned()
            .collect()
    };

    let included_cuttings = [
        (filters.cutting.harvennus, Some(Cutting::Harvennus)),
        (filters.cutting.ensiharvennus, Some(Cutting::Ensiharvennus)),
        (filters.cutting.uudistus, Some(Cutting::Uudistus)),
        (filters.cutting.muu, None),
    ]
    .into_iter()
    .filter(|(enabled, _)| {
        !filters.cutting.harvennus
            && !filters.cutting.ensiharvennus
            && !filters.cutting.uudistus
            && !filters.cutting.muu
            || *enabled
    })
    .map(|(_, cutting)| cutting)
    .collect::<Vec<_>>();
    output.retain(|s| included_cuttings.contains(&s.cutting));

    let included_species = [
        (filters.species.kuusi, Species::Kuusi),
        (filters.species.manty, Species::Manty),
        (filters.species.koivu, Species::Koivu),
        (filters.species.muu, Species::Muu),
    ]
    .into_iter()
    .filter(|(enabled, _)| {
        !filters.species.kuusi
            && !filters.species.manty
            && !filters.species.koivu
            && !filters.species.muu
            || *enabled
    })
    .map(|(_, species)| species)
    .collect::<Vec<_>>();

    output.retain(|s| included_species.contains(&s.species));

    output
}

impl MetsavalApp {
    /// Luo Vec<Option<i64>> stand filttereiden stand inputista jota voidaan
    /// käyttää arvioimaan mitkä kuviot näytetään
    fn parse_filters_stands_stands(&self, cx: &mut Context<Self>) -> Vec<Option<i64>> {
        let values = self.filters.stand.stands_input.read(cx).value().to_string();
        let vec: Vec<i64> = values
            .split(",")
            .filter_map(|s| s.trim().parse::<i64>().ok())
            .collect();
        vec.into_iter().map(Some).collect()
    }

    /// Luo Vec<Option<i64>> species filttereiden stand inputista jota voidaan
    /// käyttää arvioimaan mitkä kuviot näytetään
    fn parse_filters_stands_species(&self, cx: &mut Context<Self>) -> Vec<Option<i64>> {
        let values = self
            .filters
            .species
            .stands_input
            .read(cx)
            .value()
            .to_string();
        let vec: Vec<i64> = values
            .split(",")
            .filter_map(|s| s.trim().parse::<i64>().ok())
            .collect();
        vec.into_iter().map(Some).collect()
    }

    /// Päivittää filtteröitävien kuvioiden arvot ja joko sulkee
    /// tai avaa filters popupin
    fn update_filter_state(&mut self, cx: &mut Context<Self>) {
        self.filters.open = !self.filters.open;
        self.filters.stand.stands = self.parse_filters_stands_stands(cx);
        self.filters.species.stands = self.parse_filters_stands_species(cx);
    }

    fn checkbox_filter(
        &self,
        id: &str,
        name: &str,
        checked: bool,
        on_change: impl Fn(&mut Self, bool) + 'static,
        cx: &mut Context<Self>,
    ) -> Checkbox {
        let entity = cx.entity();

        Checkbox::new(id.to_owned())
            .checked(checked)
            .on_change(move |state, _, _, cx| {
                let checked = state == CheckboxState::Checked;

                entity.update(cx, |this, cx| {
                    on_change(this, checked);
                    cx.notify();
                });
            })
            .flex()
            .items_center()
            .gap_2()
            .child(
                CheckboxIndicator::new()
                    .checked(checked)
                    .bg(self.opts.palette.input_bg.hsla())
                    .border_color(self.opts.palette.border.hsla())
                    .border_1()
                    .size_4()
                    .border_1()
                    .rounded_sm()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(checked, |this| this.child("✓")),
            )
            .child(name.to_owned())
    }

    fn filter_popup_species_content(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .text_color(self.opts.palette.text.hsla())
            .child(
                div()
                    .child("Kuviot pilkulla erotettuina")
                    .child(Input::new(&self.filters.species.stands_input)),
            )
            .child(
                div()
                    .child("Hakkuuehdotukset")
                    .child(self.checkbox_filter(
                        "species-cutting-harvennus",
                        "Harvennus",
                        self.filters.species.cutting.harvennus,
                        |this, checked| this.filters.species.cutting.harvennus = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "species-cutting-ensiharvennus",
                        "Ensiharvennus",
                        self.filters.species.cutting.ensiharvennus,
                        |this, checked| this.filters.species.cutting.ensiharvennus = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "species-cutting-uudistus",
                        "Uudistus",
                        self.filters.species.cutting.uudistus,
                        |this, checked| this.filters.species.cutting.uudistus = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "species-cutting-muu",
                        "Muu",
                        self.filters.species.cutting.muu,
                        |this, checked| this.filters.species.cutting.muu = checked,
                        cx,
                    )),
            )
            .child(
                div()
                    .child("Puulajit")
                    .child(self.checkbox_filter(
                        "species-species-kuusi",
                        "Kuusi",
                        self.filters.species.species.kuusi,
                        |this, checked| this.filters.species.species.kuusi = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "species-species-manty",
                        "Mänty",
                        self.filters.species.species.manty,
                        |this, checked| this.filters.species.species.manty = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "species-species-koivu",
                        "Koivu",
                        self.filters.species.species.koivu,
                        |this, checked| this.filters.species.species.koivu = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "species-species-muu",
                        "Muu",
                        self.filters.species.species.muu,
                        |this, checked| this.filters.species.species.muu = checked,
                        cx,
                    )),
            )
            .child(small_button(
                "species-filters-ok",
                "Ok",
                move |_, _, cx| {
                    this.update(cx, |this, cx| {
                        this.update_filter_state(cx);
                        cx.notify();
                    });
                },
                &self.opts.palette,
            ))
            .into_any_element()
    }

    fn filter_popup_stand_content(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();

        div()
            .flex()
            .flex_col()
            .gap_3()
            .text_color(self.opts.palette.text.hsla())
            .child(
                div()
                    .child("Kuviot pilkulla erotettuina")
                    .child(Input::new(&self.filters.stand.stands_input)),
            )
            .child(
                div()
                    .child("Hakkuuehdotukset")
                    .child(self.checkbox_filter(
                        "cutting-harvennus",
                        "Harvennus",
                        self.filters.stand.cutting.harvennus,
                        |this, checked| this.filters.stand.cutting.harvennus = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "cutting-ensiharvennus",
                        "Ensiharvennus",
                        self.filters.stand.cutting.ensiharvennus,
                        |this, checked| this.filters.stand.cutting.ensiharvennus = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "cutting-uudistus",
                        "Uudistus",
                        self.filters.stand.cutting.uudistus,
                        |this, checked| this.filters.stand.cutting.uudistus = checked,
                        cx,
                    ))
                    .child(self.checkbox_filter(
                        "cutting-muu",
                        "Muu",
                        self.filters.stand.cutting.muu,
                        |this, checked| this.filters.stand.cutting.muu = checked,
                        cx,
                    )),
            )
            .child(small_button(
                "filters-ok",
                "Ok",
                move |_, _, cx| {
                    this.update(cx, |this, cx| {
                        this.update_filter_state(cx);
                        cx.notify();
                    });
                },
                &self.opts.palette,
            ))
            .into_any_element()
    }

    fn filter_popup_content(&mut self, cx: &mut Context<Self>) -> AnyElement {
        match self.tab {
            Tab::Stands => self.filter_popup_stand_content(cx),
            Tab::Species => self.filter_popup_species_content(cx),
            Tab::Log => div().into_any_element(),
        }
    }

    pub fn filter_popup(&mut self, cx: &mut Context<Self>) -> Popup {
        let this = cx.entity();
        Popup::new(
            "filters-popup",
            small_button(
                "cycle-sorting",
                "Rajaa hakua",
                move |_, _, cx| {
                    this.update(cx, |this, cx| {
                        this.update_filter_state(cx);
                        cx.notify();
                    });
                },
                &self.opts.palette,
            ),
        )
        .when(self.filters.open, |this| {
            this.content(
                div()
                    .w_64()
                    .p_2()
                    .text_xs()
                    .bg(self.opts.palette.panel.hsla())
                    .rounded_md()
                    .border_1()
                    .border_color(self.opts.palette.border.hsla())
                    .child(self.filter_popup_content(cx)),
            )
        })
    }
}
