use color_eyre::Result;
use gpui_kit::base::input::InputEvent;
use gpui_kit::base::{Checkbox, CheckboxIndicator, CheckboxState, ColorPickerState, Popup};
use gpui_kit::component::color_picker::ColorPicker;
use gpui_kit::component::input::{Input, InputContentType, InputState};
use gpui_kit::component::{IconName, ThemeToken};
use gpui_kit::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, ScrollHandle,
    Subscription, Window, div, prelude::*, px, rgb,
};
use metsaval_core::consts::{Cutting, Species};
use metsaval_core::model::{SpeciesSummary, StandValue};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;
use std::fmt::Display;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use crate::form::{RunForm, prepare_run};
use crate::pipeline::{self, RunOptions, Valuation, run_worker};
use crate::tables::Sorting;
use crate::ui::{
    Palette, PaletteInput, field_label, icon_button, muted_text, palette_card, primary_button,
    secondary_button, section_title, settings_card, small_button, stat_card, tab_button,
};
use crate::{VERSION, tables, util};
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

#[derive(Clone)]
pub struct CuttingFilters {
    harvennus: bool,
    ensiharvennus: bool,
    uudistus: bool,
    muu: bool,
}

#[derive(Clone)]
pub struct WoodSpeciesFilter {
    kuusi: bool,
    manty: bool,
    koivu: bool,
    muu: bool,
}

