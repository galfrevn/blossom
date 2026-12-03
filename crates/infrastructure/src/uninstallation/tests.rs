use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use blossom_application::connection::{HooksFault, IncludedAdapter};

use super::{KeptEntry, KeptReason, Uninstallation};
use crate::temporary::TemporaryFolder;

const THEIRS: &str = "{\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\"\n          }\n        ]\n      }\n    ]\n  }\n}\n";

fn with_blossom(name: &str) -> String {
    format!(
        "{{\n  \"hooks\": {{\n    \"Stop\": [\n      {{\n        \"hooks\": [\n          {{\n            \"type\": \"command\",\n            \"command\": \"say done\"\n          }}\n        ]\n      }},\n      {{\n        \"hooks\": [\n          {{\n            \"type\": \"command\",\n            \"command\": \"curl --unix-socket \\\"$HOME/Library/Application Support/Blossom/{name}/socket\\\" http://localhost/\"\n          }}\n        ]\n      }}\n    ]\n  }}\n}}\n"
    )
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn data(home: &Path, name: &str) -> std::path::PathBuf {
    home.join("Library/Application Support").join(name)
}

#[test]
fn the_installed_blossom_takes_out_its_hooks_and_its_folder_and_keeps_the_backups() {
    let home = TemporaryFolder::new("uninstallation-installed");
    let outside = TemporaryFolder::new("uninstallation-outside");
    let folder = data(&home.0, "Blossom");
    let settings = home.0.join(".claude/settings.json");
    write(&settings, &with_blossom("claude"));
    write(&home.0.join(".codex/hooks.json"), THEIRS);
    write(&folder.join("configuration.json"), "{}");
    write(
        &folder.join("state.json"),
        r#"{ "catalog": { "installed": ["ab"] } }"#,
    );
    write(&folder.join("adapters/claude/manifest.json"), "{}");
    write(&folder.join("plugins/tally.wasm"), "module");
    write(&folder.join("backups/claude/20261201T214530Z.json"), THEIRS);
    write(&outside.0.join("dotfile.json"), "{}");
    symlink(outside.0.join("dotfile.json"), folder.join("linked.json")).unwrap();
    fs::create_dir_all(folder.join("claude")).unwrap();

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Claude);
    assert_eq!(plan.hooks[0].path, settings);
    assert_eq!(plan.hooks[0].fault, None);
    assert_eq!(
        plan.removed,
        [
            "adapters",
            "claude",
            "configuration.json",
            "linked.json",
            "plugins",
            "state.json"
        ]
        .map(|name| folder.join(name))
        .to_vec()
    );
    assert_eq!(
        plan.kept,
        vec![KeptEntry {
            path: folder.join("backups"),
            reason: KeptReason::Backups,
        }]
    );

    assert!(plan.carry_out().is_empty());

    assert!(!fs::read_to_string(&settings).unwrap().contains("Blossom"));
    assert_eq!(
        fs::read_to_string(home.0.join(".codex/hooks.json")).unwrap(),
        THEIRS
    );
    assert!(outside.0.join("dotfile.json").exists());
    let left: Vec<_> = fs::read_dir(&folder)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    assert_eq!(left, ["backups"]);
    assert_eq!(
        fs::read_dir(folder.join("backups/claude")).unwrap().count(),
        2
    );
}

#[test]
fn asked_to_the_backups_go_too_with_the_folder() {
    let home = TemporaryFolder::new("uninstallation-backups");
    let folder = data(&home.0, "Blossom");
    write(
        &home.0.join(".gemini/settings.json"),
        &with_blossom("gemini"),
    );
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, true).unwrap();

    assert!(plan.kept.is_empty());
    assert!(plan.removed.contains(&folder.join("backups")));
    assert!(plan.carry_out().is_empty());
    assert!(!folder.exists());
    assert!(
        !fs::read_to_string(home.0.join(".gemini/settings.json"))
            .unwrap()
            .contains("Blossom")
    );
}

#[test]
fn the_hooks_file_of_copilot_is_emptied_of_blossom_and_keeps_its_version() {
    let home = TemporaryFolder::new("uninstallation-copilot");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".copilot/hooks/blossom.json");
    write(
        &hooks,
        include_str!("../../../../adapters/copilot/hooks.json"),
    );
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Copilot);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(
        fs::read_to_string(&hooks).unwrap(),
        "{\n  \"version\": 1\n}\n"
    );
}

