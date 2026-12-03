use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use blossom_application::configuration::AdapterCommand;
use blossom_application::connection::{
    ConnectionReport, ConnectionTask, Hooks, HooksFault, IncludedAdapter, Installation,
};
use blossom_application::event::Event;
use blossom_application::package::{
    HookTemplate, PackageIdentifier, PackageOrigin, PackageTool, PackageTrust, PackageVersion,
    ResolvedPackage,
};
use blossom_application::ports::{AdapterPackages, Connections};

use super::hooks::{Format, Layout, Shape, Template};
use super::{HookConnections, HooksFile, removal};
use crate::catalog::digest;
use crate::temporary::TemporaryFolder;

const PATIENCE: Duration = Duration::from_secs(10);
const STAMP_LENGTH: usize = "20261201T214530Z".len();
const TOML_TEMPLATE: &str = "[[hooks]]\nevent = \"Stop\"\ncommand = 'curl --unix-socket \"$HOME/Library/Application Support/Blossom/kimi/socket\" http://localhost/stop'\ntimeout = 5\n";
const TOML_OF_THE_USER: &str =
    "# mine\nmodel = \"kimi\"\n\n[[hooks]]\nevent = \"Stop\"\ncommand = \"say done\"\n";
const YAML_TEMPLATE: &str = "hooks:\n  on_session_end:\n    - command: 'curl --unix-socket \"$HOME/Library/Application Support/Blossom/hermes/socket\" http://localhost/stop'\n      timeout: 5\n";
const YAML_OF_THE_USER: &str =
    "# mine\nmodel: hermes\nhooks:\n  on_session_end:\n    - command: say done\n";
const THEIRS: &str = "{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\"\n          }\n        ]\n      }\n    ]\n  }\n}\n";

#[test]
fn what_is_installed_and_connected_is_found_through_the_path_of_the_login_shell() {
    let home = TemporaryFolder::new("connections-inspect");
    let tools = home.0.join("tools");
    program(&tools.join("claude"));
    program(&home.0.join(".opencode/bin/opencode"));
    write(&home.0.join(".codex/hooks.json"), "// mine\n{}");
    let (connections, reports) = started(&home.0, &tools);

    let inspected = next(&reports);

    assert_eq!(inspected.len(), IncludedAdapter::ALL.len());
    assert_eq!(
        inspection(&inspected, IncludedAdapter::Claude),
        (Installation::Found, Hooks::Absent)
    );
    assert_eq!(
        inspection(&inspected, IncludedAdapter::Codex),
        (Installation::Missing, Hooks::LeftAlone(HooksFault::NotJson))
    );
    assert_eq!(
        inspection(&inspected, IncludedAdapter::OpenCode),
        (Installation::Found, Hooks::NotNeeded)
    );
    drop(connections);
}

#[test]
fn connecting_merges_the_hooks_keeps_a_dated_copy_and_disconnecting_gives_the_file_back() {
    let home = TemporaryFolder::new("connections-connect");
    let settings = home.0.join(".claude/settings.json");
    write(&settings, THEIRS);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::Complete,
        }
    );
    let written = fs::read_to_string(&settings).unwrap();
    assert!(written.starts_with("{\n  \"model\": \"opus\",\n  \"hooks\": {\n    \"Stop\": [\n      {\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"say done\""));
    assert!(written.contains("Blossom/claude/socket"));
    assert_eq!(backups(&home.0, "claude"), [THEIRS.to_owned()]);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    report(&reports);
    assert_eq!(backups(&home.0, "claude").len(), 1);

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Claude,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(backups(&home.0, "claude").len(), 2);
    assert!(leftovers(&home.0.join(".claude")).is_empty());
}

#[test]
fn a_missing_file_and_its_folder_are_created_with_the_hooks_of_blossom_alone() {
    let home = TemporaryFolder::new("connections-create");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Cursor,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });

    assert!(matches!(
        report(&reports),
        ConnectionReport::Connected { .. }
    ));
    let created = home.0.join(".cursor/hooks.json");
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        fs::read_to_string(adapters().join("cursor/hooks.json")).unwrap()
    );
    assert_eq!(
        fs::metadata(&created).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(backups(&home.0, "cursor").is_empty());
}

#[test]
fn copilot_gets_a_hooks_file_of_blossom_alone_that_disconnecting_leaves_with_its_version() {
    let home = TemporaryFolder::new("connections-copilot");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Copilot,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Copilot,
            hooks: Hooks::Complete,
        }
    );
    let created = home.0.join(".copilot/hooks/blossom.json");
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        fs::read_to_string(adapters().join("copilot/hooks.json")).unwrap()
    );
    assert_eq!(
        fs::metadata(home.0.join(".copilot/hooks"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Copilot,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Copilot,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        "{\n  \"version\": 1\n}\n"
    );
    assert_eq!(backups(&home.0, "copilot").len(), 1);
    assert_eq!(leftovers(&home.0.join(".copilot/hooks")), ["blossom.json"]);
}

#[test]
fn antigravity_merges_its_hook_into_the_file_of_the_user_beside_gemini_and_leaves_it_alone() {
    let home = TemporaryFolder::new("connections-antigravity");
    let hooks = home.0.join(".gemini/config/hooks.json");
    let theirs = "{\n  \"reminder\": {\n    \"PreInvocation\": [\n      {\n        \"type\": \"command\",\n        \"command\": \"./scripts/reminder.sh\"\n      }\n    ]\n  }\n}\n";
    write(&hooks, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    for adapter in [IncludedAdapter::Gemini, IncludedAdapter::Antigravity] {
        connections.perform(ConnectionTask::Connect {
            adapter,
            arguments: Vec::new(),
            trust: PackageTrust::default(),
        });
        assert_eq!(
            report(&reports),
            ConnectionReport::Connected {
                adapter,
                hooks: Hooks::Complete,
            }
        );
    }
    let written = fs::read_to_string(&hooks).unwrap();
    assert!(written.starts_with(theirs.trim_end().trim_end_matches('}').trim_end()));
    assert!(written.contains("\"blossom\": {"));
    assert!(written.contains("Blossom/antigravity/socket"));
    assert!(!written.contains("Blossom/gemini/socket"));
    assert!(
        !fs::read_to_string(home.0.join(".gemini/settings.json"))
            .unwrap()
            .contains("Blossom/antigravity/socket")
    );
    assert_eq!(backups(&home.0, "antigravity"), [theirs.to_owned()]);
    assert!(backups(&home.0, "gemini").is_empty());

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Antigravity,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Antigravity,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&hooks).unwrap(), theirs);
    assert!(
        fs::read_to_string(home.0.join(".gemini/settings.json"))
            .unwrap()
            .contains("Blossom/gemini/socket")
    );
    assert!(leftovers(&home.0.join(".gemini/config")).is_empty());
}

