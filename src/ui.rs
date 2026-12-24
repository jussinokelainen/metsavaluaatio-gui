//! Yhteiset värit ja pienet uudelleenkäytettävät UI-palaset.

use gpui_kit::component::Colorize;
use gpui_kit::component::color_picker::{ColorPicker, ColorPickerState};
use gpui_kit::{
    AnyElement, App, ClickEvent, Entity, FontWeight, Hsla, IntoElement, SharedString, Window,
    component::{Icon, IconName},
    div,
    prelude::*,
    px, rgb,
};
use serde::{Deserialize, Serialize};

use crate::app::MetsavalApp;

#[derive(Deserialize, Serialize, Clone)]
pub struct Color {
    pub s: String,
    pub value: u32,
}

impl Color {
    pub fn from_u32(from: u32) -> Self {
        Color {
            s: format!("{:X}", from),
            value: from,
        }
    }

    pub fn from_str(from: &str) -> Result<Self, String> {
        Ok(Color {
            s: from.to_owned(),
            value: Self::to_u32(from)?,
        })
    }

    /// Tries to parse the color string into an u32, returns 0xffffff if it fails
    fn to_u32(from: &str) -> Result<u32, String> {
        if from.len() == 6 {
            if let Ok(num) = u32::from_str_radix(from, 16) {
                Ok(num)
            } else {
                Err(format!("Virheellinen heksadesimaaliluku: {}", from))
            }
        } else if from.len() == 7 {
            if let Some(tmp) = from.strip_prefix("#")
                && let Ok(num) = u32::from_str_radix(&tmp, 16)
            {
                Ok(num)
            } else {
                Err(format!("Virheellinen heksadesimaaliluku: {}", from))
            }
        } else {
            Err(format!("Virheellinen heksadesimaaliluku: {}", from))
        }
    }

    pub fn hsla(&self) -> Hsla {
        rgb(self.value).into()
    }

    pub fn color_picker_state(
        &self,
        cx: &mut Context<MetsavalApp>,
        window: &mut Window,
    ) -> Entity<ColorPickerState> {
        cx.new(|cx| ColorPickerState::new(window, cx).default_value(self.hsla()))
    }
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Palette {
    pub bg: Color,
    pub panel: Color,
    pub input_bg: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub green: Color,
    pub red: Color,
    pub amber: Color,
    pub accent: Color,
    pub error_bg: Color,
    pub error_border: Color,
}

impl Palette {
    pub fn from_input(input: &PaletteInput, cx: &mut Context<MetsavalApp>) -> Result<Self, String> {
        let read_hex = |input: &Entity<ColorPickerState>| -> String {
            match input.read(cx).value() {
                None => String::new(),
                Some(hsla) => hsla.to_hex(),
            }
        };

        Ok(Palette {
            bg: Color::from_str(&read_hex(&input.bg))?,
            input_bg: Color::from_str(&read_hex(&input.input_bg))?,
            panel: Color::from_str(&read_hex(&input.panel))?,
            border: Color::from_str(&read_hex(&input.border))?,
            text: Color::from_str(&read_hex(&input.text))?,
            accent: Color::from_str(&read_hex(&input.accent))?,
            amber: Color::from_str(&read_hex(&input.amber))?,
            green: Color::from_str(&read_hex(&input.green))?,
            red: Color::from_str(&read_hex(&input.red))?,
            muted: Color::from_str(&read_hex(&input.muted))?,
            error_bg: Color::from_str(&read_hex(&input.error_bg))?,
            error_border: Color::from_str(&read_hex(&input.error_border))?,
        })
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            bg: Color::from_u32(0x191C22),
            panel: Color::from_u32(0x21252E),
            input_bg: Color::from_u32(0x2A2F3A),
            border: Color::from_u32(0x3A4150),
            text: Color::from_u32(0xE6E9EF),
            muted: Color::from_u32(0x969BA5),
            green: Color::from_u32(0x58D68D),
            red: Color::from_u32(0xFF7878),
            amber: Color::from_u32(0xF0B450),
            accent: Color::from_u32(0x4F7CFF),
            error_bg: Color::from_u32(0x3A1818),
            error_border: Color::from_u32(0x963737),
        }
    }
}

pub struct PaletteInput {
    pub bg: Entity<ColorPickerState>,
    pub input_bg: Entity<ColorPickerState>,
    pub border: Entity<ColorPickerState>,
    pub accent: Entity<ColorPickerState>,
    pub panel: Entity<ColorPickerState>,
    pub text: Entity<ColorPickerState>,
    pub muted: Entity<ColorPickerState>,
    pub green: Entity<ColorPickerState>,
    pub red: Entity<ColorPickerState>,
    pub amber: Entity<ColorPickerState>,
    pub error_bg: Entity<ColorPickerState>,
    pub error_border: Entity<ColorPickerState>,
}