#[test]
fn the_hook_of_antigravity_is_taken_out_of_the_file_and_the_hooks_of_the_user_stay() {
    let home = TemporaryFolder::new("uninstallation-antigravity");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".gemini/config/hooks.json");
    let theirs = "{\n  \"reminder\": {\n    \"Stop\": [\n      {\n        \"command\": \"say done\"\n      }\n    ]\n  }\n}\n";
    let blossom = include_str!("../../../../adapters/antigravity/hooks.json");
    let both = format!(
        "{},\n  {}",
        theirs.trim_end().trim_end_matches('}').trim_end(),
        &blossom[blossom.find("\"blossom\"").unwrap()..]
    );
    write(&hooks, &both);
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Antigravity);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(fs::read_to_string(&hooks).unwrap(), theirs);
}

#[test]
fn the_hooks_file_of_grok_is_emptied_of_blossom() {
    let home = TemporaryFolder::new("uninstallation-grok");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".grok/hooks/blossom.json");
    write(&hooks, include_str!("../../../../adapters/grok/hooks.json"));
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Grok);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(fs::read_to_string(&hooks).unwrap(), "{}\n");
}

#[test]
fn the_configuration_of_kimi_loses_the_entries_of_blossom_and_keeps_those_of_the_user() {
    let home = TemporaryFolder::new("uninstallation-kimi");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".kimi-code/config.toml");
    let theirs = "# mine\n[[hooks]]\nevent = \"Stop\"\ncommand = \"say done\"\n";
    write(
        &hooks,
        &format!(
            "{theirs}\n{}",
            include_str!("../../../../adapters/kimi/hooks.toml")
        ),
    );
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Kimi);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(fs::read_to_string(&hooks).unwrap(), theirs);
}

#[test]
fn the_hooks_file_of_vibe_with_the_entries_of_blossom_alone_is_left_empty() {
    let home = TemporaryFolder::new("uninstallation-vibe");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".vibe/hooks.toml");
    write(&hooks, include_str!("../../../../adapters/vibe/hooks.toml"));
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Vibe);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(fs::read_to_string(&hooks).unwrap(), "");
}

#[test]
fn the_configuration_of_codewhale_loses_the_entries_of_blossom_and_keeps_the_switch() {
    let home = TemporaryFolder::new("uninstallation-codewhale");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".codewhale/config.toml");
    let theirs = "model = \"deepseek-v4-pro\"\n";
    write(
        &hooks,
        &format!(
            "{theirs}\n{}",
            include_str!("../../../../adapters/codewhale/hooks.toml")
        ),
    );
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Codewhale);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(
        fs::read_to_string(&hooks).unwrap(),
        format!("{theirs}\n[hooks]\nenabled = true\n")
    );
}

#[test]
fn the_configuration_of_hermes_loses_the_entries_of_blossom_and_keeps_those_of_the_user() {
    let home = TemporaryFolder::new("uninstallation-hermes");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".hermes/config.yaml");
    let theirs = "model:\n  default: x\nhooks_auto_accept: false\n";
    write(
        &hooks,
        &format!(
            "{theirs}{}",
            include_str!("../../../../adapters/hermes/hooks.yaml")
        ),
    );
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Hermes);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(fs::read_to_string(&hooks).unwrap(), theirs);
}

#[test]
fn the_settings_of_the_agents_that_copied_claude_code_lose_the_hooks_of_blossom_alone() {
    for (adapter, target) in [
        (IncludedAdapter::Qoder, ".qoder/settings.json"),
        (IncludedAdapter::Qwen, ".qwen/settings.json"),
        (IncludedAdapter::Devin, ".config/devin/config.json"),
        (IncludedAdapter::CodeBuddy, ".codebuddy/settings.json"),
        (IncludedAdapter::Droid, ".factory/settings.local.json"),
        (IncludedAdapter::Trae, ".trae/hooks.json"),
        (IncludedAdapter::QoderWork, ".qoderwork/settings.json"),
        (IncludedAdapter::QwenWork, ".qwenwork/settings.json"),
    ] {
        let home = TemporaryFolder::new(&format!("uninstallation-{}", adapter.name()));
        let folder = data(&home.0, "Blossom");
        let settings = home.0.join(target);
        write(&settings, &with_blossom(adapter.name()));
        write(&folder.join("configuration.json"), "{}");

        let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

        assert_eq!(plan.hooks.len(), 1);
        assert_eq!(plan.hooks[0].adapter, adapter);
        assert_eq!(plan.hooks[0].path, settings);
        assert!(plan.carry_out().is_empty());
        assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    }
}