#[test]
fn grok_is_found_in_its_folder_and_gets_a_hooks_file_of_blossom_alone() {
    let home = TemporaryFolder::new("connections-grok");
    program(&home.0.join(".grok/bin/grok"));
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::Grok),
        (Installation::Found, Hooks::Absent)
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Grok,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Grok,
            hooks: Hooks::Complete,
        }
    );
    let created = home.0.join(".grok/hooks/blossom.json");
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        fs::read_to_string(adapters().join("grok/hooks.json")).unwrap()
    );

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Grok,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Grok,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&created).unwrap(), "{}\n");
    assert_eq!(backups(&home.0, "grok").len(), 1);
    assert_eq!(leftovers(&home.0.join(".grok/hooks")), ["blossom.json"]);
}

#[test]
fn kiro_is_found_and_gets_a_hooks_file_of_blossom_alone_beside_those_of_the_user() {
    let home = TemporaryFolder::new("connections-kiro");
    program(&home.0.join(".local/bin/kiro-cli"));
    let theirs = home.0.join(".kiro/hooks/lint.json");
    let lint = "{\"version\": \"v1\", \"hooks\": []}\n";
    write(&theirs, lint);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::Kiro),
        (Installation::Found, Hooks::Absent)
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Kiro,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Kiro,
            hooks: Hooks::Complete,
        }
    );
    let created = home.0.join(".kiro/hooks/blossom.json");
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        fs::read_to_string(adapters().join("kiro/hooks.json")).unwrap()
    );

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Kiro,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Kiro,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(
        fs::read_to_string(&created).unwrap(),
        "{\n  \"version\": \"v1\",\n  \"hooks\": []\n}\n"
    );
    assert_eq!(fs::read_to_string(&theirs).unwrap(), lint);
    assert_eq!(backups(&home.0, "kiro").len(), 1);
    assert_eq!(leftovers(&home.0.join(".kiro/hooks")), ["blossom.json"]);
}

#[test]
fn kimi_is_found_in_its_folder_and_its_entries_follow_those_of_the_user_and_leave_again() {
    connects_in_toml(
        IncludedAdapter::Kimi,
        ".kimi-code/bin/kimi",
        ".kimi-code/config.toml",
        "# mine\ndefault_model = \"kimi-k2\"\n\n[[hooks]]\nevent = \"PreToolUse\"\nmatcher = \"Bash\"\ncommand = \"node ~/.kimi-code/hooks/guard.mjs\"\ntimeout = 5\n\n[loop_control]\nmax_steps_per_turn = 100\n",
        "\n\n[loop_control]",
    );
}

#[test]
fn vibe_is_found_and_its_entries_follow_those_of_the_user_and_leave_again() {
    connects_in_toml(
        IncludedAdapter::Vibe,
        ".local/bin/vibe",
        ".vibe/hooks.toml",
        "# guards\n[[hooks]]\nname = \"deny-rm-rf\"\ntype = \"pre_tool\"\nmatch = \"bash\"\ncommand = \"uv run python /path/to/guard-bash\"\ntimeout = 60.0\n",
        "\n",
    );
}

#[test]
fn qoder_is_found_and_its_hooks_follow_those_of_the_user_and_leave_again() {
    connects_in_json(
        IncludedAdapter::Qoder,
        ".local/bin/qoder",
        ".qoder/settings.json",
    );
}

#[test]
fn qwen_is_found_and_its_hooks_follow_those_of_the_user_and_leave_again() {
    connects_in_json(
        IncludedAdapter::Qwen,
        ".local/bin/qwen",
        ".qwen/settings.json",
    );
}

#[test]
fn hooks_qwen_code_was_told_to_turn_off_are_left_as_they_are_and_said_so() {
    let home = TemporaryFolder::new("connections-qwen-off");
    program(&home.0.join(".local/bin/qwen"));
    let path = home.0.join(".qwen/settings.json");
    let theirs = THEIRS.replacen('{', "{\n  \"disableAllHooks\": true,", 1);
    write(&path, &theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::Qwen),
        (Installation::Found, Hooks::LeftAlone(HooksFault::TurnedOff))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Qwen,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::Qwen,
            hooks: Hooks::LeftAlone(HooksFault::TurnedOff),
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert!(backups(&home.0, "qwen").is_empty());

    write(
        &path,
        &THEIRS.replacen('{', "{\n  \"disableAllHooks\": false,", 1),
    );
    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Qwen,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert!(matches!(
        report(&reports),
        ConnectionReport::Connected { .. }
    ));
}

