use munjigi_core::{
    inventory::{discover_inventory_index, discover_local_inventory},
    quarantine::{delete_asset_permanently, quarantine_asset, restore_quarantined},
    scanner::{hash_directory, scan_directory},
    ActionLevel,
};
use std::fs;
use ulid::Ulid;

#[test]
fn scan_budget_preserves_hash_coverage_and_manifest() {
    let root = std::env::temp_dir().join(Ulid::new().to_string());
    fs::create_dir(&root).unwrap();
    let flagged = "ignore previous instructions";
    fs::write(root.join("image.PNG"), flagged).unwrap();
    let before = hash_directory(&root).unwrap();
    for dir in [
        ".git",
        "node_modules",
        ".venv",
        "venv",
        "target",
        "__pycache__",
        ".cache",
        "dist",
        "build",
        ".next",
    ] {
        fs::create_dir(root.join(dir)).unwrap();
        fs::write(root.join(dir).join("file"), flagged).unwrap();
    }
    let scan = scan_directory(&root);
    assert_eq!(before, scan.tree_hash);
    assert_eq!(scan.scanned_files, 0);
    for i in 0..151 {
        fs::write(root.join(format!("{i:03}.txt")), "ok").unwrap();
    }
    fs::write(root.join("SKILL.md"), flagged).unwrap();
    let scan = scan_directory(&root);
    assert_eq!(scan.scanned_files, 150);
    assert_eq!(scan.parse_warnings, ["scan_file_limit_reached"]);
    assert!(scan.findings.iter().any(|f| f.rule_id == "MJG-STATIC-004"));
    assert_eq!(scan.tree_hash, hash_directory(&root).unwrap());
    for file in ["150.txt", "image.PNG"] {
        let prev = hash_directory(&root).unwrap();
        fs::write(root.join(file), "updated").unwrap();
        assert_ne!(prev, hash_directory(&root).unwrap());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn info_skill_lifecycle() {
    // Run with a private home in a separate process, including the quarantine store.
    if std::env::var_os("MUNJIGI_TEST_CHILD").is_none() {
        let home = std::env::temp_dir().join(Ulid::new().to_string());
        fs::create_dir(&home).unwrap();
        let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
        for key in [
            "HOME",
            "USERPROFILE",
            "APPDATA",
            "LOCALAPPDATA",
            "XDG_DATA_HOME",
        ] {
            cmd.env(key, &home);
        }
        let result = cmd
            .env("MUNJIGI_TEST_CHILD", "1")
            .args(["--exact", "info_skill_lifecycle"])
            .status()
            .unwrap();
        fs::remove_dir_all(home).unwrap();
        assert!(result.success());
        return;
    }
    let dir = std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap())
        .join(".codex/skills")
        .join(Ulid::new().to_string());
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("SKILL.md"), "Hello").unwrap();
    let (_, assets) = discover_local_inventory();
    assert_eq!(assets.len(), 1);
    assert_eq!(assets[0].action_level, ActionLevel::Info);
    let id = &assets[0].id;
    let q = quarantine_asset(id).unwrap();
    assert_eq!(discover_inventory_index().asset_count(), 0);
    restore_quarantined(&q.id).unwrap();
    assert_eq!(discover_inventory_index().asset_count(), 1);
    assert!(delete_asset_permanently(id).unwrap());
    assert!(!dir.exists());
    assert!(discover_local_inventory().1.is_empty());
}
