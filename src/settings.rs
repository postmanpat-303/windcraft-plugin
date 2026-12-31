//! The one set of millimetre-based inputs shared by the desktop and studio.
use crate::rotor::Rotor;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Old documents and WC1 recipes have no construction field.
    pub construction: String,
    pub mode: String,
    pub seed: u32,
    pub code: String,
    pub style: String,
    pub rear_style: String,
    pub double: bool,
    pub diameter: f64,
    pub ratio: f64,
    pub count: usize,
    pub rear_count: usize,
    pub pitch: f64,
    pub sweep: f64,
    pub thickness: f64,
    pub clockwise: bool,
    pub counter: bool,
    pub phase: f64,
    pub bearing: bool,
    /// Only for 608 hubs with a mount. False keeps existing 608 recipes on steel.
    pub keyed: bool,
    pub gap: f64,
    pub fit: f64,
    pub base: String,
    /// Actual measured outside diameter of the user's round pole in mm.
    pub pole_mm: f64,
    pub tail: String,
    /// Absent in older documents. Leaf and Arrow had a tapered midrib,
    /// while every original WV1 outline was flat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf_veins: Option<bool>,
    pub community_vane: String,
    pub vane_shape: String,
    pub vane_text: String,
    pub vane_colour: String,
    pub vane_code: String,
    pub palette: String,
    /// Optional WC2 override in front, rear order. Keep the underlying named
    /// palette so a user can return to it after importing a Studio design.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotor_colours: Option<[String; 2]>,
    pub layout: String,
    pub hardware: bool,
    pub bed: f64,
    pub margin: f64,
    pub plate: usize,
    pub wind: f64,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            construction: "classic".into(),
            mode: "design".into(),
            seed: 42,
            code: String::new(),
            style: "sunflower".into(),
            rear_style: "match".into(),
            double: true,
            diameter: 180.,
            ratio: 85.,
            count: 12,
            rear_count: 14,
            pitch: 25.,
            sweep: 55.,
            thickness: 2.,
            clockwise: false,
            counter: true,
            phase: 12.,
            bearing: true,
            keyed: false,
            gap: 10.,
            fit: 0.,
            base: "pole".into(),
            pole_mm: 20.,
            tail: "leaf".into(),
            leaf_veins: None,
            community_vane: "smiley".into(),
            vane_shape: "round".into(),
            vane_text: String::new(),
            vane_colour: "gold".into(),
            vane_code: String::new(),
            palette: "sunrise".into(),
            rotor_colours: None,
            layout: "assembly".into(),
            hardware: true,
            bed: 256.,
            margin: 3.,
            plate: 0,
            wind: 4.,
        }
    }
}

/// The desktop control belongs to the form, not the recipe. A design edit
/// keeps its previous RGB pair until the user chooses the palette picker.
/// A new code, starter pair or shuffle always supplies its own colours.
#[cfg(any(feature = "plugin", test))]
pub(crate) fn restore_studio_colours(
    fields: &mut serde_json::Map<String, Value>,
    previous: &Value,
) {
    let keep = fields.remove("studio_colours");
    if fields
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("design")
        != "design"
        || previous["rotor_colours"].is_null()
    {
        return;
    }
    let palette = fields
        .entry("palette")
        .or_insert_with(|| previous["palette"].clone());
    if keep
        .as_ref()
        .and_then(Value::as_bool)
        .unwrap_or(*palette == previous["palette"])
    {
        *palette = previous["palette"].clone();
        fields.insert("rotor_colours".into(), previous["rotor_colours"].clone());
    }
}

fn choice(label: &str, v: &str, values: &[&str]) -> Result<(), String> {
    if values.contains(&v) {
        Ok(())
    } else {
        Err(format!("Choose a valid {label}."))
    }
}
pub fn range(label: &str, x: f64, a: f64, b: f64) -> Result<(), String> {
    if !(a..=b).contains(&x) {
        Err(format!("{label} must be between {a} and {b}."))
    } else {
        Ok(())
    }
}

impl Settings {
    pub fn air(&self) -> bool {
        self.construction == "air"
    }

