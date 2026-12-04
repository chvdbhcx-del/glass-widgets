//! Glass Widgets Pro: a Gumroad license key unlocks the Pro widgets (`PRO_WIDGETS`) in the gallery. Everything else stays free.
//!
//! * The key is checked once against the Gumroad license API (`POST api.gumroad.com/v2/licenses/verify`, no account or token needed)
//!   and saved in `%APPDATA%\macshell\pro.json`. After that Pro works offline.
//! * Every 30 days a background re-check runs at start-up; only a definite "no" (unknown / disabled key, refund, chargeback) turns Pro
//!   off again. A network error never does.
//! * Cards that are already on the desk keep working without a key: the gate is only in the gallery (adding a new Pro card).
//! * The same key works in Pill (one Gumroad product for both apps); a key activated in Pill (`%APPDATA%\pill\pro.json`) counts here.
//!
//! The code is MIT and public, so this is a convenience lock for honest users, not DRM.
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// The Gumroad product (Settings of the product -> "product_id"); one product for Pill and Glass Widgets.
pub const GUMROAD_PRODUCT_ID: &str = "sv3FFsMHpSlxUxh836aTPQ==";
/// Where people buy a key (opened from the tray menu and the "Pro" prompt).
pub const BUY_URL: &str = "https://chvdbox.gumroad.com/l/widgets-pro";
const VERIFY_URL: &str = "https://api.gumroad.com/v2/licenses/verify";
const RECHECK_SECS: i64 = 30 * 24 * 3600;

/// Widgets that need Pro to be ADDED from the gallery (by `type_id`).
pub const PRO_WIDGETS: &[&str] = &[
    "agents",
    "processes",
    "crypto",
    "ping",
    "diskhealth",
    "downloads",
    "photos",
];

static ACTIVE: AtomicBool = AtomicBool::new(false);
static LOADED: AtomicBool = AtomicBool::new(false);

pub fn is_pro_widget(type_id: &str) -> bool {
    PRO_WIDGETS.contains(&type_id)
}

/// Pro is on (license file present and not revoked).
pub fn active() -> bool {
    if !LOADED.swap(true, Ordering::SeqCst) {
        ACTIVE.store(load().is_some(), Ordering::SeqCst);
    }
    ACTIVE.load(Ordering::SeqCst)
}

/// May this widget be added right now?
pub fn allowed(type_id: &str) -> bool {
    !is_pro_widget(type_id) || active()
}

fn path() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("APPDATA")?)
            .join("macshell")
            .join("pro.json"),
    )
}

fn read(p: &std::path::Path) -> Option<Value> {
    let v: Value = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
    v["key"].as_str().filter(|k| !k.is_empty())?;
    Some(v)
}

/// Pill's license file (`%APPDATA%\pill\pro.json`): a key activated in Pill counts here too.
fn pill_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("pill").join("pro.json"))
}

fn load_own() -> Option<Value> {
    read(&path()?)
}

fn load() -> Option<Value> {
    load_own().or_else(|| read(&pill_path()?))
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn save(key: &str, email: &str) -> Result<(), String> {
    let p = path().ok_or("no APPDATA")?;
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let v = json!({ "key": key, "email": email, "checked": now() });
    std::fs::write(&p, serde_json::to_vec_pretty(&v).unwrap_or_default()).map_err(|e| e.to_string())
}

fn revoke() {
    if let Some(p) = path() {
        let _ = std::fs::remove_file(p);
    }
    ACTIVE.store(pill_path().and_then(|p| read(&p)).is_some(), Ordering::SeqCst);
}

/// What the license API said.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// a paid, not refunded purchase (the buyer's email)
    Valid(String),
    /// a definite "no" (with the reason to show)
    Invalid(String),
    /// no answer we can trust (network, server error): change nothing
    Unknown(String),
}

