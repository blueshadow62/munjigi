use std::env;
use std::fs;
use std::path::Path;

fn collect_yamls(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_yamls(&p, out);
        } else if p.extension().and_then(|e| e.to_str()) == Some("yaml") {
            if let Ok(raw) = fs::read_to_string(&p) {
                out.push(raw);
            }
        }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=rules/atr");
    let rules_dir = Path::new("rules/atr");
    let mut yamls = Vec::new();
    collect_yamls(rules_dir, &mut yamls);

    let out_dir = env::var("OUT_DIR").unwrap();
    let dest = Path::new(&out_dir).join("embedded_atr_rules.rs");
    let mut code = String::from("pub static EMBEDDED_ATR_YAMLS: &[&str] = &[\n");
    for y in &yamls {
        code.push_str(&format!("    {:?},\n", y));
    }
    code.push_str("];\n");
    fs::write(dest, code).unwrap();
}