    pub fn from_json(mut v: Value) -> Result<Self, String> {
        if v["construction"] == "air" {
            if let Some(fields) = v.as_object_mut() {
                // New support-free designs use a plain printed journal. Keep the
                // original defaults for WC1 and honour saved bearing choices.
                fields.entry("bearing").or_insert(false.into());
                fields.entry("gap").or_insert(12.0.into());
                fields.entry("pitch").or_insert(52.0.into());
                fields.entry("thickness").or_insert(1.0.into());
                fields.entry("bed").or_insert(270.0.into());
                fields.entry("margin").or_insert(8.0.into());
            }
        }
        let preset = v.as_object_mut().and_then(|o| o.remove("preset"));
        let mut p: Self =
            serde_json::from_value(v).map_err(|e| format!("Check the design fields. {e}"))?;
        match p.mode.as_str() {
            "design" => {}
            "preset" => {
                let id = preset
                    .as_ref()
                    .and_then(Value::as_str)
                    .unwrap_or("sun-garden");
                let mut library: Vec<Value> = serde_json::from_str(include_str!("../presets.json"))
                    .map_err(|_| "The pattern library is unreadable.")?;
                if p.air() {
                    let new_pairs: Vec<Value> =
                        serde_json::from_str(include_str!("../air-presets.json"))
                            .map_err(|_| "The pattern library is unreadable.")?;
                    library.extend(new_pairs);
                }
                let entry = library
                    .iter()
                    .find(|q| q["id"] == id)
                    .ok_or("Choose a starter pair.")?;
                let mut design: Self = serde_json::from_value(entry["params"].clone())
                    .map_err(|_| "Invalid starter pair.")?;
                if p.air() {
                    design.construction = p.construction.clone();
                    design.pitch = p.pitch;
                    design.thickness = p.thickness;
                    // The thinner crease changes the last wall at the lip.
                    // Keep the WC1 sketches intact. These Air variants were
                    // sliced on both hands at 0.20 mm with a 0.4 mm nozzle.
                    design.sweep = match id {
                        "tidal-rings" => 45.,
                        "sea-glass" => 64.,
                        "slow-wave" => 35.,
                        _ => design.sweep,
                    };
                }
                let gap = if p.bearing {
                    design.gap
                } else {
                    design.gap.max(if p.diameter > 210. { 16. } else { 12. })
                };
                p = Self {
                    diameter: p.diameter,
                    bearing: p.bearing,
                    keyed: p.keyed,
                    base: p.base,
                    pole_mm: p.pole_mm,
                    tail: p.tail,
                    leaf_veins: p.leaf_veins,
                    community_vane: p.community_vane,
                    vane_shape: p.vane_shape,
                    vane_text: p.vane_text,
                    vane_colour: p.vane_colour,
                    vane_code: p.vane_code,
                    fit: p.fit,
                    hardware: p.hardware,
                    layout: p.layout,
                    plate: p.plate,
                    margin: p.margin,
                    bed: p.bed,
                    wind: p.wind,
                    gap,
                    ..design
                };
            }
            "shuffle" => {
                // Repeatable variety. Never change the dimensions or the hardware the user owns.
                range("Seed", p.seed as f64, 1., 999999.)?;
                let mut x = p.seed;
                let mut next = |n: u32| {
                    x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                    ((x >> 8) % n) as usize
                };
                let choices: &[&str] = if p.air() { &AIR_STYLES } else { &STYLES };
                p.style = choices[next(choices.len() as u32)].into();
                p.rear_style = if next(3) == 0 {
                    "match"
                } else {
                    choices[next(choices.len() as u32)]
                }
                .into();
                p.count = 7 + next(10);
                p.rear_count = p.count + 1 + next(4);
                let classic_pitch = (18 + next(14)) as f64;
                if !p.air() {
                    p.pitch = classic_pitch;
                }
                p.sweep = (15 + next(81)) as f64;
                p.phase = next(24) as f64;
                p.palette = COLORS[next(8)].0.into();
                p.rotor_colours = None;
                p.counter = true;
            }
            "code" => {
                // A code contains only recipe dimensions and style. Local printer settings win.
                let saved = Self::decode(p.code.trim())?;
                p = Self {
                    layout: p.layout,
                    hardware: p.hardware,
                    bed: p.bed,
                    margin: p.margin,
                    plate: p.plate,
                    wind: p.wind,
                    ..saved
                };
            }
            _ => {
                return Err(
                    "Choose My design, Starter pair, Shuffle by number or Load recipe.".into(),
                )
            }
        }
        p.mode = "design".into();
        p.code.clear();
        if let Some(pair) = &mut p.rotor_colours {
            for colour in pair {
                colour.make_ascii_uppercase();
            }
        }
        p.resolve_tail()?;
        if !p.bearing || p.base == "none" {
            p.keyed = false;
        }
        p.validate()?;
        Ok(p)
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.keyed && (!self.air() || !self.bearing || self.base == "none") {
            return Err("The printed 608 axle needs 608 bearings and a mount in WindCraft.".into());
        }
        choice(
            "blade construction",
            &self.construction,
            &["classic", "air"],
        )?;
        if self.air() {
            range("Fin angle", self.pitch, 50., 62.)?;
            range("Petal skin", self.thickness, 0.8, 1.4)?;
        } else {
            range("Pitch", self.pitch, 10., 35.)?;
            range("Blade wall", self.thickness, 1.6, 3.2)?;
        }
        for (name, x, a, b) in [
            ("Diameter", self.diameter, 120., 240.),
            ("Front scale", self.ratio, 70., 100.),
            ("Front blades", self.count as f64, 5., 20.),
            ("Rear blades", self.rear_count as f64, 5., 20.),
            ("Sweep", self.sweep, 0., 100.),
            ("Initial angle", self.phase, 0., 360.),
            ("Gap", self.gap, 8., 18.),
            ("Bore correction", self.fit, -0.15, 0.15),
            ("Bed width", self.bed, 120., 500.),
            ("Edge margin", self.margin, 0., 15.),
            ("Print plate", self.plate as f64, 0., 40.),
            ("Wind", self.wind, 0., 20.),
        ] {
            range(name, x, a, b)?;
        }
        let choices: &[&str] = if self.air() { &AIR_STYLES } else { &STYLES };
        choice("front pattern", &self.style, choices)?;
        if self.rear_style != "match" {
            choice("rear pattern", &self.rear_style, choices)?;
        }
        choice("mount", &self.base, &["pole", "stake", "clamp", "none"])?;
        range("Pole outside diameter", self.pole_mm, 12., 32.)?;
        if (self.pole_mm * 100. - (self.pole_mm * 100.).round()).abs() > 1e-6 {
            return Err("Enter the outside diameter in mm to two decimal places.".into());
        }
        if self.vane()?.is_some() && !self.air() {
            return Err("Use the current WindCraft designer for community vanes.".into());
        }
        choice(
            "output",
            &self.layout,
            &[
                "assembly", "print", "front", "rear", "mount", "fit", "rotors",
            ],
        )?;
        if self.layout == "rear" && !self.double {
            return Err("Enable two rotors to make a rear rotor.".into());
        }
        if self.layout == "mount" && self.base == "none" {
            return Err("Choose a mounting option to make the hardware kit.".into());
        }
        if !COLORS.iter().any(|c| c.0 == self.palette) {
            return Err("Choose a colour palette.".into());
        }
        if let Some(pair) = &self.rotor_colours {
            if !self.air() {
                return Err("Use a WC2 design for custom rotor colours.".into());
            }
            if pair.iter().any(|c| {
                c.len() != 7
                    || !c.starts_with('#')
                    || !c[1..].bytes().all(|b| b.is_ascii_hexdigit())
            }) {
                return Err("Choose two rotor colours in #RRGGBB format.".into());
            }
        }
        Ok(())
    }
    pub fn front_diameter(&self) -> f64 {
        if self.double {
            (self.diameter * self.ratio / 100.).max(120.)
        } else {
            self.diameter
        }
    }
    pub fn bore_extra(&self) -> f64 {
        (if self.bearing { 0.15 } else { 0.5 }) + self.fit
    }
    pub fn printed_axle(&self) -> bool {
        self.base != "none" && (!self.bearing || self.keyed)
    }
    pub fn rotors(&self) -> (Rotor, Option<Rotor>) {
        let front = Rotor {
            style: self.style.clone(),
            diameter: self.front_diameter(),
            count: self.count,
            pitch: self.pitch,
            sweep: self.sweep,
            thickness: self.thickness,
            hand: if self.clockwise { -1. } else { 1. },
            bearing: self.bearing,
            fit: self.bore_extra(),
        };
        let rear = self.double.then(|| Rotor {
            style: if self.rear_style == "match" {
                self.style.clone()
            } else {
                self.rear_style.clone()
            },
            diameter: self.diameter,
            count: self.rear_count,
            hand: front.hand * if self.counter { -1. } else { 1. },
            ..front.clone()
        });
        (front, rear)
    }
    pub fn colors(&self) -> (&str, &str) {
        if let Some([front, rear]) = &self.rotor_colours {
            return (front, rear);
        }
        let (_, f, r) = COLORS
            .iter()
            .find(|c| c.0 == self.palette)
            .unwrap_or(&COLORS[0]);
        (f, r)
    }
    /// Human-copyable recipe, intentionally excluding machine, layout and weather.
    pub fn encode(&self) -> String {
        let flags = self.double as u8
            | ((self.bearing as u8) << 1)
            | ((self.clockwise as u8) << 2)
            | ((self.counter as u8) << 3)
            | ((self.keyed as u8) << 4)
            | ((u8::from(
                self.air() && self.base != "none" && self.veins() != self.default_veins(),
            )) << 5);
        let mut code = format!(
            "{}/{}/{}/{}/{}/{}/{}/{}/{}/{}/{}/{}/{}/{}/{}/{}/{}",
            if self.air() { "WC2" } else { "WC1" },
            self.style,
            self.rear_style,
            flags,
            self.diameter,
            self.ratio,
            self.count,
            self.rear_count,
            self.pitch,
            self.sweep,
            self.thickness,
            self.phase,
            self.gap,
            self.fit,
            self.base,
            self.tail_token(),
            self.palette
        );
        // Extend just the palette token so named WC1/WC2 codes, vane codes
        // and the optional final pole diameter keep their original positions.
        if let Some(pair) = &self.rotor_colours {
            for colour in pair {
                code.push('~');
                code.push_str(&colour.trim_start_matches('#').to_ascii_uppercase());
            }
        }
        if self.air() && self.base == "pole" && self.pole_mm != 20. {
            code.push_str(&format!("/{}", self.pole_mm));
        }
        code
    }
    pub fn decode(code: &str) -> Result<Self, String> {
        let bad =
            || "Paste a complete WindCraft WC2 or WC1 code from the build report.".to_string();
        if code.len() > 384 {
            return Err(bad());
        }
        let a: Vec<_> = code.split('/').collect();
        let extended = a.len() == 18 && a[0] == "WC2" && a[14] == "pole";
        if !(extended || a.len() == 17 && matches!(a[0], "WC1" | "WC2")) {
            return Err(bad());
        }
        let flags: u8 = a[3].parse().map_err(|_| bad())?;
        if flags > 63
            || (flags & 32 != 0 && (a[0] != "WC2" || a[14] == "none"))
            || (flags & 16 != 0 && (a[0] != "WC2" || flags & 2 == 0 || a[14] == "none"))
        {
            return Err(bad());
        }
        let f = |i: usize| a[i].parse::<f64>().map_err(|_| bad());
        let mut colours = a[16].split('~');
        let palette = colours.next().unwrap_or_default();
        let rotor_colours = match (colours.next(), colours.next(), colours.next()) {
            (None, None, None) => None,
            (Some(front), Some(rear), None) if a[0] == "WC2" => {
                // validate() checks both lengths and hex digits before use.
                Some([front, rear].map(|rgb| format!("#{}", rgb.to_ascii_uppercase())))
            }
            _ => return Err("Paste the full WC2 code with both rotor colours.".into()),
        };
        let mut p = Self {
            construction: if a[0] == "WC2" { "air" } else { "classic" }.into(),
            style: a[1].into(),
            rear_style: a[2].into(),
            double: flags & 1 != 0,
            bearing: flags & 2 != 0,
            keyed: flags & 16 != 0,
            clockwise: flags & 4 != 0,
            counter: flags & 8 != 0,
            diameter: f(4)?,
            ratio: f(5)?,
            count: a[6].parse().map_err(|_| bad())?,
            rear_count: a[7].parse().map_err(|_| bad())?,
            pitch: f(8)?,
            sweep: f(9)?,
            thickness: f(10)?,
            phase: f(11)?,
            gap: f(12)?,
            fit: f(13)?,
            base: a[14].into(),
            pole_mm: if extended { f(17)? } else { 20. },
            tail: a[15].into(),
            palette: palette.into(),
            rotor_colours,
            ..Self::default()
        };
        if !matches!(a[15], "leaf" | "arrow") {
            if a[0] != "WC2" {
                return Err(bad());
            }
            crate::tail::Design::parse(a[15])?.apply(&mut p);
        }
        if flags & 32 != 0 {
            p.leaf_veins = Some(!p.default_veins());
        }
        p.validate()?;
        Ok(p)
    }
}

