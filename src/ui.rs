//! Yhteiset värit ja pienet uudelleenkäytettävät UI-palaset.

use gpui_kit::component::input::InputState;
use gpui_kit::{
    AnyElement, App, ClickEvent, Entity, FontWeight, Hsla, IntoElement, SharedString, Window,
    component::{Icon, IconName},
    div,
    prelude::*,
    px, rgb,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Clone)]
pub struct Color(pub String);

impl Color {
    pub fn from_str(from: &str) -> Self {
        Color { 0: from.to_owned() }
    }

    /// Tries to parse the color string into an u32, returns 0xffffff if it fails
    fn to_u32(&self) -> u32 {
        if self.0.len() == 6 {
            if let Ok(num) = u32::from_str_radix(&self.0, 16) {
                num
            } else {
                0xffffff
            }
        } else if self.0.len() == 7 {
            if let Some(tmp) = self.0.strip_prefix("#")
                && let Ok(num) = u32::from_str_radix(&tmp, 16)
            {
                num
            } else {
                0xffffff
            }
        } else {
            0xffffff
        }
    }

    pub fn hsla(&self) -> Hsla {
        rgb(self.to_u32()).into()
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

impl Default for Palette {
    fn default() -> Self {
        Self {
            bg: Color::from_str("#191C22"),
            panel: Color::from_str("#21252E"),
            input_bg: Color::from_str("#2A2F3A"),
            border: Color::from_str("#3A4150"),
            text: Color::from_str("#E6E9EF"),
            muted: Color::from_str("#969BA5"),
            green: Color::from_str("#58D68D"),
            red: Color::from_str("#FF7878"),
            amber: Color::from_str("#F0B450"),
            accent: Color::from_str("#4F7CFF"),
            error_bg: Color::from_str("#3A1818"),
            error_border: Color::from_str("#963737"),
        }
    }
}

/// pub bg: Entity<InputState>,
/// pub input_bg: Entity<InputState>,
/// pub border: Entity<InputState>,
/// pub accent: Entity<InputState>,
/// pub panel: Entity<InputState>,
/// pub text: Entity<InputState>,
/// pub muted: Entity<InputState>,
/// pub green: Entity<InputState>,
/// pub red: Entity<InputState>,
/// pub amber: Entity<InputState>,
pub struct PaletteInput {
    pub bg: Entity<InputState>,
    pub input_bg: Entity<InputState>,
    pub border: Entity<InputState>,
    pub accent: Entity<InputState>,
    pub panel: Entity<InputState>,
    pub text: Entity<InputState>,
    pub muted: Entity<InputState>,
    pub green: Entity<InputState>,
    pub red: Entity<InputState>,
    pub amber: Entity<InputState>,
    pub error_bg: Entity<InputState>,
    pub error_border: Entity<InputState>,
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
pub fn palette_card(title: &'static str, body: impl IntoElement, palette: &Palette) -> AnyElement {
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
        .child(body)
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