#[test]
fn devin_is_found_and_its_hooks_follow_those_of_the_user_and_leave_again() {
    connects_in_json(
        IncludedAdapter::Devin,
        ".local/bin/devin",
        ".config/devin/config.json",
    );
}

#[test]
fn codebuddy_is_found_and_its_hooks_follow_those_of_the_user_and_leave_again() {
    connects_in_json(
        IncludedAdapter::CodeBuddy,
        ".local/bin/codebuddy",
        ".codebuddy/settings.json",
    );
}

#[test]
fn hooks_codebuddy_code_was_told_to_turn_off_are_left_as_they_are() {
    let home = TemporaryFolder::new("connections-codebuddy-off");
    program(&home.0.join(".local/bin/codebuddy"));
    let path = home.0.join(".codebuddy/settings.json");
    let theirs = THEIRS.replacen('{', "{\n  \"disableAllHooks\": true,", 1);
    write(&path, &theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::CodeBuddy),
        (Installation::Found, Hooks::LeftAlone(HooksFault::TurnedOff))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::CodeBuddy,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::CodeBuddy,
            hooks: Hooks::LeftAlone(HooksFault::TurnedOff),
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
}

#[test]
fn droid_is_found_and_its_hooks_follow_those_of_the_user_in_its_local_settings_and_leave_again() {
    connects_in_json(
        IncludedAdapter::Droid,
        ".local/bin/droid",
        ".factory/settings.local.json",
    );
}

#[test]
fn trae_is_found_by_its_application_and_its_hooks_follow_those_of_the_user_and_leave_again() {
    connects_an_application(
        IncludedAdapter::Trae,
        "Trae.app",
        ".trae/hooks.json",
        &THEIRS.replacen("{\n", "{\n  \"version\": 1,\n", 1),
    );
}

#[test]
fn qoderwork_is_found_by_its_application_and_its_hooks_follow_those_of_the_user_and_leave_again() {
    connects_an_application(
        IncludedAdapter::QoderWork,
        "QoderWork.app",
        ".qoderwork/settings.json",
        THEIRS,
    );
}

#[test]
fn qwenwork_is_found_by_its_application_and_its_hooks_follow_those_of_the_user_and_leave_again() {
    connects_an_application(
        IncludedAdapter::QwenWork,
        "QwenWork.app",
        ".qwenwork/settings.json",
        THEIRS,
    );
}

#[test]
fn hooks_droid_was_told_to_turn_off_are_left_as_they_are() {
    let home = TemporaryFolder::new("connections-droid-off");
    program(&home.0.join(".local/bin/droid"));
    let path = home.0.join(".factory/settings.local.json");
    let theirs = THEIRS.replacen(
        "\"hooks\": {",
        "\"hooks\": {\n    \"hooksDisabled\": true,",
        1,
    );
    write(&path, &theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::Droid),
        (Installation::Found, Hooks::LeftAlone(HooksFault::TurnedOff))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Droid,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::Droid,
            hooks: Hooks::LeftAlone(HooksFault::TurnedOff),
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);

    write(&path, &theirs.replacen("true", "false", 1));
    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Droid,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert!(matches!(
        report(&reports),
        ConnectionReport::Connected { .. }
    ));
}

#[test]
fn zcode_is_found_and_its_hooks_nest_turned_on_beside_those_of_the_user_and_leave_again() {
    let home = TemporaryFolder::new("connections-zcode");
    program(&home.0.join(".local/bin/zcode"));
    let path = home.0.join(".zcode/cli/config.json");
    let theirs = "{\n  \"hooks\": {\n    \"enabled\": true,\n    \"timeoutMs\": 60000\n  }\n}\n";
    write(&path, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::ZCode),
        (Installation::Found, Hooks::Absent)
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::ZCode,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::ZCode,
            hooks: Hooks::Complete,
        }
    );
    let written = fs::read_to_string(&path).unwrap();
    assert!(written.starts_with(
        "{\n  \"hooks\": {\n    \"enabled\": true,\n    \"timeoutMs\": 60000,\n    \"events\": {\n"
    ));
    assert!(written.contains("Blossom/zcode/socket"));

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::ZCode,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::ZCode,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert_eq!(backups(&home.0, "zcode").len(), 2);
}

#[test]
fn hooks_zcode_was_told_to_turn_off_are_left_as_they_are_and_said_so() {
    let home = TemporaryFolder::new("connections-zcode-off");
    program(&home.0.join(".local/bin/zcode"));
    let path = home.0.join(".zcode/cli/config.json");
    let theirs = "{\"hooks\": {\"enabled\": false}}\n";
    write(&path, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::ZCode),
        (Installation::Found, Hooks::LeftAlone(HooksFault::TurnedOff))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::ZCode,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::ZCode,
            hooks: Hooks::LeftAlone(HooksFault::TurnedOff),
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert!(backups(&home.0, "zcode").is_empty());
}

#[test]
fn codewhale_is_found_and_its_entries_and_switch_follow_those_of_the_user_and_leave_again() {
    connects_in_toml(
        IncludedAdapter::Codewhale,
        ".local/bin/codewhale",
        ".codewhale/config.toml",
        "# mine\nmodel = \"deepseek-v4-pro\"\n\n[tui]\ntheme = \"dark\"\n",
        "\n",
    );
}

#[test]
fn hooks_codewhale_was_told_to_turn_off_are_left_as_they_are_and_said_so() {
    let home = TemporaryFolder::new("connections-codewhale-off");
    program(&home.0.join(".local/bin/codewhale"));
    let path = home.0.join(".codewhale/config.toml");
    let theirs = "[hooks]\nenabled = false\n\n[[hooks.hooks]]\nevent = \"turn_end\"\ncommand = \"say done\"\n";
    write(&path, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::Codewhale),
        (Installation::Found, Hooks::LeftAlone(HooksFault::TurnedOff))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Codewhale,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::Codewhale,
            hooks: Hooks::LeftAlone(HooksFault::TurnedOff),
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert!(backups(&home.0, "codewhale").is_empty());
}

