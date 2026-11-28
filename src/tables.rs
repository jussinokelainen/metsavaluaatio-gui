use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    AnyElement, App, Div, FontWeight, Hsla, IntoElement, SharedString, Window, div, prelude::*, px,
};

use std::ops::Range;

use metsaval_core::consts::Cutting;
use metsaval_core::model::{SpeciesSummary, StandValue};

use crate::ui::{border, green, input_bg, muted, panel, red, text};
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
        .bg(panel())
        .border_1()
        .border_color(border())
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
                            .bg(input_bg())
                            .border_b_1()
                            .border_color(border())
                            .text_size(px(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted())
                            .children(columns.iter().map(|column| {
                                column_cell(column)
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(muted())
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

fn row_shell(index: usize) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(ROW_HEIGHT))
        .px_2()
        .border_b_1()
        .border_color(border().opacity(0.45))
        .when(index % 2 == 1, |row| row.bg(input_bg().opacity(0.35)))
}

pub fn stand_row(index: usize, value: &StandValue) -> AnyElement {
    let net_color = if value.net_eur < 0.0 { red() } else { green() };
    let area = value
        .area
        .map(|a| util::fmt_fi(a, 2))
        .unwrap_or_else(|| "–".into());

    let mut row = row_shell(index);

    for column in &STAND_COLUMNS {
        let cell = column_cell(column);
        row = row.child(match column.title {
            "Kuvio" => cell.child(monospace(
                standtitle(value.standnumber, value.standid),
                text(),
            )),
            "Hakkuuehdotus" => cell.child(text_cell(
                cutting_text(value.cutting, value.cuttingproposalyear),
                text(),
            )),
            "Runkoluku, kpl/ha" => cell.child(monospace(
                util::fmt_fi(value.stemcount.unwrap_or(0.0), 0),
                text(),
            )),
            "Ala, ha" => cell.child(monospace(area.clone(), text())),
            "Tilavuus m³/ha" => cell.child(monospace(util::fmt_fi(value.volume, 1), text())),
            "Tukkia m³/ha" => cell.child(monospace(util::fmt_fi(value.sawlogvolume, 1), text())),
            "Kuitua m³/ha" => cell.child(monospace(util::fmt_fi(value.pulpwoodvolume, 1), text())),
            "Kasvu, %" => cell.child(monospace(util::fmt_pct(value.growth_pct), text())),
            "Tulot, €" => cell.child(monospace(util::fmt_eur(value.income_eur), text())),
            "Menot, €" => cell.child(monospace(util::fmt_eur(value.costs_eur), text())),
            _ => cell.child(text_cell(util::fmt_eur(value.net_eur), net_color)),
        });
    }

    row.into_any_element()
}

pub fn species_row(index: usize, value: &SpeciesSummary) -> AnyElement {
    let age = value
        .age
        .map(|age| util::fmt_fi(age, 0))
        .unwrap_or_else(|| "–".into());

    let mut row = row_shell(index);

    for column in &SPECIES_COLUMNS {
        let cell = column_cell(column);
        row = row.child(match column.title {
            "Kuvio" => cell.child(monospace(
                standtitle(value.standnumber, value.standid),
                text(),
            )),
            "Puulaji" => cell.child(text_cell(value.species.name(), text())),
            "Hakkuuehdotus" => cell.child(text_cell(
                cutting_text(value.cutting, value.cuttingproposalyear),
                text(),
            )),
            "Ikä, v" => cell.child(monospace(age.clone(), text())),
            "Runkoluku, kpl/ha" => cell.child(monospace(util::fmt_fi(value.stemcount, 0), text())),
            "Keskiläpimitta, cm" => cell.child(monospace(
                util::fmt_fi(value.meandiameter.unwrap_or(0.0), 1),
                text(),
            )),
            "Keskipituus, cm" => cell.child(monospace(
                util::fmt_fi(value.meanheight.unwrap_or(0.0), 1),
                text(),
            )),
            "Tilavuus m³/ha" => cell.child(monospace(util::fmt_fi(value.volume, 1), text())),
            "Tukkia m³/ha" => cell.child(monospace(util::fmt_fi(value.sawlogvolume, 1), text())),
            "Kuitua m³/ha" => cell.child(monospace(util::fmt_fi(value.pulpwoodvolume, 1), text())),
            "Tilavuuskasvu, %" => cell.child(monospace(util::fmt_pct(value.growth_pct), text())),
            "Arvokasvu, %" => cell.child(text_cell(util::fmt_pct(value.value_growth_pct), text())),
            _ => cell.child(text_cell(util::fmt_eur(value.value_eur), green())),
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