/// Pure: the HTTP status and body of `licenses/verify` -> verdict.
pub fn parse_verify(status: u32, body: &[u8]) -> Verdict {
    let v: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
    if status == 404 || (status == 200 && v["success"] == false) {
        let msg = v["message"]
            .as_str()
            .unwrap_or("license key not found")
            .to_string();
        return Verdict::Invalid(msg);
    }
    if status != 200 || v["success"] != true {
        return Verdict::Unknown(format!("http {status}"));
    }
    let p = &v["purchase"];
    if p["refunded"] == true || p["chargebacked"] == true || p["disputed"] == true {
        return Verdict::Invalid("purchase refunded".into());
    }
    if p["subscription_ended_at"].as_str().is_some()
        || p["subscription_failed_at"].as_str().is_some()
    {
        return Verdict::Invalid("subscription ended".into());
    }
    Verdict::Valid(p["email"].as_str().unwrap_or("").to_string())
}

fn form_enc(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn verify(key: &str, count_use: bool) -> Verdict {
    if GUMROAD_PRODUCT_ID.is_empty() {
        return Verdict::Unknown("Pro is not set up in this build".into());
    }
    let form = format!(
        "product_id={}&license_key={}&increment_uses_count={count_use}",
        form_enc(GUMROAD_PRODUCT_ID),
        form_enc(key)
    );
    match crate::net::http_post_form(VERIFY_URL, &form, 15_000, 256 << 10) {
        Ok((status, body)) => parse_verify(status, &body),
        Err(e) => Verdict::Unknown(e),
    }
}

/// Blocking (call from a worker thread): check `key` and turn Pro on. Ok(email) or Err(reason to show).
pub fn activate(key: &str) -> Result<String, String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("empty key".into());
    }
    match verify(key, true) {
        Verdict::Valid(email) => {
            save(key, &email)?;
            ACTIVE.store(true, Ordering::SeqCst);
            LOADED.store(true, Ordering::SeqCst);
            Ok(email)
        }
        Verdict::Invalid(m) | Verdict::Unknown(m) => Err(m),
    }
}

/// Start-up: re-check a saved key once every 30 days on a background thread. Only a definite "no" turns Pro off.
pub fn recheck_in_background() {
    let Some(v) = load_own() else { return };
    if now() - v["checked"].as_i64().unwrap_or(0) < RECHECK_SECS {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("pro-recheck".into())
        .spawn(move || {
            let key = v["key"].as_str().unwrap_or("").to_string();
            match verify(&key, false) {
                Verdict::Valid(email) => {
                    let _ = save(&key, &email);
                }
                Verdict::Invalid(_) => revoke(),
                Verdict::Unknown(_) => {}
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts() {
        let ok = br#"{"success":true,"uses":1,"purchase":{"email":"a@b.c","refunded":false,"chargebacked":false,"subscription_ended_at":null}}"#;
        assert_eq!(parse_verify(200, ok), Verdict::Valid("a@b.c".into()));
        let refunded = br#"{"success":true,"purchase":{"email":"a@b.c","refunded":true}}"#;
        assert!(matches!(parse_verify(200, refunded), Verdict::Invalid(_)));
        let missing = br#"{"success":false,"message":"That license does not exist for the provided product."}"#;
        assert_eq!(
            parse_verify(404, missing),
            Verdict::Invalid("That license does not exist for the provided product.".into())
        );
        assert!(matches!(parse_verify(500, b"oops"), Verdict::Unknown(_)));
        assert!(matches!(parse_verify(0, b""), Verdict::Unknown(_)));
    }

    #[test]
    fn gate() {
        assert!(is_pro_widget("ping"));
        assert!(!is_pro_widget("clock"));
        assert_eq!(form_enc("A1-b c+&"), "A1-b%20c%2B%26");
    }

    #[test]
    fn pro_widgets_exist() {
        for id in PRO_WIDGETS {
            assert!(
                crate::registry::global().get(id).is_some(),
                "{id} is not a registered widget"
            );
        }
    }
}
