use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    AnyElement, App, Div, FontWeight, Hsla, IntoElement, SharedString, Window, div, prelude::*, px,
};

use std::ops::Range;

use metsaval_core::consts::Cutting;
use metsaval_core::model::{SpeciesSummary, StandValue};

use crate::app::MetsavalApp;
use crate::filters;
use crate::ui::{Palette, muted_text};
use crate::util;

// ---------------------------------------------------------------------------
// Taulukot
// ---------------------------------------------------------------------------

const ROW_HEIGHT: f32 = 26.0;

/// Sarakkeen otsikko ja leveys. Leveys 0 tarkoittaa joustavaa saraketta.
pub struct Column {
    pub title: &'static str,
    pub width: f32,
    pub monospace: bool,
}

pub const STAND_COLUMNS: [Column; 11] = [
    Column {
        title: "Kuvio",
        width: 60.0,
        monospace: true,
    },
    Column {
        title: "Hakkuuehdotus",
        width: 125.0,
        monospace: false,
    },
    // Keski-ikä ?
    Column {
        title: "Runkoluku, kpl/ha",
        width: 105.0,
        monospace: true,
    },
    // Keskiläpimitta?
    // Keskipituus?
    Column {
        title: "Ala, ha",
        width: 70.0,
        monospace: true,
    },
    Column {
        title: "Tilavuus m³/ha",
        width: 95.0,
        monospace: true,
    },
    Column {
        title: "Tukkia m³/ha",
        width: 95.0,
        monospace: true,
    },
    Column {
        title: "Kuitua m³/ha",
        width: 95.0,
        monospace: true,
    },
    Column {
        title: "Kasvu, %",
        width: 70.0,
        monospace: true,
    },
    Column {
        title: "Tulot, €",
        width: 70.0,
        monospace: false,
    },
    Column {
        title: "Menot, €",
        width: 70.0,
        monospace: false,
    },
    Column {
        title: "Netto, €",
        width: 0.0,
        monospace: false,
    },
];

pub const SPECIES_COLUMNS: [Column; 13] = [
    Column {
        title: "Kuvio",
        width: 70.0,
        monospace: true,
    },
    Column {
        title: "Puulaji",
        width: 100.0,
        monospace: false,
    },
    Column {
        title: "Hakkuuehdotus",
        width: 130.0,
        monospace: false,
    },
    Column {
        title: "Ikä, v",
        width: 70.0,
        monospace: true,
    },
    Column {
        title: "Runkoluku, kpl/ha",
        width: 105.0,
        monospace: true,
    },
    Column {
        title: "Keskiläpimitta, cm",
        width: 105.0,
        monospace: true,
    },
    Column {
        title: "Keskipituus, cm",
        width: 100.0,
        monospace: true,
    },
    Column {
        title: "Tilavuus m³/ha",
        width: 110.0,
        monospace: true,
    },
    Column {
        title: "Tukkia m³/ha",
        width: 110.0,
        monospace: true,
    },
    Column {
        title: "Kuitua m³/ha",
        width: 110.0,
        monospace: true,
    },
    Column {
        title: "Tilavuuskasvu, %",
        width: 110.0,
        monospace: true,
    },
    Column {
        title: "Arvokasvu, %",
        width: 70.0,
        monospace: false,
    },
    Column {
        title: "Tulot, €",
        width: 70.0,
        monospace: false,
    },
];

pub fn table(
    id: &'static str,
    columns: &'static [Column],
    count: usize,
    rows: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement> + 'static,
    palette: &Palette,
) -> AnyElement {
    let content_width: f32 = columns
        .iter()
        .map(|column| {
            if column.width <= 0.0 {
                100.0
            } else {
                column.width
            }
        })
        .sum::<f32>()
        + 16.0;

    let list_id = SharedString::from(format!("{id}-list"));

    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h(px(0.))
        .bg(palette.panel.hsla())
        .border_1()
        .border_color(palette.border.hsla())
        .rounded_md()
        .overflow_hidden()
        .child(
            div().id(id).flex().flex_col().flex_1().min_h(px(0.)).child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.))
                    .min_w(px(content_width))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .h(px(30.))
                            .px_2()
                            .bg(palette.input_bg.hsla())
                            .border_b_1()
                            .border_color(palette.border.hsla())
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.muted.hsla())
                            .children(columns.iter().map(|column| {
                                column_cell(column)
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(palette.text.hsla())
                                    .child(column.title)
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h(px(0.))
                            .child(gpui_kit::uniform_list(list_id, count, rows).flex_1()),
                    ),
            ),
        )
        .overflow_scrollbar()
        .into_any_element()
}

