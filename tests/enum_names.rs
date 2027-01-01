//! Which enums build.rs writes a `Debug` for: those that it took bindgen's own away from, and no other. One more would
//! be a second `Debug` for the same type, and the crate wouldn't compile.

#[path = "../enum_names.rs"]
mod enum_names;

use enum_names::name_enum_values;

const OTHER: &str = "#[derive(Debug, Copy, Clone)]\npub struct AVOther(pub i32);\n";

/// What becomes of `OTHER` and this `AVKind` after it, and whether `AVKind` has a `Debug` with names.
fn named(kind: &str) -> (String, bool) {
    let mut bindings = format!("{OTHER}{kind}");
    let enums = [("AVKind".to_string(), vec![("AV_KIND_ONE".to_string(), 1)])];
    let impls = name_enum_values(&mut bindings, &enums);
    let kind = bindings
        .strip_prefix(OTHER)
        .expect("the type before it is as it was");
    (
        kind.to_string(),
        impls.contains("Debug for AVKind") && impls.contains(r#"("AV_KIND_ONE", 1)"#),
    )
}

#[test]
fn the_derive_makes_way_for_the_names() {
    for (before, after) in [
        (
            "#[repr(transparent)]\n#[derive(Debug, Copy, Clone)]\npub struct AVKind(pub u32);",
            "#[repr(transparent)]\n#[derive(Copy, Clone)]\npub struct AVKind(pub u32);",
        ),
        (
            "#[derive(Copy, Clone, Debug)]\npub struct AVKind(pub u32);",
            "#[derive(Copy, Clone)]\npub struct AVKind(pub u32);",
        ),
        // Without rustfmt.
        (
            "# [derive (Debug , Copy , Clone)] pub struct AVKind (pub u32) ;",
            "# [derive (Copy, Clone)] pub struct AVKind (pub u32) ;",
        ),
    ] {
        assert_eq!(named(before), (after.to_string(), true));
    }
}

#[test]
fn an_enum_that_is_written_in_another_way_keeps_what_it_has() {
    for kind in [
        "",
        "pub struct AVKind(pub u32);",
        "#[derive(Copy, Clone)]\npub struct AVKind(pub u32);",
        "#[derive(Debug, Copy, Clone)]\npub struct AVKind { value: u32 }",
        "#[derive(Debug, Copy, Clone)]\npub enum AVKind { AV_KIND_ONE = 1 }",
        "#[derive(Debug, Copy, Clone)]\n#[repr(transparent)]\npub struct AVKind(pub u32);",
        "#[derive(Debug, Copy, Clone)]\npub struct AVKindOfAnother(pub u32);",
    ] {
        assert_eq!(named(kind), (kind.to_string(), false));
    }
}
