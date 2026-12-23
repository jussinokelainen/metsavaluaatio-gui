//! Yhteiset värit ja pienet uudelleenkäytettävät UI-palaset.

use gpui_kit::{
    AnyElement, App, ClickEvent, FontWeight, Hsla, IntoElement, SharedString, Window,
    component::{Icon, IconName},
    div,
    prelude::*,
    px, rgb,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct Color(u32);

impl Color {
    pub fn from_u32(from: u32) -> Self {
        Color { 0: from }
    }

    pub fn hsla(&self) -> Hsla {
        rgb(self.0).into()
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
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            bg: Color::from_u32(0x191c22),
            panel: Color::from_u32(0x21252e),
            input_bg: Color::from_u32(0x2a2f3a),
            border: Color::from_u32(0x3a4150),
            text: Color::from_u32(0xe6e9ef),
            muted: Color::from_u32(0x969ba5),
            green: Color::from_u32(0x58d68d),
            red: Color::from_u32(0xff7878),
            amber: Color::from_u32(0xf0b450),
            accent: Color::from_u32(0x4f7cff),
        }
    }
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
