//! Device Profiles: what the app knows about each Sony model before talking to it.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormFactor {
    Earbuds,
    OverEar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    /// Model name as Sony prints it, e.g. "WF-C710N".
    pub model: &'static str,
    pub form_factor: FormFactor,
    /// Tested on real hardware. Every other model is an Unverified Model.
    pub verified: bool,
    /// File name of the product image under `assets/devices/`.
    pub image: &'static str,
}

const PROFILES: &[Profile] = &[
    p("WF-C710N", FormFactor::Earbuds, true, "wf-c700n.png"),
    p("WF-C700N", FormFactor::Earbuds, false, "wf-c700n.png"),
    p("WF-1000XM5", FormFactor::Earbuds, false, "wf-1000xm5.png"),
    p("WF-1000XM4", FormFactor::Earbuds, false, "wf-1000xm4.png"),
    p("LinkBuds S", FormFactor::Earbuds, false, "linkbuds-s.png"),
    p("WH-1000XM6", FormFactor::OverEar, false, "wh-1000xm6.png"),
    p("WH-1000XM5", FormFactor::OverEar, false, "wh-1000xm5.png"),
    p("WH-1000XM4", FormFactor::OverEar, false, "wh-1000xm4.png"),
    p("WH-1000XM3", FormFactor::OverEar, false, "wh-1000xm3.png"),
    p("WH-1000XM2", FormFactor::OverEar, false, "wh-1000xm2.png"),
    p("WH-CH720N", FormFactor::OverEar, false, "wh-ch720n.png"),
    p("WH-CH520", FormFactor::OverEar, false, "wh-ch520.png"),
    p("WH-XB910N", FormFactor::OverEar, false, "wh-xb910n.png"),
    p("WH-XB900N", FormFactor::OverEar, false, "wh-xb900n.png"),
    p("MDR-XB950BT", FormFactor::OverEar, false, "mdr-xb950bt.png"),
];

const fn p(model: &'static str, form_factor: FormFactor, verified: bool, image: &'static str) -> Profile {
    Profile { model, form_factor, verified, image }
}

fn normalize(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase()
}

/// Finds the profile for a Bluetooth device name such as "WF-C710N" or "LE_WF-C710N".
/// The longest matching model wins, so "WH-1000XM5" never matches "WH-1000XM".
pub fn lookup(device_name: &str) -> Option<&'static Profile> {
    let name = normalize(device_name);
    PROFILES
        .iter()
        .filter(|p| name.contains(&normalize(p.model)))
        .max_by_key(|p| p.model.len())
}

/// Whether a Bluetooth device name looks like Sony headphones at all.
pub fn looks_like_sony(device_name: &str) -> bool {
    let upper = device_name.to_ascii_uppercase();
    let n = upper.trim_start_matches("LE_");
    lookup(device_name).is_some()
        || ["WF-", "WH-", "WI-", "MDR-", "LINKBUDS", "ULT WEAR", "INZONE"].iter().any(|p| n.starts_with(p))
}

/// The form factor to draw when the model is not in the table.
pub fn guess_form_factor(device_name: &str) -> FormFactor {
    let n = device_name.to_ascii_uppercase();
    if n.contains("WF-") || n.contains("LINKBUDS") {
        FormFactor::Earbuds
    } else {
        FormFactor::OverEar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_models_regardless_of_prefix_and_case() {
        assert_eq!(lookup("WF-C710N").unwrap().model, "WF-C710N");
        assert_eq!(lookup("LE_wf-c710n").unwrap().model, "WF-C710N");
        assert!(lookup("WF-C710N").unwrap().verified);
        assert!(!lookup("WH-1000XM5").unwrap().verified);
    }

    #[test]
    fn longest_model_wins() {
        assert_eq!(lookup("WH-1000XM5").unwrap().model, "WH-1000XM5");
        assert_eq!(lookup("WF-1000XM4").unwrap().image, "wf-1000xm4.png");
    }

    #[test]
    fn recognises_sony_names() {
        assert!(looks_like_sony("WF-C510"));
        assert!(looks_like_sony("LE_WH-1000XM6"));
        assert!(!looks_like_sony("AirPods Pro"));
        assert_eq!(guess_form_factor("WF-C510"), FormFactor::Earbuds);
        assert_eq!(guess_form_factor("WH-ULT900N"), FormFactor::OverEar);
    }
}