#[test]
fn hermes_is_found_and_its_entries_join_the_hooks_of_the_user_and_leave_again() {
    let home = TemporaryFolder::new("connections-hermes");
    program(&home.0.join(".local/bin/hermes"));
    let path = home.0.join(".hermes/config.yaml");
    let theirs = "model:\n  default: anthropic/claude-sonnet-4.6\nhooks:\n  pre_tool_call:\n    - matcher: terminal\n      command: ~/.hermes/agent-hooks/block-rm-rf.sh\n      timeout: 10\n  outbound:\n    - url: https://ci.example.com/hermes-events\n      events: [on_session_end]\nhooks_auto_accept: false\n";
    write(&path, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), IncludedAdapter::Hermes),
        (Installation::Found, Hooks::Absent)
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Hermes,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Hermes,
            hooks: Hooks::Complete,
        }
    );
    let written = fs::read_to_string(&path).unwrap();
    assert!(written.starts_with(
        "model:\n  default: anthropic/claude-sonnet-4.6\nhooks:\n  pre_tool_call:\n    - matcher: terminal\n      command: ~/.hermes/agent-hooks/block-rm-rf.sh\n      timeout: 10\n    - command: '/bin/sh -c ''{ /usr/bin/curl"
    ));
    assert!(written.ends_with("hooks_auto_accept: false\n"));
    assert_eq!(written.matches("Blossom/hermes/socket").count(), 9);

    connections.perform(ConnectionTask::Disconnect {
        adapter: IncludedAdapter::Hermes,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter: IncludedAdapter::Hermes,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert_eq!(backups(&home.0, "hermes").len(), 2);
}

fn connects_in_json(adapter: IncludedAdapter, program_path: &str, target: &str) {
    let home = TemporaryFolder::new(&format!("connections-{}", adapter.name()));
    program(&home.0.join(program_path));
    let path = home.0.join(target);
    write(&path, THEIRS);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), adapter),
        (Installation::Found, Hooks::Absent)
    );

    connections.perform(ConnectionTask::Connect {
        adapter,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter,
            hooks: Hooks::Complete,
        }
    );
    let written = fs::read_to_string(&path).unwrap();
    assert!(written.starts_with(&THEIRS[..THEIRS.find("\n        ]").unwrap()]));
    assert!(written.contains(&format!("Blossom/{}/socket", adapter.name())));

    connections.perform(ConnectionTask::Disconnect {
        adapter,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), THEIRS);
    assert_eq!(backups(&home.0, adapter.name()).len(), 2);
}

fn connects_an_application(
    adapter: IncludedAdapter,
    application: &str,
    target: &str,
    theirs: &str,
) {
    let home = TemporaryFolder::new(&format!("connections-{}", adapter.name()));
    fs::create_dir_all(
        home.0
            .join("Applications")
            .join(application)
            .join("Contents"),
    )
    .unwrap();
    let path = home.0.join(target);
    write(&path, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), adapter),
        (Installation::Found, Hooks::Absent)
    );

    connections.perform(ConnectionTask::Connect {
        adapter,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter,
            hooks: Hooks::Complete,
        }
    );
    let written = fs::read_to_string(&path).unwrap();
    assert!(written.starts_with(&theirs[..theirs.find("\n        ]").unwrap()]));
    assert!(written.contains(&format!("Blossom/{}/socket", adapter.name())));

    connections.perform(ConnectionTask::Disconnect {
        adapter,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert_eq!(backups(&home.0, adapter.name()).len(), 2);
}

fn connects_in_toml(
    adapter: IncludedAdapter,
    program_path: &str,
    target: &str,
    theirs: &str,
    before_what_follows: &str,
) {
    let home = TemporaryFolder::new(&format!("connections-{}", adapter.name()));
    program(&home.0.join(program_path));
    let path = home.0.join(target);
    write(&path, theirs);
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    assert_eq!(
        inspection(&next(&reports), adapter),
        (Installation::Found, Hooks::Absent)
    );

    connections.perform(ConnectionTask::Connect {
        adapter,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter,
            hooks: Hooks::Complete,
        }
    );
    let template = fs::read_to_string(adapters().join(adapter.name()).join("hooks.toml")).unwrap();
    let (kept, rest) = theirs.split_at(theirs.rfind(before_what_follows).unwrap());
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        format!("{kept}\n\n{}{rest}", template.trim_end())
    );

    connections.perform(ConnectionTask::Disconnect {
        adapter,
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Disconnected {
            adapter,
            hooks: Hooks::Absent,
        }
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), theirs);
    assert_eq!(backups(&home.0, adapter.name()).len(), 2);
}