// SIIRRÄ TÄÄ STRUCTI MUUALLE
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
    fn set_global_theme(&self, cx: &mut Context<Self>) {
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

    fn set_all_opts(&mut self, cx: &mut Context<Self>, new_opts: GlobalOptions) {
        self.opts = new_opts;
        settings::save_options(&self.opts);
        self.set_global_theme(cx);
    }

    /// Sovelluksen laajuiset väriasetukset.
    fn palette_page(&mut self) -> AnyElement {
        let mut page = div()
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .max_w(px(760.))
            .mx_auto();

        if let Some(error) = &self.error {
            page = page.child(
                div()
                    .p_3()
                    .bg(rgb(0x3a1818))
                    .border_1()
                    .border_color(rgb(0x963737))
                    .rounded_md()
                    .text_size(px(13.))
                    .text_color(self.opts.palette.red.hsla())
                    .child(error.clone()),
            );
        }

        if let Some(notice) = &self.notice {
            page = page.child(
                div()
                    .p_3()
                    .bg(self.opts.palette.input_bg.hsla())
                    .border_1()
                    .border_color(self.opts.palette.border.hsla())
                    .rounded_md()
                    .text_size(px(13.))
                    .text_color(self.opts.palette.green.hsla())
                    .child(notice.clone()),
            );
        }

        // Saattaa olla turha nyt kun tällä ei enää oo taustaväriä, mutta jos
        // tulevaisuudessa haluaa muuttaa kaikkien värivalitsimien asetuksia
        // nii se onnistuu tästä hyvin
        let new_picker =
            |entity: &Entity<ColorPickerState>| -> ColorPicker { ColorPicker::new(entity) };

        let bg_card = palette_card(
            "Taustaväri",
            new_picker(&self.opts_input.palette.bg),
            &self.opts.palette,
        );
        let input_bg_card = palette_card(
            "Kentän tausta",
            new_picker(&self.opts_input.palette.input_bg),
            &self.opts.palette,
        );
        let border_card = palette_card(
            "Reunat",
            new_picker(&self.opts_input.palette.border),
            &self.opts.palette,
        );
        let accent_card = palette_card(
            "Aksenttiväri",
            new_picker(&self.opts_input.palette.accent),
            &self.opts.palette,
        );
        let panel_card = palette_card(
            "Paneelin väri",
            new_picker(&self.opts_input.palette.panel),
            &self.opts.palette,
        );
        let text_card = palette_card(
            "Tekstin väri",
            new_picker(&self.opts_input.palette.text),
            &self.opts.palette,
        );
        let muted_card = palette_card(
            "Tumma väri",
            new_picker(&self.opts_input.palette.muted),
            &self.opts.palette,
        );
        let green_card = palette_card(
            "Vihreä",
            new_picker(&self.opts_input.palette.green),
            &self.opts.palette,
        );
        let red_card = palette_card(
            "Punainen",
            new_picker(&self.opts_input.palette.red),
            &self.opts.palette,
        );
        let amber_card = palette_card(
            "Oranssi",
            new_picker(&self.opts_input.palette.amber),
            &self.opts.palette,
        );

        let error_bg_card = palette_card(
            "Virheen tausta",
            new_picker(&self.opts_input.palette.error_bg),
            &self.opts.palette,
        );
        let error_border_card = palette_card(
            "Virheen ulkoreuna",
            new_picker(&self.opts_input.palette.error_border),
            &self.opts.palette,
        );

        div()
            .id("palette-settings-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .bg(self.opts.palette.bg.hsla())
            .p_5()
            .child(
                page.flex()
                    .flex_wrap()
                    .gap_4()
                    .child(bg_card)
                    .child(input_bg_card)
                    .child(border_card)
                    .child(accent_card)
                    .child(panel_card)
                    .child(text_card)
                    .child(muted_card)
                    .child(green_card)
                    .child(red_card)
                    .child(amber_card)
                    .child(error_bg_card)
                    .child(error_border_card),
            )
            .into_any_element()
    }

    /// Sovelluksen laajuiset asetukset. Uudet asetukset voi lisätä omiksi
    /// korteikseen tänne.
    fn settings_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut page = div()
            .flex()
            .flex_col()
            .gap_4()
            .w_full()
            .max_w(px(760.))
            .mx_auto();

        if let Some(error) = &self.error {
            page = page.child(
                div()
                    .p_3()
                    .bg(self.opts.palette.error_bg.hsla())
                    .border_1()
                    .border_color(self.opts.palette.error_border.hsla())
                    .rounded_md()
                    .text_size(px(13.))
                    .text_color(self.opts.palette.red.hsla())
                    .child(error.clone()),
            );
        }

        if let Some(notice) = &self.notice {
            page = page.child(
                div()
                    .p_3()
                    .bg(self.opts.palette.input_bg.hsla())
                    .border_1()
                    .border_color(self.opts.palette.border.hsla())
                    .rounded_md()
                    .text_size(px(13.))
                    .text_color(self.opts.palette.green.hsla())
                    .child(notice.clone()),
            );
        }

        let api_key_card = settings_card(
            "MML API-avain",
            "Tallenna henkilökohtainen MML API-avain (vaaditaan jotta ohjelmaa voi käyttää)."
                .to_string(),
            div().flex().flex_col().gap_2().child(
                Input::new(&self.opts_input.api_key)
                    .content_type(InputContentType::Password)
                    .mask_toggle()
                    .bg(self.opts.palette.input_bg.hsla()),
            ),
            &self.opts.palette,
        );

        let gpkg_age_card = settings_card(
            "GeoPackagen säilytysaika",
            "Aika päivissä kunnes GeoPackaget poistetaan automaattisesti (vakio: 14)",
            div().flex().flex_col().gap_2().child(
                Input::new(&self.opts_input.gpkg_age_days).bg(self.opts.palette.input_bg.hsla()),
            ),
            &self.opts.palette,
        );

        let save_settings_card = div().flex().flex_col().rounded_lg().child(secondary_button(
            "save-settings",
            "Tallenna Asetukset",
            true,
            cx.listener(|this, _, _, cx| {
                this.error = None;
                let key = this.opts_input.api_key.read(cx).value().to_string();
                let new_palette = match Palette::from_input(&this.opts_input.palette, cx) {
                    Ok(new) => new,
                    Err(e) => {
                        this.notice = None;
                        this.error = Some(e);
                        this.opts.palette.clone()
                    }
                };

                let age_str = this.opts_input.gpkg_age_days.read(cx).value().to_string();
                let new_age = match age_str.parse::<i64>() {
                    Ok(age) => age,
                    Err(e) => {
                        this.notice = None;
                        this.error = Some(format!(
                            "Asetusten tallennus epäonnistui (GeoPackagen säilytysaika): {e:#}"
                        ));
                        // Vakio säilytysaika, tän ei pitäis ikinä tallentua
                        14
                    }
                };

                if this.error.is_none() {
                    this.set_all_opts(
                        cx,
                        GlobalOptions {
                            api_key: Some(key),
                            gpkg_age_days: new_age,
                            palette: new_palette,
                        },
                    );
                    this.notice = Some("Asetukset tallennettu!".to_string());
                    this.error = None
                }

                cx.notify();
            }),
            self.opts.palette.green.hsla(),
            &self.opts.palette,
        ));

        let palette_screen_card = div().flex().flex_col().rounded_lg().child(secondary_button(
            "palette-settings",
            "Väripaletin Asetukset",
            true,
            cx.listener(|this, _, _, cx| {
                this.screen = Screen::Palette;
                cx.notify();
            }),
            self.opts.palette.text.hsla(),
            &self.opts.palette,
        ));

        let empty_gpkg_cache_card = settings_card(
            "Tyhjennä GeoPackaget",
            format!(
                "Poistaa kaikki ladatut Geopackaget (Välimuistin koko: {})",
                util::get_readable_gpkg_cache_size()
            ),
            div().flex().flex_col().gap_2().child(secondary_button(
                "settings-empty-cache",
                "Poista ladatut GeoPackaget",
                true,
                cx.listener(|this, _, _, cx| {
                    match util::clear_gpkg_cache() {
                        Ok(_) => {
                            this.notice = Some("GeoPackage välimuisti tyhjennetty!".to_string());
                            this.error = None
                        }
                        Err(error) => {
                            this.error = Some(format!("Tyhjentäminen epäonnistui: {error:#}"));
                        }
                    }

                    cx.notify();
                }),
                self.opts.palette.red.hsla(),
                &self.opts.palette,
            )),
            &self.opts.palette,
        );

        let empty_municipalities_card = settings_card(
            "Tyhjennä kuntamuisti",
            "Poistaa kaikki tallennetut kunnat",
            div().flex().flex_col().gap_2().child(secondary_button(
                "settings-empty-municipalities",
                "Poista tallennetut kunnat",
                true,
                cx.listener(|this, _, _, cx| {
                    match settings::clear_saved_municipalities() {
                        Ok(_) => {
                            this.municipalities = HashMap::new();
                            this.notice = Some("Kuntamuisti tyhjennetty!".to_string());
                            this.error = None
                        }
                        Err(error) => {
                            this.error = Some(format!("Tyhjentäminen epäonnistui: {error:#}"));
                        }
                    }

                    cx.notify();
                }),
                self.opts.palette.red.hsla(),
                &self.opts.palette,
            )),
            &self.opts.palette,
        );

        div()
            .id("settings-scroll")
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .bg(self.opts.palette.bg.hsla())
            .p_5()
            .child(
                page.child(api_key_card)
                    .child(gpkg_age_card)
                    .child(palette_screen_card)
                    .child(save_settings_card)
                    .child(empty_gpkg_cache_card)
                    .child(empty_municipalities_card),
            )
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

    fn get_sorting(&self) -> Box<dyn Display> {
        match self.tab {
            Tab::Stands => Box::new(self.sorting.stand),
            Tab::Species => Box::new(self.sorting.species),
            Tab::Log => Box::new(""),
        }
    }

    fn cycle_sorting(&mut self) {
        match self.tab {
            Tab::Stands => self.sorting.stand.next(),
            Tab::Species => self.sorting.species.next(),
            Tab::Log => {}
        }
    }

    /// Luo Vec<Option<i64>> stand filttereiden stand inputista jota voidaan
    /// käyttää arvioimaan mitkä kuviot näytetään
    fn parse_filters_stands_stands(&self, cx: &mut Context<Self>) -> Vec<Option<i64>> {
        let values = self.filters.stand.stands_input.read(cx).value().to_string();
        let vec: Vec<i64> = values
            .split(",")
            .into_iter()
            .filter_map(|s| s.trim().parse::<i64>().ok())
            .collect();
        vec.into_iter().map(|s| Some(s)).collect()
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
            .into_iter()
            .filter_map(|s| s.trim().parse::<i64>().ok())
            .collect();
        vec.into_iter().map(|s| Some(s)).collect()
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

                let _ = entity.update(cx, |this, cx| {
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

    fn filter_popup(&mut self, cx: &mut Context<Self>) -> Popup {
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

    fn apply_stand_filters(filters: &StandFilters, input: &[StandValue]) -> Vec<StandValue> {
        let mut output = if filters.stands.is_empty() {
            input.to_owned()
        } else {
            input
                .into_iter()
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

        output = output
            .into_iter()
            .filter(|s| included_cuttings.contains(&s.cutting))
            .collect();

        output
    }

    fn stands_table(&self, cx: &mut Context<Self>) -> AnyElement {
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
                MetsavalApp::apply_stand_filters(&this.filters.stand, &valuation.stand_values);

            range
                .filter_map(|index| {
                    filtered
                        .get(index)
                        .map(|value| tables::stand_row(index, value, &this.opts.palette))
                })
                .collect::<Vec<_>>()
        });

        tables::table(
            "stands",
            &tables::STAND_COLUMNS,
            count,
            rows,
            &self.opts.palette,
        )
    }

    fn apply_species_filters(
        filters: &SpeciesFilters,
        input: &[SpeciesSummary],
    ) -> Vec<SpeciesSummary> {
        let mut output = if filters.stands.is_empty() {
            input.to_owned()
        } else {
            input
                .into_iter()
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
        output = output
            .into_iter()
            .filter(|s| included_cuttings.contains(&s.cutting))
            .collect();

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

        output = output
            .into_iter()
            .filter(|s| included_species.contains(&s.species))
            .collect();

        output
    }

    fn species_table(&mut self, cx: &mut Context<Self>) -> AnyElement {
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

            let filtered = MetsavalApp::apply_species_filters(
                &this.filters.species,
                &valuation.species_summary,
            );
            range
                .filter_map(|index| {
                    filtered
                        .get(index)
                        .map(|value| tables::species_row(index, value, &this.opts.palette))
                })
                .collect::<Vec<_>>()
        });

        tables::table(
            "species",
            &tables::SPECIES_COLUMNS,
            count,
            rows,
            &self.opts.palette,
        )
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
