use color_eyre::Result;
use serde::Deserialize;

use crate::VERSION;

const API_URL: &str =
    "https://api.github.com/repos/jussinokelainen/metsavaluaatio-gui/releases/latest";

#[derive(Deserialize, Debug)]
struct Version {
    name: String,
}

/// Checks if the current app version is older than the
/// newest release on github, returns None or (old, new) if
/// a newer version was found
pub fn check_update() -> Option<(String, String)> {
    let latest = get_latest_version()?;
    if latest.name == VERSION {
        // Current app version matches latest release
        None
    } else {
        // Versions do not match, return them
        Some((VERSION.to_owned(), latest.name))
    }
}

/// Returns the latest release as Version struct.
/// Returns None if there was an error somewhere while
/// fetching the releases or parsing them
fn get_latest_version() -> Option<Version> {
    let Ok(versions) = get_response() else {
        return None;
    };
    let Ok(text) = versions.text() else {
        return None;
    };
    let versions: Result<Version, serde_json::Error> = serde_json::from_str(&text);
    match versions {
        Ok(vec) => Some(vec),
        Err(_) => None,
    }
}

/// Gets the github api response for fetching the latest release
/// for this project, returns it as a Result<Response>
fn get_response() -> Result<reqwest::blocking::Response> {
    let client = reqwest::blocking::Client::new();
    let request = client
        .get(API_URL)
        .header("X-GitHub-Api-Version", "2026-03-10")
        .header("User-Agent", "metsavaluaatio");
    let res = request.send()?;
    Ok(res)
}
