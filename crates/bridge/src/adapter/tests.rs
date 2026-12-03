use std::fs;

use super::AdapterActivity;
use crate::core::Core;
use crate::fixture::{Snapshots, TemporaryFolder};

const APPLICATION_VARIABLE: &str = "BLOSSOM_APPLICATION";
const INCLUDED: [(&str, &str); 23] = [
    ("actions", "GitHub Actions"),
    ("antigravity", "Antigravity CLI"),
    ("claude", "Claude Code"),
    ("codebuddy", "CodeBuddy Code"),
    ("codewhale", "Codewhale"),
    ("codex", "Codex"),
    ("copilot", "Copilot CLI"),
    ("cursor", "Cursor CLI"),
    ("devin", "Devin CLI"),
    ("droid", "Droid"),
    ("gemini", "Gemini CLI"),
    ("grok", "Grok Build"),
    ("hermes", "Hermes Agent"),
    ("kimi", "Kimi Code"),
    ("kiro", "Kiro CLI"),
    ("opencode", "OpenCode"),
    ("qoder", "Qoder CLI"),
    ("qoderwork", "QoderWork"),
    ("qwen", "Qwen Code"),
    ("qwenwork", "QwenWork"),
    ("trae", "Trae"),
    ("vibe", "Mistral Vibe"),
    ("zcode", "ZCode"),
];

#[test]
#[ignore = "it needs a built Blossom.app in BLOSSOM_APPLICATION and a temporary HOME"]
fn a_built_app_starts_every_adapter_it_includes_with_its_own_runtime() {
    let application = std::env::var(APPLICATION_VARIABLE)
        .expect("BLOSSOM_APPLICATION names the Blossom.app to start the adapters of");
    let folder = TemporaryFolder::new("included");
    let configuration = folder.0.join("configuration.json");
    let entries: Vec<String> = INCLUDED
        .iter()
        .map(|(identifier, _)| format!(r#"{{ "package": "{identifier}" }}"#))
        .collect();
    fs::write(
        &configuration,
        format!(r#"{{ "adapters": [{}] }}"#, entries.join(", ")),
    )
    .unwrap();

    let core = Core::start(
        configuration.display().to_string(),
        application.clone(),
        application,
    )
    .unwrap();
    let snapshots = Snapshots::of(&core);
    let started = snapshots.until(|snapshot| {
        snapshot
            .adapters
            .iter()
            .all(|adapter| !matches!(adapter.activity, AdapterActivity::Starting))
    });
    core.shut_down();

    let names: Vec<&str> = started
        .adapters
        .iter()
        .map(|adapter| adapter.name.as_str())
        .collect();
    let expected: Vec<&str> = INCLUDED.iter().map(|(_, name)| *name).collect();
    assert_eq!(names, expected);
    assert!(
        started
            .adapters
            .iter()
            .all(|adapter| matches!(adapter.activity, AdapterActivity::Idle)),
        "every included adapter introduced itself and kept running"
    );
}