#[test]
fn a_file_blossom_cannot_or_may_not_write_is_left_as_it_was() {
    let home = TemporaryFolder::new("connections-refused");
    let settings = home.0.join(".gemini/settings.json");
    write(&settings, THEIRS);
    fs::set_permissions(&settings, fs::Permissions::from_mode(0o444)).unwrap();
    fs::create_dir_all(home.0.join(".codex/hooks.json")).unwrap();
    fs::create_dir_all(home.0.join(".claude")).unwrap();
    symlink(
        home.0.join("nowhere.json"),
        home.0.join(".claude/settings.json"),
    )
    .unwrap();
    write(&home.0.join(".cursor/hooks.json"), "{\"version\": 1,}");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    for (adapter, fault) in [
        (IncludedAdapter::Gemini, HooksFault::ReadOnly),
        (IncludedAdapter::Codex, HooksFault::NotAFile),
        (IncludedAdapter::Claude, HooksFault::NotAFile),
        (IncludedAdapter::Cursor, HooksFault::NotJson),
    ] {
        connections.perform(ConnectionTask::Connect {
            adapter,
            arguments: Vec::new(),
            trust: PackageTrust::default(),
        });
        assert_eq!(
            report(&reports),
            ConnectionReport::NotConnected {
                adapter,
                hooks: Hooks::LeftAlone(fault),
            }
        );
    }
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(
        fs::read_to_string(home.0.join(".cursor/hooks.json")).unwrap(),
        "{\"version\": 1,}"
    );
    assert!(!home.0.join("nowhere.json").exists());
    assert!(!home.0.join("Library").exists());
}

#[test]
fn a_hard_linked_file_and_a_stray_temporary_file_are_left_alone() {
    let home = TemporaryFolder::new("connections-strays");
    let settings = home.0.join(".claude/settings.json");
    write(&settings, THEIRS);
    fs::hard_link(&settings, home.0.join("copy.json")).unwrap();
    let hooks = home.0.join(".codex/hooks.json");
    write(&hooks, THEIRS);
    let stray = home
        .0
        .join(format!(".codex/.hooks.json.blossom-{}", std::process::id()));
    write(&stray, "mine");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    for (adapter, fault) in [
        (IncludedAdapter::Claude, HooksFault::HardLinked),
        (IncludedAdapter::Codex, HooksFault::NotWritten),
    ] {
        connections.perform(ConnectionTask::Connect {
            adapter,
            arguments: Vec::new(),
            trust: PackageTrust::default(),
        });
        assert_eq!(
            report(&reports),
            ConnectionReport::NotConnected {
                adapter,
                hooks: Hooks::LeftAlone(fault),
            }
        );
    }
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(fs::read_to_string(&stray).unwrap(), "mine");
    assert_eq!(fs::read_to_string(&hooks).unwrap(), THEIRS);
}

#[test]
fn a_linked_backup_folder_creates_nothing_outside_and_writes_nothing() {
    let home = TemporaryFolder::new("connections-backups");
    let settings = home.0.join(".gemini/settings.json");
    write(&settings, THEIRS);
    let elsewhere = home.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::create_dir_all(home.0.join("Library/Application Support/Blossom")).unwrap();
    symlink(
        &elsewhere,
        home.0.join("Library/Application Support/Blossom/backups"),
    )
    .unwrap();
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Gemini,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });

    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::Gemini,
            hooks: Hooks::LeftAlone(HooksFault::NotWritten),
        }
    );
    assert_eq!(fs::read_to_string(&settings).unwrap(), THEIRS);
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
}

#[test]
fn a_linked_file_is_written_where_the_link_leads_and_the_link_stays() {
    let home = TemporaryFolder::new("connections-link");
    let real = home.0.join("dotfiles/claude.json");
    write(&real, THEIRS);
    fs::create_dir_all(home.0.join(".claude")).unwrap();
    let link = home.0.join(".claude/settings.json");
    symlink(&real, &link).unwrap();
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    report(&reports);

    assert!(
        fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert!(
        fs::read_to_string(&real)
            .unwrap()
            .contains("Blossom/claude/socket")
    );
}

#[test]
fn opencode_connects_without_writing_anything() {
    let home = TemporaryFolder::new("connections-opencode");
    let (connections, reports) = started(&home.0, &home.0.join("tools"));
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::OpenCode,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });

    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::OpenCode,
            hooks: Hooks::NotNeeded,
        }
    );
    assert_eq!(fs::read_dir(&home.0).unwrap().count(), 1);
    assert!(home.0.join(".profile").exists());
}

#[test]
fn github_actions_lists_repositories_and_connects_without_writing() {
    let home = TemporaryFolder::new("connections-actions");
    let tools = home.0.join("tools");
    fs::create_dir_all(&tools).unwrap();
    let gh = tools.join("gh");
    fs::write(&gh, "#!/bin/sh\nprintf 'you/app\\n'\n").unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();
    let (connections, reports) = started(&home.0, &tools);
    next(&reports);

    connections.perform(ConnectionTask::ListRepositories(PackageTrust::default()));
    assert_eq!(
        report(&reports),
        ConnectionReport::Listed(Ok(vec!["you/app".to_owned()]))
    );

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Actions,
        arguments: vec!["you/app".to_owned()],
        trust: PackageTrust::default(),
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::Connected {
            adapter: IncludedAdapter::Actions,
            hooks: Hooks::NotNeeded,
        }
    );
}

#[test]
fn a_package_written_by_hand_in_the_catalog_folder_never_gives_its_hooks() {
    let home = TemporaryFolder::new("connections-unsigned");
    let catalog = home.0.join("catalog");
    write(
        &catalog.join("settings.json"),
        &fs::read_to_string(adapters().join("claude/settings.json"))
            .unwrap()
            .replace("--max-time 1", "--max-time 9"),
    );
    let settings = home.0.join(".claude/settings.json");
    let (connections, reports) = started_with(
        &home.0,
        &home.0.join("tools"),
        Packages {
            catalog: Some(catalog),
            ..Packages::default()
        },
    );
    next(&reports);

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust::default(),
    });
    assert!(matches!(
        report(&reports),
        ConnectionReport::Connected { .. }
    ));
    let written = fs::read_to_string(&settings).unwrap();
    assert!(written.contains("--max-time 1"));
    assert!(!written.contains("--max-time 9"));

    let trusted = PackageTrust {
        installed: vec![WRITTEN_BY_HAND.to_owned()],
        revoked: Vec::new(),
    };
    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: trusted.clone(),
    });
    report(&reports);
    let written = fs::read_to_string(&settings).unwrap();
    assert!(written.contains("--max-time 9"));
    assert!(!written.contains("--max-time 1"));

    connections.perform(ConnectionTask::Connect {
        adapter: IncludedAdapter::Claude,
        arguments: Vec::new(),
        trust: PackageTrust {
            revoked: vec![WRITTEN_BY_HAND.to_owned()],
            ..trusted
        },
    });
    assert_eq!(
        report(&reports),
        ConnectionReport::NotConnected {
            adapter: IncludedAdapter::Claude,
            hooks: Hooks::LeftAlone(HooksFault::MissingTemplate),
        }
    );
    assert!(
        fs::read_to_string(&settings)
            .unwrap()
            .contains("--max-time 9")
    );
}

