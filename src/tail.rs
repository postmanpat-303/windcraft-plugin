//! Vane codes carry only the tail, never the rotor recipe, a path or CAD commands.
//! A shared code is expanded into ordinary editable controls when a kit is built.
use crate::{vanes, Settings};

const INVALID: &str = "Paste a vane code from WindCraft report, for example WV1-SMILEY or WV1-SHIELD-GOLD-AB. For a full WC2 design use Load recipe.";
const TEXT: &str =
    "Use up to four letters A–Z, digits or spaces. Leave the text blank for a plain vane.";

#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub id: String,
    pub text: String,
    pub colour: String,
}

impl Design {
    pub fn from_settings(s: &Settings) -> Result<Option<Self>, String> {
        match s.tail.as_str() {
            "leaf" | "arrow" => Ok(None),
            "community" if s.community_vane == "code" => Self::parse(&s.vane_code).map(Some),
            "community" => Self::gallery(&s.community_vane).map(Some),
            "custom" => Self::custom(&s.vane_shape, &s.vane_colour, &s.vane_text).map(Some),
            _ => Err("Choose Leaf, Arrow, Community vanes or Create your own.".into()),
        }
    }

    fn gallery(id: &str) -> Result<Self, String> {
        let vane = vanes::community(id)
            .ok_or("Choose Acid Smiley, Shamrock, Fart Tail or Paste a vane code.")?;
        Ok(Self {
            id: id.into(),
            text: String::new(),
            colour: vane.colour.into(),
        })
    }

    fn custom(id: &str, colour: &str, text: &str) -> Result<Self, String> {
        if !matches!(id, "round" | "shield" | "pennant") {
            return Err("Choose a round, shield or pennant template.".into());
        }
        if !matches!(
            colour,
            "gold" | "green" | "blue" | "coral" | "ivory" | "ink"
        ) {
            return Err("Choose a vane colour.".into());
        }
        if !text.bytes().all(|c| c.is_ascii_alphanumeric() || c == b' ') || text.len() > 4 {
            return Err(TEXT.into());
        }
        Ok(Self {
            id: id.into(),
            colour: colour.into(),
            text: text.trim().to_ascii_uppercase(),
        })
    }

    pub fn is_gallery(&self) -> bool {
        vanes::community(&self.id).is_some()
    }

    pub fn name(&self) -> &'static str {
        match self.id.as_str() {
            "round" => "Round",
            "shield" => "Shield",
            "pennant" => "Pennant",
            _ => vanes::community(&self.id).map_or("WindCraft", |v| v.name),
        }
    }
    pub fn body(&self) -> String {
        // The complete-kit plate planner recognises the lowercase " tail" suffix.
        format!("{} tail", self.name().trim_end_matches(" Tail"))
    }
    pub fn title(&self) -> String {
        if self.text.is_empty() {
            self.name().into()
        } else {
            format!("{} {}", self.name(), self.text)
        }
    }
    pub fn hex(&self) -> &'static str {
        match self.colour.as_str() {
            "green" => "#159657",
            "blue" => "#078CBA",
            "coral" => "#EF5849",
            "ivory" => "#F2EDDA",
            "ink" => "#263854",
            _ => "#FFDF00",
        }
    }
    pub fn loops(&self) -> Result<vanes::Loops, String> {
        vanes::profile(&self.id, &self.text)
    }

    pub fn code(&self) -> String {
        let mut code = format!("WV1-{}", self.id.to_ascii_uppercase());
        if !self.is_gallery() {
            code.push('-');
            code.push_str(&self.colour.to_ascii_uppercase());
            if !self.text.is_empty() {
                code.push('-');
                code.push_str(&self.text.replace(' ', "_"));
            }
        }
        code
    }

    pub fn parse(token: &str) -> Result<Self, String> {
        if token.len() > 48 || !token.is_ascii() {
            return Err(INVALID.into());
        }
        let raw = token.trim().to_ascii_lowercase();
        let parts: Vec<_> = raw.split('-').collect();
        let d = match &parts[..] {
            ["wv1", id] => Self::gallery(id),
            ["wv1", id, colour] => Self::custom(id, colour, ""),
            ["wv1", id, colour, letters] => Self::custom(id, colour, &letters.replace('_', " ")),
            _ => return Err(INVALID.into()),
        }
        .map_err(|_| INVALID.to_owned())?;
        if !d.code().eq_ignore_ascii_case(&raw) {
            return Err(INVALID.into());
        }
        Ok(d)
    }

    pub fn apply(&self, s: &mut Settings) {
        s.vane_code.clear();
        if self.is_gallery() {
            s.tail = "community".into();
            s.community_vane = self.id.clone();
        } else {
            s.tail = "custom".into();
            s.vane_shape = self.id.clone();
            s.vane_text = self.text.clone();
            s.vane_colour = self.colour.clone();
            s.community_vane = "smiley".into();
        }
    }
}

impl Settings {
    pub(crate) fn default_veins(&self) -> bool {
        matches!(self.tail.as_str(), "leaf" | "arrow")
    }
    pub fn veins(&self) -> bool {
        self.leaf_veins.unwrap_or_else(|| self.default_veins())
    }
    pub fn vane(&self) -> Result<Option<Design>, String> {
        Design::from_settings(self)
    }

