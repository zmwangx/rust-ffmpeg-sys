//! `Debug` with names for FFmpeg's enums. Part of build.rs, and of `tests/enum_names.rs`.

use std::fmt::Write;

/// An enum's name with the names and numbers of its values, in the header's order.
pub type EnumNames = (String, Vec<(String, i128)>);

/// bindgen derives `Debug` for FFmpeg's enums, which prints the number alone. This takes that out of the bindings and
/// returns one that knows the names, for exactly the enums that it was taken out of. So if a later bindgen writes them
/// in another way, the names are missing, and it still compiles.
pub fn name_enum_values(bindings: &mut String, enums: &[EnumNames]) -> String {
    let mut out = String::new();
    for (name, values) in enums {
        if !take_debug(bindings, name) {
            continue;
        }
        let is_flags = bindings.contains(&format!("BitOr<{name}>"))
            || bindings.contains(&format!("BitOr < {name} >"));
        let print = if is_flags { "flags" } else { "value" };
        writeln!(
            out,
            "impl ::core::fmt::Debug for {name} {{
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {{
        enum_debug::{print}(f, {name:?}, self.0.into(), &["
        )
        .unwrap();
        for (value_name, value) in values {
            writeln!(out, "            ({value_name:?}, {value}),").unwrap();
        }
        writeln!(out, "        ])\n    }}\n}}").unwrap();
    }
    out
}

/// Takes `Debug` out of the derive that stands right before the struct around a number that is this enum, and says
/// whether it was there.
fn take_debug(bindings: &mut String, name: &str) -> bool {
    // With spaces where rustfmt isn't installed.
    let item = [
        format!("pub struct {name}("),
        format!("pub struct {name} ("),
    ];
    let Some(item) = item.iter().find_map(|item| bindings.find(item)) else {
        return false;
    };
    let Some(head) = bindings[..item].trim_end().strip_suffix(")]") else {
        return false;
    };
    let Some(open) = head.rfind('(') else {
        return false;
    };
    let (start, end) = (open + 1, head.len());
    let traits: Vec<_> = head[start..].split(',').map(str::trim).collect();
    if !head[..open].trim_end().ends_with("derive") || !traits.contains(&"Debug") {
        return false;
    }
    let others: Vec<_> = traits.into_iter().filter(|name| *name != "Debug").collect();
    let others = others.join(", ");
    bindings.replace_range(start..end, &others);
    true
}
