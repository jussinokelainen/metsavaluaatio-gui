//! Metsävaluuation graafinen käyttöliittymä.
//!
//! Ohjelma käyttää samoja `metsaval`-kirjaston moduuleja kuin komentorivityökalu,
//! mutta hoitaa kyselyt ja tulosteet GPUI-ikkunassa. Verkkohaku ja tiedostojen
//! kirjoitus ajetaan taustasäikeissä, jotta käyttöliittymä pysyy responsiivisena.

mod app;
mod form;
mod pipeline;
mod settings;
mod tables;
mod ui;
mod update;
mod util;

use gpui_kit::assets::Assets;
use gpui_kit::base::Root;
use gpui_kit::{AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

use ui::{muted, text};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let app = gpui_kit::application().with_assets(Assets);

    app.on_reopen(|cx| {
        if cx.windows().is_empty() {
            open_main_window(cx);
        } else {
            cx.activate(true);
        }
    });

    app.run(|cx: &mut gpui_kit::App| {
        gpui_kit::init(cx);
        gpui_kit::component::Theme::global_mut(cx).colors.caret = text();
        gpui_kit::component::Theme::global_mut(cx).colors.foreground = muted();
        open_main_window(cx);
    });
}

fn open_main_window(cx: &mut gpui_kit::App) {
    let bounds = Bounds::centered(None, size(px(1120.), px(780.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(840.), px(560.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Metsävaluaatio".into()),
                ..Default::default()
            }),
            app_id: Some("metsaval".to_string()),
            ..Default::default()
        },
        |window, cx| {
            let view = cx.new(|cx| app::MetsavalApp::new(window, cx));
            cx.new(|cx| Root::new(view, window, cx))
        },
    )
    .expect("ikkunan avaaminen epäonnistui");

    cx.activate(true);
}