#[test]
fn the_configuration_of_zcode_loses_the_hooks_of_blossom_and_the_switch_they_needed() {
    let home = TemporaryFolder::new("uninstallation-zcode");
    let folder = data(&home.0, "Blossom");
    let configuration = home.0.join(".zcode/cli/config.json");
    write(
        &configuration,
        "{\n  \"theme\": \"dark\",\n  \"hooks\": {\n    \"enabled\": true,\n    \"events\": {\n      \"Stop\": [\n        {\n          \"hooks\": [\n            {\n              \"type\": \"command\",\n              \"command\": \"curl --unix-socket \\\"$HOME/Library/Application Support/Blossom/zcode/socket\\\" http://localhost/\"\n            }\n          ]\n        }\n      ]\n    }\n  }\n}\n",
    );
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::ZCode);
    assert!(plan.carry_out().is_empty());
    assert_eq!(
        fs::read_to_string(&configuration).unwrap(),
        "{\n  \"theme\": \"dark\"\n}\n"
    );
}

#[test]
fn the_hooks_file_of_kiro_is_emptied_of_blossom_and_keeps_its_version_and_list() {
    let home = TemporaryFolder::new("uninstallation-kiro");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".kiro/hooks/blossom.json");
    write(&hooks, include_str!("../../../../adapters/kiro/hooks.json"));
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].adapter, IncludedAdapter::Kiro);
    assert_eq!(plan.hooks[0].path, hooks);
    assert!(plan.carry_out().is_empty());
    assert_eq!(
        fs::read_to_string(&hooks).unwrap(),
        "{\n  \"version\": \"v1\",\n  \"hooks\": []\n}\n"
    );
}

#[test]
fn a_development_build_leaves_the_hooks_and_the_folder_it_shares_with_the_installed_one() {
    let home = TemporaryFolder::new("uninstallation-development");
    let folder = data(&home.0, "Blossom Development");
    let shared = data(&home.0, "Blossom");
    let settings = home.0.join(".claude/settings.json");
    write(&settings, &with_blossom("claude"));
    write(&shared.join("configuration.json"), "{}");
    write(&folder.join("configuration.json"), "{}");

    let plan = Uninstallation::plan(&home.0, &folder, true).unwrap();

    assert!(plan.hooks.is_empty());
    assert_eq!(
        plan.kept,
        vec![
            KeptEntry {
                path: settings.clone(),
                reason: KeptReason::Shared,
            },
            KeptEntry {
                path: shared.clone(),
                reason: KeptReason::Shared,
            },
        ]
    );
    assert!(plan.carry_out().is_empty());
    assert!(!folder.exists());
    assert!(shared.join("configuration.json").exists());
    assert_eq!(
        fs::read_to_string(&settings).unwrap(),
        with_blossom("claude")
    );
}

#[test]
fn a_file_it_cannot_read_as_json_is_named_and_left_as_it_is() {
    let home = TemporaryFolder::new("uninstallation-unclear");
    let folder = data(&home.0, "Blossom");
    let hooks = home.0.join(".cursor/hooks.json");
    let commented = format!("// mine\n{}", with_blossom("cursor"));
    write(&hooks, &commented);

    let plan = Uninstallation::plan(&home.0, &folder, false).unwrap();

    assert_eq!(plan.hooks.len(), 1);
    assert_eq!(plan.hooks[0].fault, Some(HooksFault::NotJson));
    assert!(plan.kept.is_empty());
    assert!(plan.carry_out().is_empty());
    assert_eq!(fs::read_to_string(&hooks).unwrap(), commented);
}

#[test]
fn only_a_folder_of_application_support_is_planned_and_a_linked_one_is_not_emptied() {
    let home = TemporaryFolder::new("uninstallation-elsewhere");
    let outside = TemporaryFolder::new("uninstallation-target");
    write(&outside.0.join("configuration.json"), "{}");

    for folder in [
        home.0.clone(),
        home.0.join("Library"),
        home.0.join("Library/Application Support"),
        home.0.join("Library/Application Support/Blossom/plugins"),
        home.0.join("Library/Application Support/../Blossom"),
        outside.0.clone(),
    ] {
        assert_eq!(
            Uninstallation::plan(&home.0, &folder, true),
            None,
            "{folder:?}"
        );
    }

    let folder = data(&home.0, "Blossom");
    fs::create_dir_all(folder.parent().unwrap()).unwrap();
    symlink(&outside.0, &folder).unwrap();
    let plan = Uninstallation::plan(&home.0, &folder, true).unwrap();

    assert!(plan.removed.is_empty());
    assert_eq!(
        plan.kept,
        vec![KeptEntry {
            path: folder.clone(),
            reason: KeptReason::Link,
        }]
    );
    assert!(plan.carry_out().is_empty());
    assert!(outside.0.join("configuration.json").exists());
}
