use munjigi_core::{
    inventory::{discover_inventory_index, discover_local_inventory},
    quarantine::{
        delete_asset_permanently, promote_skill_to_global, quarantine_asset, restore_quarantined,
    },
    remediation::{approve_asset_hash, load_approved_hashes},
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
    if !in_private_home("info_skill_lifecycle") {
        return;
    }
    test_info_skill();
}

fn in_private_home(test: &str) -> bool {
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
            .args(["--exact", test])
            .status()
            .unwrap();
        fs::remove_dir_all(home).unwrap();
        assert!(result.success());
        return false;
    }
    true
}

fn test_info_skill() {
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

#[test]
fn promote_move_copy_and_collision() {
    if !in_private_home("promote_move_copy_and_collision") {
        return;
    }
    let home = std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap());
    for (host, folder, copy_only) in [
        ("codex", ".codex", false),
        ("claude-code", ".claude", true),
        ("cursor", ".cursor", false),
        ("antigravity-cli", ".gemini/config", true),
    ] {
        let name = Ulid::new().to_string();
        let src = home.join(folder).join("skills").join(&name);
        let dst = home.join(".agents/skills").join(&name);
        fs::create_dir_all(src.join("docs")).unwrap();
        fs::write(src.join("docs/test.md"), "updated").unwrap();
        let id = format!("{host}:skill:{name}");
        let shared = format!("shared-agents:skill:{name}");
        approve_asset_hash(&id, "original-hash").unwrap();
        promote_skill_to_global(&id, copy_only).unwrap();
        assert_eq!(src.exists(), copy_only);
        assert_eq!(
            fs::read_to_string(dst.join("docs/test.md")).unwrap(),
            "updated"
        );
        let approvals = load_approved_hashes();
        assert_eq!(approvals[&shared], "original-hash");
        assert_eq!(approvals.contains_key(&id), copy_only);
        if copy_only {
            fs::write(src.join("docs/test.md"), "different").unwrap();
            assert_eq!(
                promote_skill_to_global(&id, false).unwrap_err(),
                "global_skill_already_exists"
            );
            assert_eq!(
                fs::read_to_string(dst.join("docs/test.md")).unwrap(),
                "updated"
            );
            assert!(src.exists());
        }
    }
}

#[test]
fn antigravity_hooks() {
    use munjigi_core::hooks::{
        install_antigravity_hook, munjigi_data_dir, uninstall_antigravity_hook,
    };
    use serde_json::{json, Value};
    if !in_private_home("antigravity_hooks") {
        return;
    }
    let home = std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap());
    let path = home.join(".gemini/config/hooks.json");
    let cli = home.join("Program Files/munjigi-cli.exe");
    assert!(!uninstall_antigravity_hook(&path).unwrap());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let other = json!({"other":{"enabled":false}});
    fs::write(&path, other.to_string()).unwrap();
    install_antigravity_hook(&path, &cli).unwrap();
    install_antigravity_hook(&path, &cli).unwrap();
    let read = || serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        read(),
        json!({"other":other["other"],"munjigi-guard":{
            "enabled":true,"PreToolUse":[{"matcher":".*","hooks":[{"type":"command","command":cli,"timeout":5}]}]
        }})
    );
    let mut backups = fs::read_dir(munjigi_data_dir().join("backups")).unwrap();
    assert_eq!(
        fs::read_to_string(backups.next().unwrap().unwrap().path()).unwrap(),
        other.to_string()
    );
    assert!(backups.next().is_none());
    let agent = discover_local_inventory()
        .0
        .into_iter()
        .find(|a| a.agent_id == "antigravity-cli")
        .unwrap();
    assert!(agent.detected && agent.hook_installed);
    assert!(uninstall_antigravity_hook(&path).unwrap());
    assert_eq!(read(), other);
    assert!(!uninstall_antigravity_hook(&path).unwrap());
    for invalid in ["[]", "{"] {
        fs::write(&path, invalid).unwrap();
        assert!(install_antigravity_hook(&path, &cli).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), invalid);
    }
}