// Shared by WC1 and WC2. The optional WC2 overrides do not change this list.
pub const STYLES: [&str; 8] = [
    "sunflower",
    "spiral",
    "optical",
    "honeycomb",
    "web",
    "snowflake",
    "rose",
    "toroidal",
];
pub const AIR_STYLES: [&str; 9] = [
    "sunflower",
    "spiral",
    "optical",
    "honeycomb",
    "web",
    "snowflake",
    "rose",
    "toroidal",
    "fan",
];
pub const COLORS: [(&str, &str, &str); 8] = [
    ("sunrise", "#FFB51D", "#D55323"),
    ("lagoon", "#12A99A", "#164769"),
    ("eclipse", "#F2EDDA", "#273146"),
    ("berry", "#DC356A", "#542457"),
    ("peacock", "#1BC2BB", "#4935B8"),
    ("frost", "#D9F9FF", "#357DC8"),
    ("orchard", "#C1D634", "#126156"),
    ("ember", "#FD7047", "#622247"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    const BASE: &str = "WC2/sunflower/match/9/180/85/12/14/52/55/1/12/12/0/pole/leaf/eclipse";
    #[test]
    fn colour_recipes_keep_their_named_palette_and_pole() {
        for pole in ["", "/19.05", "/32"] {
            let named = format!("{BASE}{pole}");
            let original = Settings::decode(&named).unwrap();
            assert_eq!(original.encode(), named);
            assert_eq!(original.colors(), ("#F2EDDA", "#273146"));
            assert!(serde_json::to_value(&original)
                .unwrap()
                .get("rotor_colours")
                .is_none());
            for (front, rear) in [
                ("000000", "FFFFFF"),
                ("00000a", "eF0a0F"),
                ("AA77F3", "AA77F3"),
            ] {
                let code = format!("{BASE}~{front}~{rear}{pole}");
                let s = Settings::from_json(
                    json!({"mode":"code","code":format!(" {code}\n"),"wind":8}),
                )
                .unwrap();
                let pair = [front, rear].map(|v| v.to_ascii_uppercase());
                assert_eq!(s.encode(), format!("{BASE}~{}~{}{pole}", pair[0], pair[1]));
                assert_eq!(s.wind, 8.);
                assert_eq!(s.pole_mm, original.pole_mm);
                assert_eq!(s.palette, "eclipse");
                assert_eq!(s.rotor_colours, Some(pair.map(|x| format!("#{x}"))));
                assert_eq!(
                    Settings::from_json(serde_json::to_value(&s).unwrap()).unwrap(),
                    s
                );
            }
        }
    }
    #[test]
    fn reject_incomplete_or_unsafe_colour_tokens() {
        for bad in [
            "~",
            "~AABBCC",
            "~012345~",
            "~123~456",
            "~#223344~334455",
            "~112233~445566~",
            "~123456~7890G0",
            "~12345678~000000",
            "~12é34~334455",
            "~112233~<>&987",
        ] {
            assert!(Settings::decode(&format!("{BASE}{bad}")).is_err(), "{bad}");
        }
        let legacy = BASE
            .replace("WC2/", "WC1/")
            .replace("/52/55/1/", "/25/55/2/");
        assert_eq!(Settings::decode(&legacy).unwrap().encode(), legacy);
        assert!(Settings::decode(&format!("{legacy}~112233~445566")).is_err());
        for invalid in [
            json!(["#00FF00"]),
            json!(["#00FF00", null]),
            json!(["#000000", "#abc"]),
            json!(["#000000", "#111111", "#222222"]),
        ] {
            assert!(
                Settings::from_json(json!({"construction":"air","rotor_colours":invalid})).is_err()
            );
        }
    }
    #[test]
    fn desktop_edits_keep_custom_colours_until_opt_out_or_another_recipe() {
        let code = format!("{BASE}~39DAD3~7322B6");
        let prev = serde_json::to_value(Settings::decode(&code).unwrap()).unwrap();
        let submit = |mut v: Value| {
            let fields = v.as_object_mut().unwrap();
            fields.insert("construction".into(), json!("air"));
            restore_studio_colours(fields, &prev);
            Settings::from_json(v).unwrap()
        };
        assert_eq!(
            submit(json!({"count":13})).encode(),
            code.replacen("/12/14/", "/13/14/", 1)
        );
        assert_eq!(
            submit(json!({"studio_colours":true,"palette":"sunrise"})).encode(),
            code
        );
        assert_eq!(submit(json!({"studio_colours":false})).encode(), BASE);
        assert_eq!(
            submit(json!({"palette":"berry"})).colors(),
            ("#DC356A", "#542457")
        );
        assert_eq!(
            submit(json!({"studio_colours":false,"palette":"lagoon"})).colors(),
            ("#12A99A", "#164769")
        );
        assert_eq!(
            submit(json!({"mode":"code","code":BASE,"studio_colours":true})).encode(),
            BASE
        );
        for mode in ["shuffle", "preset"] {
            assert!(submit(json!({"mode":mode,"studio_colours":true}))
                .rotor_colours
                .is_none());
        }
    }
    #[test]
    fn starter_pair_preserves_mount_and_local_machine() {
        let p = Settings::from_json(
            json!({"mode":"preset","preset":"frost-lace","base":"stake","bearing":false,
            "diameter":230,"fit":0.12,"wind":6.,"bed":300,"tail":"arrow","layout":"print"}),
        )
        .unwrap();
        assert_eq!(p.base, "stake");
        assert_eq!(p.style, "snowflake");
        assert_eq!(p.rear_style, "web");
        assert_eq!(p.layout, "print");
        assert_eq!(p.bed, 300.);
        assert_eq!(p.gap, 16.);
        assert_eq!(p.tail, "arrow");
        assert_eq!(p.fit, 0.12);
        assert_eq!(p.mode, "design");
        assert!(p.double && !p.bearing);
        assert!(Settings::from_json(json!({"mode":"preset","preset":"missing"})).is_err());
    }
    #[test]
    fn roundtrip() {
        for seed in 1..=300 {
            let mut s = Settings::from_json(
                json!({"mode":"shuffle","seed":seed,"diameter":174.2,"clockwise":true}),
            )
            .unwrap();
            let code = s.encode();
            s.seed = 42;
            assert_eq!(Settings::decode(&code).unwrap(), s);
        }
    }
    #[test]
    fn invalid_input() {
        for case in [
            json!({"style":"bad"}),
            json!({"gap":7.99}),
            json!({"double":false,"layout":"rear"}),
            json!({"thickness":1.59}),
            json!({"mode":"code","code":"WC1/"}),
            json!({"mode":"shuffle","seed":0}),
            json!({"plate":-1}),
            json!({"count":5.1}),
            json!({"propellor":1}),
        ] {
            assert!(Settings::from_json(case).is_err());
        }
    }
}
