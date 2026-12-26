//! The three entries of the JNI function table the door calls are at the indexes the NDK's jni.h gives them (the table is an array of function pointers: a wrong index is a crash on the phone, not a compile error).
use babydroid_face::jni::{GET_STRING_UTF_CHARS, RELEASE_STRING_UTF_CHARS, SET_BYTE_ARRAY_REGION};
use std::path::PathBuf;

fn header() -> Option<String> {
    let sdk = std::env::var("ANDROID_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap()).join("Library/Android/sdk"));
    let mut ndks: Vec<PathBuf> = std::fs::read_dir(sdk.join("ndk")).ok()?.filter_map(|e| e.ok()).map(|e| e.path()).collect(); ndks.sort();
    for n in ndks.iter().rev() {
        let h = n.join("toolchains/llvm/prebuilt").read_dir().ok()?.filter_map(|e| e.ok()).map(|e| e.path().join("sysroot/usr/include/jni.h")).find(|p| p.exists());
        if let Some(h) = h { return std::fs::read_to_string(h).ok(); }
    }
    None
}
/// the names of the function table in order: `reserved0..3` are entries too
fn table(h: &str) -> Vec<String> {
    let a = h.find("struct JNINativeInterface {").expect("the table"); let b = a + h[a..].find("\n};").expect("its end"); let body = &h[a..b];
    let mut out = vec![]; let mut i = 0; let by = body.as_bytes();
    while i < by.len() {
        if body[i..].starts_with("reserved") && by[i + 8].is_ascii_digit() { out.push(body[i..i + 9].to_string()); i += 9; continue; }
        if body[i..].starts_with("(JNICALL *") || body[i..].starts_with("(*") { let s = body[i..].find('*').unwrap() + i + 1; let e = body[s..].find(')').unwrap() + s; out.push(body[s..e].trim().to_string()); i = e; continue; }
        i += 1;
    }
    out
}

#[test]
fn the_door_calls_the_table_entries_it_means() {
    let Some(h) = header() else { eprintln!("no NDK found: the indexes are not checked"); return };
    let t = table(&h);
    assert!(t.len() > 220, "read {} entries", t.len());
    assert_eq!(t.get(4).map(String::as_str), Some("GetVersion"), "the four reserved entries come first");
    for (name, idx) in [("GetStringUTFChars", GET_STRING_UTF_CHARS), ("ReleaseStringUTFChars", RELEASE_STRING_UTF_CHARS), ("SetByteArrayRegion", SET_BYTE_ARRAY_REGION)] {
        assert_eq!(t.get(idx).map(String::as_str), Some(name), "entry {idx} of the table is {:?}, not {name}", t.get(idx));
    }
}