    pub(crate) fn tail_token(&self) -> String {
        match self.vane() {
            Ok(Some(d)) => d.code(),
            _ => self.tail.clone(),
        }
    }
    pub(crate) fn resolve_tail(&mut self) -> Result<(), String> {
        let design = self.vane()?;
        // Never save hidden text, stale paste buffers or drafts in shared files.
        self.community_vane = "smiley".into();
        self.vane_code.clear();
        self.vane_text.clear();
        self.vane_shape = "round".into();
        self.vane_colour = "gold".into();
        if let Some(d) = design {
            d.apply(self);
        }
        if !self.air() || self.base == "none" || self.veins() == self.default_veins() {
            self.leaf_veins = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn finish_flags_preserve_old_recipes_and_round_trip_without_changing_the_outline() {
        for tail in ["leaf", "arrow", "community", "custom"] {
            let mut input = json!({"construction":"air","tail":tail,"base":"pole","pole_mm":28.4,
                "community_vane":"shamrock","vane_shape":"shield","vane_text":"WIND","bearing":true,"keyed":true});
            let original = Settings::from_json(input.clone()).unwrap();
            let default = matches!(tail, "leaf" | "arrow");
            let old = original.encode();
            assert_eq!(original.veins(), default);
            assert_eq!(Settings::decode(&old).unwrap().veins(), default);
            for enabled in [true, false] {
                input["leaf_veins"] = json!(enabled);
                let result = Settings::from_json(input.clone()).unwrap();
                let code = result.encode();
                assert_eq!(result.tail_token(), original.tail_token());
                assert_eq!(old == code, default == enabled);
                let decoded = Settings::decode(&code).unwrap();
                assert_eq!(decoded.encode(), code);
                assert_eq!(decoded.veins(), enabled);
                assert_eq!(decoded.pole_mm, 28.4);
                assert!(decoded.keyed);
                assert_eq!(
                    Settings::from_json(json!({"mode":"code","code":code}))
                        .unwrap()
                        .veins(),
                    enabled
                );
            }
        }
        for (vers, flag, base) in [
            ("WC1", 32, "pole"),
            ("WC2", 32, "none"),
            ("WC2", 64, "pole"),
        ] {
            let bad = format!(
                "{vers}/sunflower/match/{flag}/180/88/8/10/52/55/1/12/12/0/{base}/leaf/sunset"
            );
            assert!(Settings::decode(&bad).is_err());
        }
    }
    #[test]
    fn short_codes_change_only_the_vane_and_reopen_editable() {
        let mut v = json!({"construction":"air","base":"pole","pole_mm":28.4,"diameter":218,
            "style":"web","count":12,"rear_count":14,"bearing":false,"tail":"community",
            "community_vane":"code","vane_code":" wv1-shield-blue-a_7 "});
        let s = Settings::from_json(v.clone()).unwrap();
        assert_eq!(s.tail, "custom");
        assert_eq!(s.vane_shape, "shield");
        assert_eq!(s.vane_text, "A 7");
        assert_eq!(s.vane_colour, "blue");
        assert!(s.vane_code.is_empty());
        assert_eq!(s.tail_token(), "WV1-SHIELD-BLUE-A_7");
        assert_eq!(s.style, "web");
        assert_eq!(s.pole_mm, 28.4);
        assert_eq!(s.diameter, 218.);
        assert!(!s.bearing);
        let full = s.encode();
        assert_eq!(Settings::decode(&full).unwrap().encode(), full);
        for id in ["smiley", "shamrock", "fart"] {
            v["vane_code"] = json!(format!("WV1-{id}"));
            let t = Settings::from_json(v.clone()).unwrap();
            assert_eq!(t.tail, "community");
            assert_eq!(t.community_vane, id);
            assert!(t.vane_code.is_empty());
            assert_eq!(t.tail_token(), format!("WV1-{}", id.to_ascii_uppercase()));
            assert_eq!(Settings::decode(&t.encode()).unwrap().community_vane, id);
        }
    }
    #[test]
    fn fart_tail_selection_matches_the_pasted_code() {
        let s = Settings::from_json(json!({
            "construction":"air", "tail":"community", "community_vane":"fart",
            "vane_text":"TEST", "vane_colour":"ink"
        }))
        .unwrap();
        let d = s.vane().unwrap().unwrap();
        assert_eq!(d, Design::parse(" wv1-Fart ").unwrap());
        assert_eq!(d.code(), "WV1-FART");
        assert_eq!(d.title(), "Fart Tail");
        assert_eq!(d.body(), "Fart tail");
        assert_eq!(d.colour, "gold");
        assert_eq!(d.hex(), "#FFDF00");
        assert!(d.text.is_empty());
        assert!(s.encode().contains("/WV1-FART/"));
    }
    #[test]
    fn bounded_recipes_and_private_drafts() {
        for v in [
            "",
            "WV1",
            "WC2/foo",
            "WV1-CAT",
            "WV1-SMILEY-INK",
            "WV1-FART-GOLD",
            "WV1-FART-GOLD-A",
            "WV1-SHIELD-INK-",
            "WV1-ROUND-GOLD-abcde",
            "WV1-PENNANT-BLUE-X!",
            "WV1-ROUND-GOLD-__X",
            "WV1-ROUND-RED",
            "WV1-SHIELD-BLUE-/x",
            "WV1-ROUND-GOLD-☘",
            "WV2-SMILEY",
        ] {
            assert!(Design::parse(v).is_err(), "{v}");
        }
        let v = json!({"construction":"air","tail":"leaf","vane_text":"ZZZ","vane_code":"discard"});
        let s = Settings::from_json(v).unwrap();
        assert!(s.vane_text.is_empty() && s.vane_code.is_empty());
        assert!(s.encode().contains("/leaf/"));
    }
}