fn column_cell(column: &Column) -> Div {
    let cell = div()
        .flex()
        .items_center()
        .h_full()
        .px_2()
        .overflow_hidden()
        .whitespace_nowrap();

    let cell = if column.monospace {
        cell.font_family("monospace")
    } else {
        cell
    };

    if column.width <= 0.0 {
        cell.flex_1().min_w(px(100.))
    } else {
        cell.flex_shrink_0().w(px(column.width))
    }
}

fn monospace(value: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_size(px(12.))
        .font_family("monospace")
        .text_color(color)
        .child(value.into())
}

fn text_cell(value: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .text_size(px(12.))
        .text_color(color)
        .child(value.into())
}

fn row_shell(index: usize, palette: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(ROW_HEIGHT))
        .px_2()
        .border_b_1()
        .border_color(palette.border.hsla().opacity(0.45))
        .when(index % 2 == 1, |row| {
            row.bg(palette.input_bg.hsla().opacity(0.35))
        })
}

pub fn stand_row(index: usize, value: &StandValue, palette: &Palette) -> AnyElement {
    let net_color = if value.net_eur < 0.0 {
        palette.red.hsla()
    } else {
        palette.green.hsla()
    };
    let area = value
        .area
        .map(|a| util::fmt_fi(a, 2))
        .unwrap_or_else(|| "–".into());

    let mut row = row_shell(index, palette);

    for column in &STAND_COLUMNS {
        let cell = column_cell(column);
        row = row.child(match column.title {
            "Kuvio" => cell.child(monospace(
                standtitle(value.standnumber, value.standid),
                palette.text.hsla(),
            )),
            "Hakkuuehdotus" => cell.child(text_cell(
                cutting_text(value.cutting, value.cuttingproposalyear),
                palette.text.hsla(),
            )),
            "Runkoluku, kpl/ha" => cell.child(monospace(
                util::fmt_fi(value.stemcount.unwrap_or(0.0), 0),
                palette.text.hsla(),
            )),
            "Ala, ha" => cell.child(monospace(area.clone(), palette.text.hsla())),
            "Tilavuus m³/ha" => cell.child(monospace(
                util::fmt_fi(value.volume, 1),
                palette.text.hsla(),
            )),
            "Tukkia m³/ha" => cell.child(monospace(
                util::fmt_fi(value.sawlogvolume, 1),
                palette.text.hsla(),
            )),
            "Kuitua m³/ha" => cell.child(monospace(
                util::fmt_fi(value.pulpwoodvolume, 1),
                palette.text.hsla(),
            )),
            "Kasvu, %" => cell.child(monospace(
                util::fmt_pct(value.growth_pct),
                palette.text.hsla(),
            )),
            "Tulot, €" => cell.child(monospace(
                util::fmt_eur(value.income_eur),
                palette.text.hsla(),
            )),
            "Menot, €" => cell.child(monospace(
                util::fmt_eur(value.costs_eur),
                palette.text.hsla(),
            )),
            _ => cell.child(text_cell(util::fmt_eur(value.net_eur), net_color)),
        });
    }

    row.into_any_element()
}

