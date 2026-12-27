use color_eyre::Result;
use gpui_kit::base::input::InputEvent;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{IconName, ThemeToken};
use gpui_kit::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, ScrollHandle,
    Subscription, Window, div, prelude::*, px, rgb,
};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use crate::filters::Filters;
use crate::form::{RunForm, prepare_run};
use crate::pipeline::{self, RunOptions, Valuation, run_worker};
use crate::sorting::Sorting;
use crate::ui::{
    Palette, PaletteInput, field_label, icon_button, muted_text, primary_button, secondary_button,
    section_title, small_button, stat_card, tab_button,
};
use crate::{VERSION, util};
use crate::{settings, update};

/// Yläpalkin tilat.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Stands,
    Species,
    Log,
}

pub enum ExportMessage {
    Done(Vec<PathBuf>),
    Error(String),
}

#[derive(PartialEq)]
pub enum Screen {
    Main,
    Settings,
    Palette,
}

#[derive(Deserialize, Serialize)]
pub struct GlobalOptions {
    pub api_key: Option<String>,
    pub gpkg_age_days: i64,
    pub palette: Palette,
}

impl Default for GlobalOptions {
    fn default() -> Self {
        Self {
            api_key: None,
            // 2 viikkoa
            gpkg_age_days: 14,
            palette: Palette::default(),
        }
    }
}

pub struct GlobalOptionsInput {
    pub api_key: Entity<InputState>,
    pub gpkg_age_days: Entity<InputState>,
    pub palette: PaletteInput,
}

impl GlobalOptionsInput {
    fn new(window: &mut Window, cx: &mut Context<MetsavalApp>, opts: &GlobalOptions) -> Self {
        let api_key_input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(opts.api_key.clone().unwrap_or_default())
                .masked(true)
        });

        let gpkg_age_input =
            cx.new(|cx| InputState::new(window, cx).default_value(opts.gpkg_age_days.to_string()));

        let palette_input = PaletteInput {
            bg: opts.palette.bg.color_picker_state(cx, window),
            accent: opts.palette.accent.color_picker_state(cx, window),
            panel: opts.palette.panel.color_picker_state(cx, window),
            amber: opts.palette.amber.color_picker_state(cx, window),
            input_bg: opts.palette.input_bg.color_picker_state(cx, window),
            border: opts.palette.border.color_picker_state(cx, window),
            green: opts.palette.green.color_picker_state(cx, window),
            text: opts.palette.text.color_picker_state(cx, window),
            muted: opts.palette.muted.color_picker_state(cx, window),
            red: opts.palette.red.color_picker_state(cx, window),
            error_bg: opts.palette.error_bg.color_picker_state(cx, window),
            error_border: opts.palette.error_border.color_picker_state(cx, window),
        };
        Self {
            api_key: api_key_input,
            gpkg_age_days: gpkg_age_input,
            palette: palette_input,
        }
    }
}

pub struct MetsavalApp {
    // Asetukset
    pub screen: Screen,
    pub municipalities: HashMap<String, String>,
    pub opts: GlobalOptions,
    pub opts_input: GlobalOptionsInput,

    // Hakukanavan kentät
    pub property_id: Entity<InputState>,
    pub municipality_input: Entity<InputState>,
    pub output_dir: Entity<InputState>,

    // Tila
    pub running: bool,
    pub exporting: bool,
    pub result: Option<Box<Valuation>>,
    pub error: Option<String>,
    pub notice: Option<String>,
    pub logs: Vec<String>,
    pub log_scroll: ScrollHandle,
    pub tab: Tab,
    pub sidebar_open: bool,
    pub exported: Vec<PathBuf>,
    pub sorting: Sorting,
    pub filters: Filters,

    // Taustatyön kanavat
    pub log_rx: Option<Receiver<String>>,
    pub done_rx: Option<Receiver<Result<Box<Valuation>, String>>>,
    pub export_rx: Option<Receiver<ExportMessage>>,

    _subscriptions: Vec<Subscription>,
}

