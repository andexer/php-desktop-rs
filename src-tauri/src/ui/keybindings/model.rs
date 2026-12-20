/*
 * Modelo normalizado de combinaciones de teclado y destinos de acción (SRP).
 */
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyCombo {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: String,
}

#[derive(Debug, Clone)]
pub enum KeyBindingTarget {
    Action(String),
    CustomRoute(String),
}

impl KeyCombo {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }

        let mut has_trailing_plus = false;
        let mut working = trimmed;
        if working == "+" || working.ends_with("++") {
            has_trailing_plus = true;
            working = &working[..working.len() - 1];
        }

        let mut parts: Vec<String> = working
            .split('+')
            .map(|p| p.trim().to_lowercase())
            .filter(|p| !p.is_empty())
            .collect();
        if has_trailing_plus {
            parts.push("+".to_string());
        }
        if parts.is_empty() {
            return None;
        }

        let mut ctrl = false;
        let mut alt = false;
        let mut shift = false;
        let mut key = String::new();

        for part in parts {
            match part.as_str() {
                "ctrl" | "control" | "cmd" | "command" | "meta" | "cmdorctrl" => ctrl = true,
                "alt" | "option" => alt = true,
                "shift" => shift = true,
                "plus" | "=" => key = "+".to_string(),
                "minus" | "_" => key = "-".to_string(),
                "space" | "spacebar" => key = " ".to_string(),
                other => key = other.to_string(),
            }
        }

        if key.is_empty() {
            return None;
        }
        Some(Self {
            ctrl,
            alt,
            shift,
            key,
        })
    }
}
