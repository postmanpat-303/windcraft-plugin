//! Offline studio exchange. Little-endian, length-prefixed UTF-8 header
//! followed by tightly packed float32 positions and u32 triangle indices.
//! The caller copies output before reusing the input buffer.
use crate::{build, Settings};
use serde_json::json;
use std::cell::RefCell;
thread_local! {static IO:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};}
#[no_mangle]
pub extern "C" fn prepare(n: usize) -> *mut u8 {
    if n > 16384 {
        return std::ptr::null_mut();
    }
    IO.with_borrow_mut(|b| {
        b.resize(n, 0);
        b.as_mut_ptr()
    })
}
fn write_header(dst: &mut Vec<u8>, value: serde_json::Value) {
    dst.clear();
    dst.extend_from_slice(&[0; 4]);
    serde_json::to_writer(&mut *dst, &value).unwrap();
    let len = dst.len() - 4;
    dst[..4].copy_from_slice(&(len as u32).to_le_bytes());
    while !dst.len().is_multiple_of(4) {
        dst.push(0);
    }
}
fn compute(dst: &mut Vec<u8>) -> Result<(), String> {
    let s = Settings::from_json(serde_json::from_slice(dst).map_err(|e| e.to_string())?)?;
    let kit = build(s, false)?;
    write_header(
        dst,
        json!({"settings":kit.settings,"code":kit.code,"plan":kit.plan,
        "vaneCode":kit.settings.vane()?.filter(|_|kit.settings.base!="none").map(|d| d.code()),
        "report":kit.report,"hardware":kit.hardware,
        "shopping":crate::workshop::shopping(&kit.settings),"workshop":crate::workshop::notes(&kit.settings),
        "parts":kit.parts.iter().map(|p|json!({
          "name":p.name,"color":p.color,"hardware":p.hardware,"v":p.mesh.vertices.len(),
          "f":p.mesh.triangles.len(),"volume":p.mesh.volume()
        })).collect::<Vec<_>>()}),
    );
    for part in kit.parts {
        for v in part.mesh.vertices.into_iter().flatten() {
            dst.extend_from_slice(&(v as f32).to_le_bytes());
        }
        for i in part.mesh.triangles.into_iter().flatten() {
            dst.extend_from_slice(&i.to_le_bytes());
        }
    }
    Ok(())
}
#[no_mangle]
pub extern "C" fn generate() -> *const u8 {
    IO.with_borrow_mut(|b| {
        if let Err(msg) = compute(b) {
            write_header(b, json!({"error":msg}));
        }
        b.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn length() -> usize {
    IO.with_borrow(|b| b.len())
}

#[no_mangle]
pub extern "C" fn vane_preview() -> *const u8 {
    IO.with_borrow_mut(|b| {
        let render = || {
            let code: String = serde_json::from_slice(b).map_err(|e| e.to_string())?;
            let d = crate::tail::Design::parse(&code)?;
            crate::u1::vane_art::render(&d.loops()?, d.hex(), 320)
        };
        *b = render().unwrap_or_else(|e| json!({"error":e}).to_string().into_bytes());
        b.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn save_vane() -> *const u8 {
    IO.with_borrow_mut(|b| {
        let pack = || -> Result<Vec<u8>, String> {
            let s = Settings::from_json(serde_json::from_slice(b).map_err(|e| e.to_string())?)?;
            let o = crate::u1::Options {
                scope: crate::u1::Scope::Share,
                ..Default::default()
            };
            let target = crate::u1::output::Target::from_values(&json!({"scope":"share"}))?;
            Ok(crate::u1::output::prepare(&s, &o, &target, true, None)?.zip())
        };
        *b = pack().unwrap_or_else(|e| json!({"error":e}).to_string().into_bytes());
        b.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn save_u1() -> *const u8 {
    IO.with_borrow_mut(|b| {
        let result = (|| {
            let mut input: serde_json::Value =
                serde_json::from_slice(b).map_err(|e| e.to_string())?;
            let settings = Settings::from_json(input["settings"].take())?;
            let options = serde_json::from_value(
                input
                    .get_mut("options")
                    .map(serde_json::Value::take)
                    .unwrap_or(json!({})),
            )
            .map_err(|e| e.to_string())?;
            crate::u1::export(&settings, &options)
        })();
        *b = match result {
            Ok(project) => project.bytes,
            Err(error) => json!({"error":error}).to_string().into_bytes(),
        };
        b.as_ptr()
    })
}