pub fn species_row(index: usize, value: &SpeciesSummary, palette: &Palette) -> AnyElement {
    let age = value
        .age
        .map(|age| util::fmt_fi(age, 0))
        .unwrap_or_else(|| "–".into());

    let mut row = row_shell(index, palette);

    for column in &SPECIES_COLUMNS {
        let cell = column_cell(column);
        row = row.child(match column.title {
            "Kuvio" => cell.child(monospace(
                standtitle(value.standnumber, value.standid),
                palette.text.hsla(),
            )),
            "Puulaji" => cell.child(text_cell(value.species.name(), palette.text.hsla())),
            "Hakkuuehdotus" => cell.child(text_cell(
                cutting_text(value.cutting, value.cuttingproposalyear),
                palette.text.hsla(),
            )),
            "Ikä, v" => cell.child(monospace(age.clone(), palette.text.hsla())),
            "Runkoluku, kpl/ha" => cell.child(monospace(
                util::fmt_fi(value.stemcount, 0),
                palette.text.hsla(),
            )),
            "Keskiläpimitta, cm" => cell.child(monospace(
                util::fmt_fi(value.meandiameter.unwrap_or(0.0), 1),
                palette.text.hsla(),
            )),
            "Keskipituus, cm" => cell.child(monospace(
                util::fmt_fi(value.meanheight.unwrap_or(0.0), 1),
                palette.text.hsla(),
            )),
            "Tilavuus m³/ha" => cell.child(monospace(
                util::fmt_fi(value.volume, 1),
                palette.text.hsla(),
            )),
            "Tukkia m³/ha" => cell.child(monospace(
                util::fmt_fi(value.sawlogvolume, 1),
                palette.text.hsla(),
            )),
            "Kuitua m³/ha" => cell.child(monospace(
                util::fmt_fi(value.pulpwoodvolume, 1),
                palette.text.hsla(),
            )),
            "Tilavuuskasvu, %" => cell.child(monospace(
                util::fmt_pct(value.growth_pct),
                palette.text.hsla(),
            )),
            "Arvokasvu, %" => cell.child(text_cell(
                util::fmt_pct(value.value_growth_pct),
                palette.text.hsla(),
            )),
            _ => cell.child(text_cell(
                util::fmt_eur(value.value_eur),
                palette.green.hsla(),
            )),
        });
    }

    row.into_any_element()
}

fn cutting_text(cutting: Option<Cutting>, year: Option<i64>) -> String {
    match (cutting, year) {
        (Some(cutting), Some(year)) => format!("{} {year}", cutting.name()),
        (Some(cutting), None) => cutting.name().to_string(),
        (None, _) => "–".to_string(),
    }
}

fn standtitle(standnumber: Option<i64>, standid: i64) -> String {
    match standnumber {
        Some(number) => number.to_string(),
        None => standid.to_string(),
    }
}

impl MetsavalApp {
    pub fn stands_table(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self
            .result
            .as_ref()
            .map(|valuation| valuation.stand_values.len())
            .unwrap_or(0);

        if count == 0 {
            return muted_text("Ei kuvioita.", &self.opts.palette);
        }

        let rows = cx.processor(move |this, range: Range<usize>, _, _| {
            let Some(valuation) = this.result.as_mut() else {
                return Vec::new();
            };

            valuation
                .stand_values
                .sort_unstable_by(|a, b| this.sorting.stand.sorting(a, b));

            let filtered =
                filters::apply_stand_filters(&this.filters.stand, &valuation.stand_values);

            range
                .filter_map(|index| {
                    filtered
                        .get(index)
                        .map(|value| stand_row(index, value, &this.opts.palette))
                })
                .collect::<Vec<_>>()
        });

        table("stands", &STAND_COLUMNS, count, rows, &self.opts.palette)
    }

    pub fn species_table(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let count = self
            .result
            .as_ref()
            .map(|valuation| valuation.species_summary.len())
            .unwrap_or(0);

        if count == 0 {
            return muted_text("Ei puulajitietoja.", &self.opts.palette);
        }

        let rows = cx.processor(move |this, range: Range<usize>, _, _| {
            let Some(valuation) = this.result.as_mut() else {
                return Vec::new();
            };
            valuation
                .species_summary
                .sort_unstable_by(|a, b| this.sorting.species.sorting(a, b));

            let filtered =
                filters::apply_species_filters(&this.filters.species, &valuation.species_summary);
            range
                .filter_map(|index| {
                    filtered
                        .get(index)
                        .map(|value| species_row(index, value, &this.opts.palette))
                })
                .collect::<Vec<_>>()
        });

        table("species", &SPECIES_COLUMNS, count, rows, &self.opts.palette)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutting_text_combines_type_and_year() {
        assert_eq!(
            cutting_text(Some(Cutting::Uudistus), Some(2030)),
            "uudistus 2030"
        );
        assert_eq!(cutting_text(Some(Cutting::Harvennus), None), "harvennus");
        assert_eq!(cutting_text(None, Some(2030)), "–");
    }

    #[test]
    fn stand_title_prefers_the_stand_number() {
        assert_eq!(standtitle(Some(7), 100), "7");
        assert_eq!(standtitle(None, 100), "100");
    }
}
