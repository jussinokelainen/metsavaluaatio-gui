use std::fs;

use color_eyre::{Result, eyre::eyre};

use gpui_kit::base::ColorPickerState;
use gpui_kit::component::color_picker::ColorPicker;
use gpui_kit::component::input::{Input, InputContentType, InputState};
use gpui_kit::{AnyElement, Context, Entity, IntoElement, Window, div, prelude::*, px, rgb};
use serde::{Deserialize, Serialize};

use std::collections::HashMap;
use std::path::PathBuf;

use crate::app::MetsavalApp;
use crate::ui::{Palette, PaletteInput, palette_card, secondary_button, settings_card};
use crate::{app::Screen, settings, util};

/// CLI:n config.toml-rakenne.
#[derive(Deserialize)]
struct CliConfig {
    api_key: String,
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
    pub fn new(window: &mut Window, cx: &mut Context<MetsavalApp>, opts: &GlobalOptions) -> Self {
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

/// `~/.config/metsavaluaatio/config.toml` (sama kuin CLI käyttää).
pub fn cli_config_file() -> Option<PathBuf> {
    let config_dir = dirs::home_dir()?.join(".config/metsavaluaatio");
    fs::create_dir_all(&config_dir).ok()?;
    Some(config_dir.join("config.toml"))
}

/// Lukee .config hakemistosta (nykyään käytössä vain CLI työkalussa)
/// tallennetun MML API-avaimen, jos sellainen on.
pub fn load_cli_api_key() -> Option<String> {
    let content = fs::read_to_string(cli_config_file()?).ok()?;
    let config: CliConfig = toml::from_str(&content).ok()?;
    Some(config.api_key)
}

fn data_dir() -> Option<PathBuf> {
    let data_dir = dirs::home_dir()?.join(".local/share/metsavaluaatio");
    fs::create_dir_all(&data_dir).ok()?;
    Some(data_dir)
}

/// `~/.local/share/metsavaluaatio/options.json`
fn options_file_path() -> Option<PathBuf> {
    Some(data_dir()?.join("options.json"))
}

/// `~/.local/share/metsavaluaatio/municipalities.json` (sama kuin CLI käyttää).
fn municipalities_file_path() -> Option<PathBuf> {
    Some(data_dir()?.join("municipalities.json"))
}

/// Lataa ohjelman asetukset. Jos asetusten lataaminen epäonnistuu, palauttaa
/// vakio asetukset
pub fn load_options() -> GlobalOptions {
    let Some(path) = options_file_path() else {
        return GlobalOptions::default();
    };
    let Ok(json) = fs::read_to_string(path) else {
        return GlobalOptions::default();
    };
    serde_json::from_str(&json).unwrap_or_default()
}

/// Tallentaa asetukset
pub fn save_options(opts: &GlobalOptions) {
    let Some(path) = options_file_path() else {
        return;
    };
    if let Ok(json) = serde_json::to_string_pretty(opts) {
        let _ = fs::write(path, json);
    }
}

/// Lukee tallennetut kunta-koodi -> kunta-nimi -parit.
pub fn load_municipalities() -> HashMap<String, String> {
    let Some(path) = municipalities_file_path() else {
        return HashMap::new();
    };
    let Ok(json) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    serde_json::from_str(&json).unwrap_or_default()
}

/// Tallentaa kunta-koodi -> kunta-nimi -parit.
pub fn save_municipalities(municipalities: &HashMap<String, String>) {
    let Some(path) = municipalities_file_path() else {
        return;
    };
    if let Ok(json) = serde_json::to_string_pretty(municipalities) {
        let _ = fs::write(path, json);
    }
}

/// Poistaa kaikki tallennetut kunnat
pub fn clear_saved_municipalities() -> Result<()> {
    if let Some(path) = municipalities_file_path() {
        fs::remove_file(path)?;
    } else {
        return Err(eyre!("Kunta-lista tiedostoa ei löytynyt"));
    }
    Ok(())
}

impl MetsavalApp {
    fn set_all_opts(&mut self, cx: &mut Context<Self>, new_opts: GlobalOptions) {
        self.opts = new_opts;
        settings::save_options(&self.opts);
        self.set_global_theme(cx);
    }

    /// Sovelluksen laajuiset väriasetukset.
    pub fn palette_page(&mut self) -> AnyElement {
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
    pub fn settings_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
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
}
