use color_eyre::Result;
use serde::Deserialize;

use crate::VERSION;

const API_URL: &str =
    "https://api.github.com/repos/jussinokelainen/metsavaluaatio-gui/releases/latest";

#[derive(Deserialize, Debug)]
struct VersionString {
    name: String,
}

/// Checks if the current app version is older than the
/// newest release on github, returns None or (old, new) if
/// a newer version was found
pub fn check_update() -> Option<(String, String)> {
    let latest_str = get_latest_version()?;
    let latest = version_compare::Version::from(&latest_str.name);
    let current = version_compare::Version::from(&VERSION);

    if let Some(latest) = latest
        && let Some(current) = current
        && current.lt(&latest)
    {
        // Current version is less than the latest one
        Some((VERSION.to_owned(), latest_str.name))
    } else {
        // Current version is same or newer than latest one
        None
    }
}

/// Returns the latest release as Version struct.
/// Returns None if there was an error somewhere while
/// fetching the releases or parsing them
fn get_latest_version() -> Option<VersionString> {
    let Ok(versions) = get_response() else {
        return None;
    };
    let Ok(text) = versions.text() else {
        return None;
    };
    let versions: Result<VersionString, serde_json::Error> = serde_json::from_str(&text);
    versions.ok()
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
