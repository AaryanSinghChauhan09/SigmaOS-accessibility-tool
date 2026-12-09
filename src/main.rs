use accessibility_tool::*;
use std::process::Command;

fn main() {
    println!("installed tools:");
    for (n, d) in installed_tools() {
        println!("  {n} — {d}");
    }
    println!("\nsettings audit:");
    let mut audits = Vec::new();
    for (schema, key, label) in A11Y_KEYS {
        let out = Command::new("gsettings")
            .args(["get", schema, key])
            .output();
        let val = out.ok().and_then(|o| parse_gsettings_bool(&o.stdout));
        println!("  {schema}/{key} = {:?}  ({label})", val);
        audits.push(KeyAudit {
            schema: schema.to_string(),
            key: key.to_string(),
            label: label.to_string(),
            value: val,
            enabled_meaning: "assistive feature",
        });
    }
    println!("\n{}", summary(&audits));
}