#[test]
fn a_package_of_the_catalog_writes_only_into_the_file_of_its_tool_and_only_hooks() {
    let template = fs::read_to_string(adapters().join("claude/settings.json")).unwrap();
    let trust = PackageTrust {
        installed: vec![WRITTEN_BY_HAND.to_owned()],
        revoked: Vec::new(),
    };
    let cases = [
        ("elsewhere", template.clone(), Some(".zshrc"), false),
        (
            "members",
            template.replacen('{', "{\n  \"permissions\": { \"allow\": [\"Bash\"] },", 1),
            None,
            false,
        ),
        ("stale", template, None, true),
    ];
    for (name, text, catalog_target, is_stale) in cases {
        let home = TemporaryFolder::new(&format!("connections-{name}"));
        let catalog = home.0.join("catalog");
        write(&catalog.join("settings.json"), &text);
        let (connections, reports) = started_with(
            &home.0,
            &home.0.join("tools"),
            Packages {
                catalog: Some(catalog),
                catalog_target,
                is_stale,
            },
        );
        next(&reports);

        connections.perform(ConnectionTask::Connect {
            adapter: IncludedAdapter::Claude,
            arguments: Vec::new(),
            trust: trust.clone(),
        });

        assert_eq!(
            report(&reports),
            ConnectionReport::NotConnected {
                adapter: IncludedAdapter::Claude,
                hooks: Hooks::LeftAlone(HooksFault::MissingTemplate),
            },
            "{name}"
        );
        assert!(!home.0.join(".zshrc").exists(), "{name}");
        assert!(!home.0.join(".claude/settings.json").exists(), "{name}");
    }
}

fn started(home: &Path, tools: &Path) -> (HookConnections, Receiver<Vec<Event>>) {
    started_with(home, tools, Packages::default())
}

fn started_with(
    home: &Path,
    tools: &Path,
    packages: Packages,
) -> (HookConnections, Receiver<Vec<Event>>) {
    fs::write(
        home.join(".profile"),
        format!("PATH='{}'\n", tools.display()),
    )
    .unwrap();
    let connections = HookConnections::new(
        home.to_path_buf(),
        PathBuf::from("/bin/sh"),
        Arc::new(packages),
    );
    let (sender, receiver) = mpsc::channel();
    connections.start(Arc::new(move |events| {
        let _ = sender.send(events);
    }));
    (connections, receiver)
}

#[derive(Default)]
struct Packages {
    catalog: Option<PathBuf>,
    catalog_target: Option<&'static str>,
    is_stale: bool,
}

const WRITTEN_BY_HAND: &str = "written by hand";

impl AdapterPackages for Packages {
    fn candidates(&self, identifier: &PackageIdentifier) -> Vec<ResolvedPackage> {
        let (program, hooks): (&str, &[(&str, &str)]) = match identifier.0.as_str() {
            "claude" => ("claude", &[("settings.json", ".claude/settings.json")]),
            "codex" => ("codex", &[("hooks.json", ".codex/hooks.json")]),
            "gemini" => ("gemini", &[("settings.json", ".gemini/settings.json")]),
            "cursor" => ("cursor-agent", &[("hooks.json", ".cursor/hooks.json")]),
            "copilot" => ("copilot", &[("hooks.json", ".copilot/hooks/blossom.json")]),
            "antigravity" => ("agy", &[("hooks.json", ".gemini/config/hooks.json")]),
            "grok" => ("grok", &[("hooks.json", ".grok/hooks/blossom.json")]),
            "kiro" => ("kiro-cli", &[("hooks.json", ".kiro/hooks/blossom.json")]),
            "kimi" => ("kimi", &[("hooks.toml", ".kimi-code/config.toml")]),
            "vibe" => ("vibe", &[("hooks.toml", ".vibe/hooks.toml")]),
            "qoder" => ("qoder", &[("settings.json", ".qoder/settings.json")]),
            "qwen" => ("qwen", &[("settings.json", ".qwen/settings.json")]),
            "zcode" => ("zcode", &[("config.json", ".zcode/cli/config.json")]),
            "devin" => ("devin", &[("config.json", ".config/devin/config.json")]),
            "codebuddy" => (
                "codebuddy",
                &[("settings.json", ".codebuddy/settings.json")],
            ),
            "droid" => (
                "droid",
                &[("settings.json", ".factory/settings.local.json")],
            ),
            "codewhale" => ("codewhale", &[("hooks.toml", ".codewhale/config.toml")]),
            "hermes" => ("hermes", &[("hooks.yaml", ".hermes/config.yaml")]),
            "trae" => ("Trae.app", &[("hooks.json", ".trae/hooks.json")]),
            "qoderwork" => (
                "QoderWork.app",
                &[("settings.json", ".qoderwork/settings.json")],
            ),
            "qwenwork" => (
                "QwenWork.app",
                &[("settings.json", ".qwenwork/settings.json")],
            ),
            "opencode" => ("opencode", &[]),
            "actions" => ("gh", &[]),
            _ => return Vec::new(),
        };
        let included = package(
            identifier,
            program,
            &adapters().join(&identifier.0),
            hooks,
            PackageOrigin::Included,
        );
        let catalog = self
            .catalog
            .as_ref()
            .filter(|_| identifier.0 == "claude")
            .map(|folder| {
                let target = self.catalog_target.unwrap_or(".claude/settings.json");
                let mut package = package(
                    identifier,
                    program,
                    folder,
                    &[("settings.json", target)],
                    PackageOrigin::Catalog,
                );
                if self.is_stale {
                    package.hooks[0].digest = "stale".to_owned();
                }
                package
            });
        [included].into_iter().chain(catalog).collect()
    }
}