pub fn section_title(title: impl Into<SharedString>, palette: &Palette) -> AnyElement {
    div()
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.text.hsla())
        .child(title.into())
        .into_any_element()
}

pub fn field_label(label: impl Into<SharedString>, palette: &Palette) -> AnyElement {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.muted.hsla())
        .child(label.into())
        .into_any_element()
}

pub fn muted_text(message: impl Into<SharedString>, palette: &Palette) -> AnyElement {
    div()
        .text_size(px(12.))
        .text_color(palette.muted.hsla())
        .child(message.into())
        .into_any_element()
}

/// Ensisijainen, koko leveyden painike.
pub fn primary_button(
    id: &'static str,
    label: impl Into<SharedString>,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    palette: &Palette,
) -> impl IntoElement {
    let label = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h(px(38.))
        .rounded_md()
        .bg(palette.accent.hsla())
        .text_color(rgb(0xffffff))
        .font_weight(FontWeight::SEMIBOLD)
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(|style| style.bg(palette.accent.hsla().opacity(0.85)))
                .on_click(on_click)
        })
        .when(!enabled, |button| button.opacity(0.45))
        .child(label)
}

/// Toissijainen, koko leveyden painike.
pub fn secondary_button(
    id: &'static str,
    label: impl Into<SharedString>,
    enabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    text_color: Hsla,
    palette: &Palette,
) -> impl IntoElement {
    let label = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h(px(34.))
        .rounded_md()
        .bg(palette.input_bg.hsla())
        .border_1()
        .border_color(palette.border.hsla())
        .text_color(text_color)
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(|style| style.bg(palette.border.hsla()))
                .on_click(on_click)
        })
        .when(!enabled, |button| button.opacity(0.45))
        .child(label)
}

/// Pieni painike työkaluriville.
pub fn small_button(
    id: &'static str,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    palette: &Palette,
) -> impl IntoElement {
    let label = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(28.))
        .px_3()
        .rounded_md()
        .bg(palette.input_bg.hsla())
        .border_1()
        .border_color(palette.border.hsla())
        .text_color(palette.text.hsla())
        .cursor_pointer()
        .hover(|style| style.bg(palette.border.hsla()))
        .on_click(on_click)
        .child(label)
}

/// Välilehden painike.
pub fn tab_button(
    id: &'static str,
    label: impl Into<SharedString>,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    palette: &Palette,
) -> impl IntoElement {
    let label = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.))
        .px_3()
        .rounded_md()
        .bg(if active {
            palette.accent.hsla()
        } else {
            palette.panel.hsla()
        })
        .text_color(if active {
            rgb(0xffffff).into()
        } else {
            palette.text.hsla()
        })
        .cursor_pointer()
        .hover(|style| {
            style.bg(if active {
                palette.accent.hsla()
            } else {
                palette.input_bg.hsla()
            })
        })
        .on_click(on_click)
        .child(label)
}

/// Pieni kuvakepainike esimerkiksi yläpalkkiin.
pub fn icon_button(
    id: &'static str,
    icon: IconName,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    palette: &Palette,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(32.))
        .h(px(32.))
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(palette.bg.hsla()))
        .on_click(on_click)
        .child(
            Icon::new(icon)
                .w(px(18.))
                .h(px(18.))
                .text_color(palette.text.hsla()),
        )
}

/// Yhteenvedon tunnuslukukortti.
pub fn stat_card(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    value_color: Hsla,
    palette: &Palette,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w(px(150.))
        .p_3()
        .bg(palette.panel.hsla())
        .border_1()
        .border_color(palette.border.hsla())
        .rounded_md()
        .child(
            div()
                .text_size(px(11.))
                .text_color(palette.muted.hsla())
                .child(label.into()),
        )
        .child(
            div()
                .text_size(px(18.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(value_color)
                .child(value.into()),
        )
}

/// Paletin muokkaussivun kortti yksittäiselle värille
pub fn palette_card(title: &'static str, picker: ColorPicker, palette: &Palette) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .bg(palette.panel.hsla())
        .border_1()
        .border_color(palette.border.hsla())
        .rounded_lg()
        .child(section_title(title, palette))
        .child(div().flex().flex_col().gap_2().child(picker))
        .into_any_element()
}

/// Asetussivun kortti, johon yksittäiset asetukset ryhmitellään.
pub fn settings_card(
    title: &'static str,
    description: impl Into<SharedString>,
    body: impl IntoElement,
    palette: &Palette,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .bg(palette.panel.hsla())
        .border_1()
        .border_color(palette.border.hsla())
        .rounded_lg()
        .child(section_title(title, palette))
        .child(muted_text(description, palette))
        .child(body)
        .into_any_element()
}