impl MetsavalApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut opts = settings::load_options();

        if opts.api_key.is_none() {
            opts.api_key = Some(settings::load_cli_api_key().unwrap_or_default());
            settings::save_options(&opts);
        }
        let output_dir_text = dirs::download_dir()
            .or_else(dirs::home_dir)
            .map(|path| path.display().to_string())
            .unwrap_or_default();

        let opts_input = GlobalOptionsInput::new(window, cx, &opts);

        let output_dir = cx.new(|cx| InputState::new(window, cx).default_value(&output_dir_text));

        let notice = update::check_update()
            .map(|(old, new)| format!("Uusi sovellusversio saatavilla ({} -> {})", old, new));

        let initial_screen = if opts.api_key.clone().unwrap_or_default().trim().is_empty() {
            Screen::Settings
        } else {
            Screen::Main
        };

        let property_id =
            cx.new(|cx| InputState::new(window, cx).placeholder("esim. 123-45-6-789"));
        let property_subscription = cx.subscribe(&property_id, |this, _, event, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.start_run(cx);
            }
        });

        let app = Self {
            screen: initial_screen,
            municipalities: settings::load_municipalities(),
            opts,
            opts_input,
            property_id,
            municipality_input: cx.new(|cx| InputState::new(window, cx).placeholder("Kunnan nimi")),
            output_dir,
            running: false,
            exporting: false,
            result: None,
            error: None,
            notice,
            logs: Vec::new(),
            log_scroll: ScrollHandle::new(),
            tab: Tab::Stands,
            sidebar_open: true,
            exported: Vec::new(),
            sorting: Sorting::default(),
            log_rx: None,
            done_rx: None,
            export_rx: None,
            _subscriptions: vec![property_subscription],
            filters: Filters::new(window, cx),
        };

        app.set_global_theme(cx);

        // Luo cache hakemiston jos sitä ei ole olemassa
        let _ = util::create_cache_dir();

        // Poistaa liian vanhat GeoPackaget
        // TODO: Virheiden tarkistus ja niistä ilmottaminen jos tarvii
        // ei pitäis tällä hetkellä olla iso ongelma jos palauttaa virheen,
        // saattaa vaan käyttää yli 2 viikkoa vanhoja geopackageja vähän aikaa
        let _ = util::clean_outdated_cache(app.opts.gpkg_age_days);

        app.start_background_poller(cx);
        app
    }

    /// Asettaa gpui_kit kirjaston teeman tarvittavat kentät
    /// samaan kuin ohjelman self.opts.palette
    pub fn set_global_theme(&self, cx: &mut Context<Self>) {
        let theme = gpui_kit::component::Theme::global_mut(cx);
        theme.border = self.opts.palette.border.hsla();
        theme.popover_foreground = self.opts.palette.text.hsla();

        theme.colors.background = self.opts.palette.input_bg.hsla();
        theme.colors.caret = self.opts.palette.text.hsla();
        theme.colors.foreground = self.opts.palette.text.hsla();
        theme.colors.input = self.opts.palette.border.hsla();
        theme.colors.popover = self.opts.palette.bg.hsla();
        theme.colors.ring = self.opts.palette.border.hsla();
        theme.colors.tab = self.opts.palette.bg.hsla();
        theme.colors.tab_active = self.opts.palette.input_bg.hsla();
        theme.colors.tab_active_foreground = self.opts.palette.text.hsla();
        theme.colors.tab_foreground = self.opts.palette.text.hsla();

        theme.tokens.background = ThemeToken::from(self.opts.palette.input_bg.hsla());
        theme.tokens.border = ThemeToken::from(self.opts.palette.border.hsla());
        theme.tokens.popover = ThemeToken::from(self.opts.palette.bg.hsla());
        theme.tokens.tab_bar_segmented = ThemeToken::from(self.opts.palette.panel.hsla());
    }

    /// Taustasäikeiden kanavia pollataan säännöllisesti GPUI:n
    /// foreground-executorissa.
    fn start_background_poller(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;

                let alive = this.update(cx, |this, cx| {
                    if this.poll() {
                        cx.notify();
                    }
                });

                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    /// Tämänhetkinen kunta-koodi joko täydennetystä tai raa'asta tunnuksesta.
    fn current_code(&self, cx: &App) -> Option<String> {
        util::property_code(self.property_id.read(cx).value().as_ref())
    }

    /// Käynnistää haun taustasäikeessä.
    fn start_run(&mut self, cx: &mut Context<Self>) {
        if self.running {
            return;
        }

        self.error = None;
        self.notice = None;

        let form = RunForm {
            api_key: self.opts.api_key.clone().unwrap_or_default(),
            property_id: self.property_id.read(cx).value().to_string(),
        };

        let prepared = match prepare_run(
            &form,
            &mut self.municipalities,
            self.municipality_input.read(cx).value().as_ref(),
        ) {
            Ok(prepared) => prepared,
            Err(error) => {
                self.error = Some(error);
                cx.notify();
                return;
            }
        };

        let options = RunOptions {
            property_id: prepared.property_id,
            api_key: prepared.api_key,
            municipality: prepared.municipality,
        };

        self.logs.clear();
        self.logs.push("Aloitetaan haku...".to_string());
        self.log_scroll.scroll_to_bottom();
        self.result = None;
        self.exported.clear();
        self.running = true;
        self.tab = Tab::Stands;

        let (log_tx, log_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        self.log_rx = Some(log_rx);
        self.done_rx = Some(done_rx);

        std::thread::spawn(move || {
            let result = run_worker(options, log_tx);
            let _ = done_tx.send(result);
        });

        cx.notify();
    }

    /// Kirjoittaa Excel- ja KML-tiedostot valittuun kansioon.
    fn start_export(&mut self, cx: &mut Context<Self>) {
        if self.exporting {
            return;
        }
        let Some(valuation) = self.result.as_ref() else {
            return;
        };

        let dir_text = self.output_dir.read(cx).value().to_string();
        if dir_text.is_empty() {
            self.error = Some("Anna tulostekansio.".to_string());
            cx.notify();
            return;
        }
        let dir = util::expand_path(&dir_text);

        let valuation = valuation.clone();
        let property_id = valuation.property_id.clone();
        let (tx, rx) = mpsc::channel();
        self.export_rx = Some(rx);
        self.exporting = true;
        self.exported.clear();
        self.error = None;
        self.notice = None;

        std::thread::spawn(move || {
            let result = (|| -> color_eyre::Result<Vec<PathBuf>> {
                std::fs::create_dir_all(&dir)?;
                let excel_path = dir.join(util::generate_filename(&property_id, ".xlsx"));
                let kml_path = dir.join(util::generate_filename(&property_id, ".kml"));
                pipeline::write_excel(&valuation, &excel_path)?;
                pipeline::write_kml(&valuation, &kml_path)?;
                Ok(vec![kml_path, excel_path])
            })();

            let message = match result {
                Ok(paths) => ExportMessage::Done(paths),
                Err(error) => ExportMessage::Error(format!("{error:#}")),
            };
            let _ = tx.send(message);
        });

        cx.notify();
    }

    /// Lukee taustasäikeiden viestit. Palauttaa `true`, jos tila muuttui.
    fn poll(&mut self) -> bool {
        let mut changed = false;

        if let Some(rx) = self.log_rx.take() {
            for line in rx.try_iter() {
                self.logs.push(line);
                changed = true;
            }
            if changed {
                self.log_scroll.scroll_to_bottom();
            }
            self.log_rx = Some(rx);
        }

        if let Some(rx) = self.done_rx.take() {
            match rx.try_recv() {
                Ok(Ok(valuation)) => {
                    self.result = Some(valuation);
                    self.running = false;
                    self.log_rx = None;
                    self.tab = Tab::Stands;
                    self.notice = Some("Arvio valmis.".to_string());
                    changed = true;
                }
                Ok(Err(error)) => {
                    self.error = Some(error);
                    self.running = false;
                    self.log_rx = None;
                    changed = true;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.done_rx = Some(rx);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.running = false;
                    self.log_rx = None;
                    self.error = Some("Taustatyö keskeytyi odottamatta.".to_string());
                    changed = true;
                }
            }
        }

        if let Some(rx) = self.export_rx.take() {
            match rx.try_recv() {
                Ok(ExportMessage::Done(paths)) => {
                    self.exported = paths;
                    self.exporting = false;
                    self.notice = Some("Tiedostot tallennettu.".to_string());
                    changed = true;
                }
                Ok(ExportMessage::Error(error)) => {
                    self.exporting = false;
                    self.error = Some(error);
                    changed = true;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.export_rx = Some(rx);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.exporting = false;
                    self.error = Some("Tiedostojen tallennus keskeytyi.".to_string());
                    changed = true;
                }
            }
        }

        changed
    }

    fn header(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let has_key = !self.opts.api_key.as_ref().is_some_and(|s| s.is_empty());

        let title = match self.screen {
            Screen::Settings => div()
                .flex()
                .items_center()
                .gap_2()
                .child(icon_button(
                    "back-to-main",
                    IconName::ArrowLeft,
                    cx.listener(|this, _, _, cx| {
                        this.screen = Screen::Main;
                        this.notice = None;
                        this.error = None;
                        settings::save_options(&this.opts);
                        cx.notify();
                    }),
                    &self.opts.palette,
                ))
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(self.opts.palette.text.hsla())
                        .child("Asetukset"),
                ),
            Screen::Palette => div()
                .flex()
                .items_center()
                .gap_2()
                .child(icon_button(
                    "back-to-settings",
                    IconName::ArrowLeft,
                    cx.listener(|this, _, _, cx| {
                        this.screen = Screen::Settings;
                        this.notice = Some("Muista tallentaa värit!".to_owned());
                        this.error = None;
                        settings::save_options(&this.opts);
                        cx.notify();
                    }),
                    &self.opts.palette,
                ))
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(self.opts.palette.text.hsla())
                        .child("Asetukset"),
                ),
            Screen::Main => div()
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .text_size(px(20.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(self.opts.palette.text.hsla())
                        .child("Metsävaluaatio"),
                )
                .text_color(self.opts.palette.muted.hsla())
                .child(VERSION),
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(58.))
            .px_5()
            .bg(self.opts.palette.panel.hsla())
            .border_b_1()
            .border_color(self.opts.palette.border.hsla())
            .child(title)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(12.))
                    .text_color(if has_key {
                        self.opts.palette.green.hsla()
                    } else {
                        self.opts.palette.amber.hsla()
                    })
                    .child(if has_key {
                        "● API-avain asetettu"
                    } else {
                        "● API-avain puuttuu"
                    })
                    .when(self.screen == Screen::Main, |right| {
                        right.child(icon_button(
                            "open-settings",
                            IconName::Settings,
                            cx.listener(|this, _, _, cx| {
                                this.screen = Screen::Settings;
                                cx.notify();
                            }),
                            &self.opts.palette,
                        ))
                    }),
            )
            .into_any_element()
    }

    fn sidebar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.sidebar_open {
            let form = self.form(cx);

            div()
                .flex()
                .flex_col()
                .h_full()
                .w(px(360.))
                .flex_shrink_0()
                .bg(self.opts.palette.panel.hsla())
                .border_r_1()
                .border_color(self.opts.palette.border.hsla())
                .child(self.sidebar_toggle(cx))
                .child(
                    div()
                        .id("sidebar-scroll")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h(px(0.))
                        .overflow_y_scroll()
                        .p_4()
                        .child(form),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_col()
                .h_full()
                .w(px(56.))
                .flex_shrink_0()
                .bg(self.opts.palette.panel.hsla())
                .border_r_1()
                .border_color(self.opts.palette.border.hsla())
                .child(self.sidebar_toggle(cx))
                .into_any_element()
        }
    }

    fn sidebar_toggle(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let icon = match self.sidebar_open {
            true => IconName::PanelLeftClose,
            false => IconName::PanelLeftOpen,
        };
        div()
            .flex()
            .flex_col()
            .ml_auto()
            .p_3()
            .bg(self.opts.palette.panel.hsla())
            .child(icon_button(
                "sidebar-toggle",
                icon,
                cx.listener(|this, _, _, cx| {
                    this.sidebar_open = !this.sidebar_open;
                    cx.notify();
                }),
                &self.opts.palette,
            ))
            .into_any_element()
    }

    fn form(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let code = util::pad_municipality_code(self.current_code(cx));
        let known = code
            .as_ref()
            .and_then(|code| self.municipalities.get(code))
            .cloned();

        let mut form = div().flex().flex_col().gap_3().w_full();

        form = form
            .child(section_title("Haku", &self.opts.palette))
            .child(field_label("Kiinteistötunnus", &self.opts.palette))
            .child(Input::new(&self.property_id).bg(self.opts.palette.input_bg.hsla()));

        form = form.child(match known {
            Some(name) => div()
                .flex()
                .flex_col()
                .gap_1()
                .child(field_label("Kunta", &self.opts.palette))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(self.opts.palette.text.hsla())
                        .child(format!("{name} ({})", code.unwrap_or_default())),
                )
                .into_any_element(),
            None => match code {
                Some(code) => div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(field_label(
                        format!("Kunta (koodi {code})"),
                        &self.opts.palette,
                    ))
                    .child(
                        Input::new(&self.municipality_input).bg(self.opts.palette.input_bg.hsla()),
                    )
                    .child(muted_text(
                        "Nimi tallennetaan, jotta sitä ei kysytä uudelleen.",
                        &self.opts.palette,
                    ))
                    .into_any_element(),
                None => muted_text("Syötä ensin kiinteistötunnus.", &self.opts.palette),
            },
        });

        // Sovelluksen laajuiset asetukset (API-avain, GeoPackage) ovat omalla
        // asetussivullaan, jonne pääsee yläpalkin rataskuvakkeesta.
        if self.opts.api_key.as_ref().is_some_and(|s| s.is_empty()) {
            form = form.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .bg(self.opts.palette.input_bg.hsla())
                    .border_1()
                    .border_color(self.opts.palette.amber.hsla())
                    .rounded_md()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(self.opts.palette.amber.hsla())
                            .child("MML API-avain puuttuu"),
                    )
                    .child(muted_text(
                        "Lisää avain asetuksista ennen kuin haet arvion.",
                        &self.opts.palette,
                    ))
                    .child(secondary_button(
                        "sidebar-open-settings",
                        "Avaa asetukset",
                        true,
                        cx.listener(|this, _, _, cx| {
                            this.screen = Screen::Settings;
                            cx.notify();
                        }),
                        self.opts.palette.text.hsla(),
                        &self.opts.palette,
                    )),
            );
        }

        let button_text = if self.running {
            "Haetaan..."
        } else {
            "Hae arvio"
        };
        form = form.child(primary_button(
            "run",
            button_text,
            !self.running,
            cx.listener(|this, _, _, cx| this.start_run(cx)),
            &self.opts.palette,
        ));

        if self.running {
            form = form.child(muted_text(
                "Haetaan tietoja verkosta...",
                &self.opts.palette,
            ));
        }

        if let Some(notice) = &self.notice {
            form = form.child(
                div()
                    .text_size(px(13.))
                    .text_color(self.opts.palette.green.hsla())
                    .child(notice.clone()),
            );
        }

        form = form
            .child(div().h(px(1.)).w_full().bg(self.opts.palette.border.hsla()))
            .child(field_label("Tulostekansio", &self.opts.palette))
            .child(Input::new(&self.output_dir).bg(self.opts.palette.input_bg.hsla()))
            .child(muted_text(
                "Excel- ja KML-tiedostot kirjoitetaan tähän kansioon.",
                &self.opts.palette,
            ))
            .child(secondary_button(
                "export",
                "Tallenna Excel + KML",
                self.result.is_some() && !self.exporting && !self.running,
                cx.listener(|this, _, _, cx| this.start_export(cx)),
                self.opts.palette.text.hsla(),
                &self.opts.palette,
            ));

        if self.exporting {
            form = form.child(muted_text("Kirjoitetaan tiedostoja...", &self.opts.palette));
        }

        if !self.exported.is_empty() {
            let mut exported = div().flex().flex_col().gap_1();
            for path in &self.exported {
                exported = exported.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().text_color(self.opts.palette.green.hsla()).child("✓"))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.))
                                .text_size(px(11.))
                                .font_family("monospace")
                                .text_color(self.opts.palette.text.hsla())
                                .child(path.display().to_string()),
                        ),
                );
            }
            form = form.child(exported);
        }

        form = form.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(small_button(
                    "open-mymaps",
                    "Google My Maps",
                    |_, _, _| {
                        metsaval_core::maps::open_browser("https://www.google.com/mymaps");
                    },
                    &self.opts.palette,
                ))
                .child(small_button(
                    "open-output",
                    "Avaa tulostekansio",
                    cx.listener(|this, _, _, cx| {
                        let dir = this.output_dir.read(cx).value().to_string();
                        if !dir.is_empty() {
                            metsaval_core::maps::open_browser(
                                &util::expand_path(&dir).display().to_string(),
                            );
                        }
                    }),
                    &self.opts.palette,
                )),
        );

        form.into_any_element()
    }

    fn welcome(&self) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_5()
            .bg(self.opts.palette.panel.hsla())
            .border_1()
            .border_color(self.opts.palette.border.hsla())
            .rounded_lg()
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(self.opts.palette.text.hsla())
                    .child("Metsäomaisuuden arvio"),
            )
            .child(muted_text(
                "Syötä kiinteistötunnus ja hae arvio. Ohjelma hakee kiinteistön rajat, \
                 metsävarakuviot ja puustotiedot sekä määrittää laskennallisen arvon.",
                &self.opts.palette,
            ))
            .child(muted_text(
                "Tulokset voi tallentaa Excel-yhteenvetona ja Google Maps -tasona (KML).",
                &self.opts.palette,
            ))
            .into_any_element()
    }

    fn content(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut root = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.))
            .min_h(px(0.))
            .gap_3()
            .p_5()
            .bg(self.opts.palette.bg.hsla());

        let mut error_banner = None;
        if let Some(error) = &self.error {
            error_banner = Some(
                div()
                    .p_3()
                    .bg(rgb(0x3a1818))
                    .border_1()
                    .border_color(rgb(0x963737))
                    .rounded_md()
                    .text_size(px(13.))
                    .text_color(self.opts.palette.red.hsla())
                    .child(error.clone())
                    .into_any_element(),
            );
        }

        if let Some(error) = error_banner {
            root = root.child(error);
        }

        let Some(valuation) = self.result.as_ref() else {
            return root
                .child(self.welcome())
                .child(section_title("Tapahtumat", &self.opts.palette))
                .child(self.log_view())
                .into_any_element();
        };

        root = root
            .child(self.result_header(valuation))
            .child(self.stats(valuation))
            .child(self.tabs_row(cx));

        root = root.child(match self.tab {
            Tab::Stands => self.stands_table(cx),
            Tab::Species => self.species_table(cx),
            Tab::Log => self.log_view(),
        });

        root.into_any_element()
    }

    fn result_header(&self, valuation: &Valuation) -> AnyElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(self.opts.palette.text.hsla())
                            .child(valuation.property_id.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(self.opts.palette.muted.hsla())
                            .child(valuation.municipality.clone().unwrap_or_default()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .justify_end()
                    .text_size(px(11.))
                    .text_color(self.opts.palette.muted.hsla())
                    .child(format!(
                        "{} palstaa · {}",
                        valuation.parcel_count, valuation.stand_layer,
                    )),
            )
            .into_any_element()
    }

    fn stats(&self, valuation: &Valuation) -> AnyElement {
        let net_color = if valuation.total_value() >= 0.0 {
            self.opts.palette.green.hsla()
        } else {
            self.opts.palette.red.hsla()
        };
        let neutral = self.opts.palette.text.hsla();

        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(stat_card(
                "Laskennallinen arvo",
                util::fmt_eur(valuation.total_value()),
                net_color,
                &self.opts.palette,
            ))
            .child(stat_card(
                "Kiinteistön ala",
                format!("{} ha", util::fmt_fi(valuation.property_area_ha, 2)),
                neutral,
                &self.opts.palette,
            ))
            .child(stat_card(
                "Kuvioiden ala",
                format!("{} ha", util::fmt_fi(valuation.totals.area_ha, 2)),
                neutral,
                &self.opts.palette,
            ))
            .child(stat_card(
                "Puusto",
                format!("{} m³", util::fmt_fi(valuation.totals.volume_m3, 0)),
                neutral,
                &self.opts.palette,
            ))
            .child(stat_card(
                "Tulot",
                util::fmt_eur(valuation.totals.income_eur),
                neutral,
                &self.opts.palette,
            ))
            .child(stat_card(
                "Muuttuvat kulut",
                util::fmt_eur(valuation.totals.costs_eur),
                neutral,
                &self.opts.palette,
            ))
            .child(stat_card(
                "Kiinteät kulut",
                util::fmt_eur(valuation.fixed_costs),
                neutral,
                &self.opts.palette,
            ))
            .child(stat_card(
                "Kuvioita",
                valuation.totals.stand_count.to_string(),
                neutral,
                &self.opts.palette,
            ))
            .into_any_element()
    }

    fn tabs_row(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(tab_button(
                "tab-stands",
                "Kuviot",
                self.tab == Tab::Stands,
                cx.listener(|this, _, _, cx| {
                    this.tab = Tab::Stands;
                    cx.notify();
                }),
                &self.opts.palette,
            ))
            .child(tab_button(
                "tab-species",
                "Puulajit",
                self.tab == Tab::Species,
                cx.listener(|this, _, _, cx| {
                    this.tab = Tab::Species;
                    cx.notify();
                }),
                &self.opts.palette,
            ))
            .child(tab_button(
                "tab-log",
                "Loki",
                self.tab == Tab::Log,
                cx.listener(|this, _, _, cx| {
                    this.tab = Tab::Log;
                    cx.notify();
                }),
                &self.opts.palette,
            ))
            .child(div().flex_1())
            .child(small_button(
                "cycle-sorting",
                format!("Järjestys: {}", self.get_sorting()),
                move |_, _, cx| {
                    this.update(cx, |this, cx| {
                        this.cycle_sorting();
                        cx.notify();
                    });
                },
                &self.opts.palette,
            ))
            .child(self.filter_popup(cx))
            .into_any_element()
    }

    fn log_view(&self) -> AnyElement {
        div()
            .id("log-scroll")
            .flex()
            .flex_col()
            .gap_1()
            .flex_1()
            .min_h(px(0.))
            .p_3()
            .bg(self.opts.palette.panel.hsla())
            .border_1()
            .border_color(self.opts.palette.border.hsla())
            .rounded_md()
            .overflow_y_scroll()
            .track_scroll(&self.log_scroll)
            .when(self.logs.is_empty(), |view| {
                view.child(muted_text("Ei tapahtumia.", &self.opts.palette))
            })
            .children(
                self.logs
                    .iter()
                    .map(|line| {
                        div()
                            .text_size(px(12.))
                            .font_family("monospace")
                            .text_color(self.opts.palette.text.hsla())
                            .child(line.clone())
                    })
                    .collect::<Vec<_>>(),
            )
            .into_any_element()
    }
}

impl Render for MetsavalApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let header = self.header(cx);

        let body = match self.screen {
            Screen::Settings => self.settings_page(cx),
            Screen::Palette => self.palette_page(),
            Screen::Main => {
                let sidebar = self.sidebar(cx);
                let content = self.content(cx);

                div()
                    .flex()
                    .flex_1()
                    .min_h(px(0.))
                    .child(sidebar)
                    .child(content)
                    .into_any_element()
            }
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(self.opts.palette.bg.hsla())
            .text_size(px(13.))
            .text_color(self.opts.palette.text.hsla())
            .child(header)
            .child(body)
    }
}