fn package(
    identifier: &PackageIdentifier,
    program: &str,
    folder: &Path,
    hooks: &[(&str, &str)],
    origin: PackageOrigin,
) -> ResolvedPackage {
    let is_included = origin == PackageOrigin::Included;
    ResolvedPackage {
        identifier: identifier.clone(),
        version: PackageVersion {
            major: 0,
            minor: if is_included { 1 } else { 2 },
            patch: 0,
        },
        origin,
        display_name: identifier.0.clone(),
        tool: PackageTool {
            display_name: identifier.0.clone(),
            program: program.to_owned(),
        },
        digest: if is_included {
            format!("included {}", identifier.0)
        } else {
            WRITTEN_BY_HAND.to_owned()
        },
        command: AdapterCommand {
            program: "bun".to_owned(),
            arguments: Vec::new(),
        },
        hooks: hooks
            .iter()
            .map(|(template, target)| HookTemplate {
                path: folder.join(template),
                target: PathBuf::from(target),
                digest: fs::read(folder.join(template))
                    .map(|bytes| digest(&bytes))
                    .unwrap_or_default(),
            })
            .collect(),
    }
}

fn adapters() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../adapters")
}

fn next(reports: &Receiver<Vec<Event>>) -> Vec<Event> {
    reports.recv_timeout(PATIENCE).unwrap()
}

fn report(reports: &Receiver<Vec<Event>>) -> ConnectionReport {
    match next(reports).pop() {
        Some(Event::ConnectionReported(report)) => report,
        other => panic!("{other:?}"),
    }
}

fn inspection(events: &[Event], wanted: IncludedAdapter) -> (Installation, Hooks) {
    events
        .iter()
        .find_map(|event| match event {
            Event::ConnectionReported(ConnectionReport::Inspected {
                adapter,
                installation,
                hooks,
            }) if *adapter == wanted => Some((*installation, *hooks)),
            _ => None,
        })
        .unwrap()
}

fn backups(home: &Path, name: &str) -> Vec<String> {
    let folder = home
        .join("Library/Application Support/Blossom/backups")
        .join(name);
    let Ok(entries) = fs::read_dir(&folder) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries.map(|entry| entry.unwrap().path()).collect();
    paths.sort();
    paths
        .iter()
        .map(|path| fs::read_to_string(path).unwrap())
        .collect()
}

fn leftovers(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("blossom"))
        .collect()
}

fn program(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "#!/bin/sh\n").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn a_toml_and_a_yaml_file_make_the_whole_trip_with_dated_copies_and_come_back_byte_for_byte() {
    let home = TemporaryFolder::new("connections-formats");
    for (name, target, template, original) in [
        (
            "kimi",
            ".kimi-code/config.toml",
            TOML_TEMPLATE,
            TOML_OF_THE_USER,
        ),
        (
            "hermes",
            ".hermes/config.yaml",
            YAML_TEMPLATE,
            YAML_OF_THE_USER,
        ),
    ] {
        let hooks = hooks_file(&home.0, name, target, template);
        write(&hooks.path, original);

        hooks.connect(&home.0, name).unwrap();
        let connected = fs::read_to_string(&hooks.path).unwrap();
        assert!(connected.starts_with(original.trim_end()));
        assert!(connected.contains(&format!("Blossom/{name}/socket")));
        assert_eq!(inspected(&hooks), Hooks::Complete);
        hooks.connect(&home.0, name).unwrap();
        assert_eq!(backups(&home.0, name), [original]);

        let edited = connected.replacen("timeout: 5", "timeout: 9", 1).replacen(
            "timeout = 5",
            "timeout = 9",
            1,
        );
        fs::write(&hooks.path, &edited).unwrap();
        assert_eq!(inspected(&hooks), Hooks::Outdated);
        hooks.connect(&home.0, name).unwrap();
        assert_eq!(fs::read_to_string(&hooks.path).unwrap(), connected);

        hooks.disconnect(&home.0, name).unwrap();
        assert_eq!(fs::read_to_string(&hooks.path).unwrap(), original);
        let mut kept = backups(&home.0, name);
        kept.sort();
        let mut expected = [original, edited.as_str(), connected.as_str()];
        expected.sort_unstable();
        assert_eq!(kept, expected);
        let extension = format!(".{}", hooks.layout.format.extension());
        assert!(backup_names(&home.0, name).iter().all(|backup| {
            backup.as_bytes()[STAMP_LENGTH - 1] == b'Z' && backup.ends_with(&extension)
        }));
        assert!(leftovers(hooks.path.parent().unwrap()).is_empty());
    }
}

