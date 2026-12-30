//! The desktop host retains all write authority. A display path is a preference,
//! never a grant. Resolve it to a relative child of the independently approved
//! "plates" root. Never forward a user-supplied absolute path to files.write-file.
use serde::{Deserialize, Serialize};

#[cfg(feature = "plugin")]
pub const KEY: &str = "u1.location";
const GUIDE: &str = "Clear the full path and choose Approved folder or Subfolder. Use Change WindCraft folder to enable Browse.";
const OUTSIDE: &str =
    "Choose a subfolder here. For another location use File → Export → Additional Formats → WindCraft plates.";
const BAD: &str = "Choose a local folder with Browse. Leave out hidden folders, device names, network paths and parent shortcuts.";
// SolidCraft limits an individual hint to 1024 bytes. Reserve room for
// instructions and wrapping while allowing deeply nested local paths.
const LIMIT: usize = 760;
const SUBFOLDER_ERROR: &str = "Enter a subfolder name such as Garden or Garden/Blue. Leave out drive letters, hidden folders and parent shortcuts.";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location {
    pub root: String,
    pub destination: String,
}
#[derive(Debug)]
pub struct Target {
    pub location: Location,
    child: String,
}

fn reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$"
    ) || stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|s| {
            matches!(
                s,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}
fn valid_piece(piece: &str) -> bool {
    !piece.is_empty()
        && !piece.starts_with('.')
        && !piece.ends_with(['.', ' '])
        && !piece.contains([':', '*', '?', '"', '<', '>', '|'])
        && !reserved(piece)
        && !piece.chars().any(|c| {
            c.is_control()
                || matches!(c, '\u{2028}'..='\u{202f}' | '\u{2066}'..='\u{2069}' | '\u{200e}' | '\u{200f}')
        })
}

/// Validate only a relative suffix. The host resolves the actual plates grant.
/// A template, stored preference or command parameter cannot supply its root.
pub fn subfolder(path: &str) -> Result<String, String> {
    if path.trim().is_empty() {
        return Err("Enter a subfolder name or choose Approved folder.".into());
    }
    if path.len() > LIMIT || path.chars().count() > 160 {
        return Err("Use a shorter subfolder name.".into());
    }
    let path = path.strip_suffix(['\\', '/']).unwrap_or(path);
    if path.split(['\\', '/']).count() > 60
        || !path
            .split(['\\', '/'])
            .all(|p| valid_piece(p) && p.trim() == p)
    {
        return Err(SUBFOLDER_ERROR.into());
    }
    Ok(path.replace('\\', "/"))
}
fn normal(path: &str) -> Result<String, String> {
    if path.len() > LIMIT {
        return Err(
            "This path is too long to show. Choose a shorter path or use File → Export.".into(),
        );
    }
    let raw = path.as_bytes();
    let win = raw.len() >= 3
        && raw[0].is_ascii_alphabetic()
        && raw[1] == b':'
        && matches!(raw[2], b'/' | b'\\');
    let slash = if win { '\\' } else { '/' };
    let (lead, rest) = if win {
        (&path[..2], &path[3..])
    } else if path.starts_with('/') && !path.contains('\\') {
        ("", &path[1..])
    } else {
        return Err(BAD.into());
    };
    let rest = rest.strip_suffix(['\\', '/']).unwrap_or(rest);
    if rest.is_empty() {
        return Err("Choose a dedicated folder instead of an entire drive.".into());
    }
    let mut result = lead.to_owned();
    for piece in rest.split(['\\', '/']) {
        if !valid_piece(piece) {
            return Err(BAD.into());
        }
        result.push(slash);
        result.push_str(piece);
    }
    Ok(result)
}
impl Location {
    pub fn from_root(path: &str) -> Result<Self, String> {
        let root = normal(path)?;
        Ok(Self {
            destination: root.clone(),
            root,
        })
    }
    pub fn select(&self, choice: Option<&str>) -> Result<Target, String> {
        if self.root.is_empty() {
            return Err(GUIDE.into());
        }
        let root = normal(&self.root)?;
        if choice == Some("") {
            return Err("Choose a folder with Browse before saving.".into());
        }
        let folder = normal(choice.unwrap_or(&self.destination))?;
        let sep = if root.starts_with('/') { '/' } else { '\\' };
        let Some(child) = folder.strip_prefix(&root) else {
            return Err(OUTSIDE.into());
        };
        let child = if child.is_empty() {
            String::new()
        } else {
            child.strip_prefix(sep).ok_or(OUTSIDE)?.replace('\\', "/")
        };
        Ok(Target {
            location: Self {
                root,
                destination: folder,
            },
            child,
        })
    }
    /// Make a missing or corrupted preference fail closed. Nothing in the
    /// design, plate name or metadata can provide a root directory.
    pub fn from_saved(value: Option<&str>) -> Self {
        value
            .and_then(|s| serde_json::from_str::<Self>(s).ok())
            .and_then(|v| v.select(None).ok())
            .map(|v| v.location)
            .unwrap_or_default()
    }

    pub fn hint(&self, choice: Option<&str>) -> String {
        match self.select(choice) {
            Ok(t) if t.location.root == t.location.destination => format!(
                "{} · Browse for a subfolder. For other folders use File → Export → Additional Formats.",
                t.location.root
            ),
            Ok(t) => format!(
                "{} · This subfolder will be remembered after saving.",
                t.location.destination
            ),
            Err(e) if self.root.is_empty() => e,
            Err(e) => format!("Approved folder  ·  {}  ·  {e}", self.root),
        }
    }
}
impl Target {
    /// A named write-only grant works even when the host never disclosed its
    /// absolute path. Never make a display mapping from a user-entered path.
    pub fn approved(relative: Option<&str>) -> Result<Self, String> {
        Ok(Self {
            location: Location::default(),
            child: relative.map(subfolder).transpose()?.unwrap_or_default(),
        })
    }
    pub fn relative(&self) -> &str {
        &self.child
    }
    pub fn display(&self) -> String {
        if !self.location.root.is_empty() {
            self.location.destination.clone()
        } else if self.child.is_empty() {
            "the approved plates folder".into()
        } else {
            format!("the approved plates folder / {}", self.child)
        }
    }
    pub fn file(&self, name: &str) -> String {
        if self.child.is_empty() {
            name.into()
        } else {
            format!("{}/{name}", self.child)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_install_relies_on_the_write_grant_not_a_display_path() {
        let direct = Target::approved(None).unwrap();
        assert_eq!(direct.file("bundle/A.3mf"), "bundle/A.3mf");
        assert!(direct.location.root.is_empty());
        let nested = Target::approved(Some(r"Garden\Rosé 🌻/")).unwrap();
        assert_eq!(nested.file("notes.txt"), "Garden/Rosé 🌻/notes.txt");
        assert!(nested.location.destination.is_empty());
        assert_eq!(nested.relative(), "Garden/Rosé 🌻");
    }
    #[test]
    fn invalid_subfolder_cannot_silently_save_to_root_or_escape() {
        for path in [
            "",
            " ",
            "/",
            ".",
            "..",
            r"..\other",
            "x/../y",
            ".hidden",
            "X/.d",
            r"C:\Print",
            "D:print",
            "/tmp/abc",
            r"\\server\share",
            "a//b",
            "a/ ",
            "a/ /b",
            "aux.txt",
            "a/COM1",
            "line\nnext",
            "file:stream",
            "a/\u{202e}test",
            "a/ b",
            "a/b.",
            "bad*",
        ] {
            assert!(Target::approved(Some(path)).is_err(), "{path:?}");
        }
        assert!(Target::approved(Some(&"a".repeat(161))).is_err());
        assert!(Target::approved(Some(&"a/".repeat(61))).is_err());
    }
    #[test]
    fn exact_and_nested() {
        let s = Location::from_root("C:/Users/Example/My Plates/").unwrap();
        assert_eq!(s.destination, r"C:\Users\Example\My Plates");
        let p = s
            .select(Some(r"C:\Users\Example\My Plates/Garden/Étude's 🌻"))
            .unwrap();
        assert_eq!(p.file("plates.3mf"), "Garden/Étude's 🌻/plates.3mf");
        assert_eq!(p.file("notes.txt"), "Garden/Étude's 🌻/notes.txt");
        let encoded = serde_json::to_string(&p.location).unwrap();
        let restored = Location::from_saved(Some(&encoded));
        assert_eq!(
            restored.select(None).unwrap().file("example.3mf"),
            p.file("example.3mf")
        );
        assert_eq!(
            restored.select(Some(&s.root)).unwrap().file("example.3mf"),
            "example.3mf"
        );
        assert!(restored.hint(None).contains(&restored.destination));
        assert!(s.select(Some("")).is_err());
        assert_eq!(s.select(None).unwrap().file("item"), "item");
        let unix = Location::from_root("/home/wind").unwrap();
        assert_eq!(
            unix.select(Some("/home/wind/sets/2")).unwrap().file("a"),
            "sets/2/a"
        );
        assert!(unix.select(Some("/home/Wind/sets")).is_err());
    }
    #[test]
    fn reject_other_roots_and_bad_paths() {
        let s = Location::from_root(r"D:\Print").unwrap();
        for path in [
            r"D:\Printer",
            r"C:\Print",
            r"D:\Print..",
            r"D:\",
            "/",
            r"\\server\Print",
            r"\\?\D:\Print",
            r"\\.\D:\Print",
            "Print",
            r"D:Print",
            "//server/Print",
            "D:/Print//spare",
            r"D:\Print\..\desk",
            r"D:\Print\.\x",
            r"D:\Print\.secret",
            r"D:\Print\NUL",
            r"D:\Print\aux.txt",
            r"D:\Print\LPT2",
            r"D:\Print\COM²",
            r"D:\Print\file:stream",
            r"D:\Print\name.",
            r"D:\Print\name ",
            r"D:\Print\*",
            "D:/Print/line\nnext",
            "D:/Print/\u{202e}abc",
        ] {
            assert!(s.select(Some(path)).is_err(), "{path}");
        }
        assert!(s
            .select(Some(&format!("D:/Print/{}", "X".repeat(780))))
            .is_err());
        assert!(s.hint(Some("D:/Elsewhere")).contains("File → Export"));
    }
    #[test]
    fn no_invented_path() {
        for value in [
            None,
            Some("{}"),
            Some("false"),
            Some(r#"{"root":"D:/Print","destination":"D:/Elsewhere"}"#),
        ] {
            let location = Location::from_saved(value);
            assert!(location.root.is_empty());
            assert!(location.select(Some("D:/Print")).is_err());
            assert!(location.hint(None).contains("Change WindCraft folder"));
        }
    }
}