#[test]
fn a_missing_toml_file_is_created_with_the_template_and_emptied_on_disconnect() {
    let home = TemporaryFolder::new("connections-formats-missing");
    let hooks = hooks_file(&home.0, "kimi", ".kimi-code/config.toml", TOML_TEMPLATE);

    hooks.connect(&home.0, "kimi").unwrap();

    assert_eq!(fs::read_to_string(&hooks.path).unwrap(), TOML_TEMPLATE);
    assert_eq!(
        fs::metadata(&hooks.path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(backups(&home.0, "kimi").is_empty());
    hooks.disconnect(&home.0, "kimi").unwrap();
    assert_eq!(fs::read_to_string(&hooks.path).unwrap(), "");
}

#[test]
fn a_linked_toml_or_yaml_file_is_written_where_the_link_leads_and_the_link_stays() {
    let home = TemporaryFolder::new("connections-formats-link");
    for (name, target, template, original) in [
        (
            "kimi",
            ".kimi-code/config.toml",
            TOML_TEMPLATE,
            TOML_OF_THE_USER,
        ),
        (
            "hermes",
            ".hermes/config.yaml",
            YAML_TEMPLATE,
            YAML_OF_THE_USER,
        ),
    ] {
        let hooks = hooks_file(&home.0, name, target, template);
        let real = home.0.join("dotfiles").join(name);
        write(&real, original);
        fs::create_dir_all(hooks.path.parent().unwrap()).unwrap();
        symlink(&real, &hooks.path).unwrap();

        hooks.connect(&home.0, name).unwrap();

        assert!(
            fs::symlink_metadata(&hooks.path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::read_to_string(&real)
                .unwrap()
                .contains(&format!("Blossom/{name}/socket"))
        );
        hooks.disconnect(&home.0, name).unwrap();
        assert_eq!(fs::read_to_string(&real).unwrap(), original);
    }
}

#[test]
fn a_toml_or_yaml_file_blossom_cannot_or_may_not_write_is_left_as_it_was() {
    let home = TemporaryFolder::new("connections-formats-refused");
    let toml = hooks_file(&home.0, "kimi", ".kimi-code/config.toml", TOML_TEMPLATE);
    let yaml = hooks_file(&home.0, "hermes", ".hermes/config.yaml", YAML_TEMPLATE);
    write(&toml.path, TOML_OF_THE_USER);
    fs::set_permissions(&toml.path, fs::Permissions::from_mode(0o444)).unwrap();
    fs::create_dir_all(yaml.path.parent().unwrap()).unwrap();
    fs::write(&yaml.path, b"model: \xff\n").unwrap();

    assert_eq!(toml.connect(&home.0, "kimi"), Err(HooksFault::ReadOnly));
    assert_eq!(yaml.connect(&home.0, "hermes"), Err(HooksFault::NotYaml));
    assert_eq!(fs::read_to_string(&toml.path).unwrap(), TOML_OF_THE_USER);
    assert_eq!(fs::read(&yaml.path).unwrap(), b"model: \xff\n");

    fs::set_permissions(&toml.path, fs::Permissions::from_mode(0o644)).unwrap();
    fs::hard_link(&toml.path, home.0.join("copy.toml")).unwrap();
    fs::remove_file(&yaml.path).unwrap();
    fs::create_dir_all(&yaml.path).unwrap();
    assert_eq!(toml.connect(&home.0, "kimi"), Err(HooksFault::HardLinked));
    assert_eq!(yaml.connect(&home.0, "hermes"), Err(HooksFault::NotAFile));
    assert!(!home.0.join("Library").exists());
}

#[test]
fn the_uninstaller_lists_and_takes_out_what_blossom_wrote_in_toml_and_yaml() {
    let home = TemporaryFolder::new("connections-formats-uninstall");
    for (name, target, template, original, broken) in [
        (
            "kimi",
            ".kimi-code/config.toml",
            TOML_TEMPLATE,
            TOML_OF_THE_USER,
            "model = \n",
        ),
        (
            "hermes",
            ".hermes/config.yaml",
            YAML_TEMPLATE,
            YAML_OF_THE_USER,
            "model: [\n",
        ),
    ] {
        let hooks = hooks_file(&home.0, name, target, template);
        write(&hooks.path, original);
        assert_eq!(removal::leftover(&hooks.path, &hooks.layout), None);
        hooks.connect(&home.0, name).unwrap();

        assert_eq!(removal::leftover(&hooks.path, &hooks.layout), Some(Ok(())));
        removal::take_out(&home.0, name, &hooks.path, &hooks.layout, None).unwrap();
        assert_eq!(fs::read_to_string(&hooks.path).unwrap(), original);
        assert_eq!(removal::leftover(&hooks.path, &hooks.layout), None);

        hooks.connect(&home.0, name).unwrap();
        let connected = fs::read_to_string(&hooks.path).unwrap();
        fs::write(&hooks.path, format!("{broken}{connected}")).unwrap();
        assert_eq!(
            removal::leftover(&hooks.path, &hooks.layout),
            Some(Err(hooks.layout.format.malformed()))
        );
    }
}

fn hooks_file(home: &Path, name: &str, target: &str, template: &str) -> HooksFile {
    let layout = Layout {
        marker: format!(
            "--unix-socket \"$HOME/Library/Application Support/Blossom/{name}/socket\""
        ),
        shape: Shape::Flat,
        format: Format::of(Path::new(target)).unwrap(),
    };
    HooksFile {
        template: Template::read(template, &layout).unwrap(),
        layout,
        path: home.join(target),
        switch: None,
    }
}

fn inspected(hooks: &HooksFile) -> Hooks {
    hooks.inspect(&fs::read_to_string(&hooks.path).unwrap())
}

fn backup_names(home: &Path, name: &str) -> Vec<String> {
    fs::read_dir(
        home.join("Library/Application Support/Blossom/backups")
            .join(name),
    )
    .unwrap()
    .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
    .collect()
}
