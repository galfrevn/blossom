use std::path::Path;

use blossom_application::connection::IncludedAdapter;

use super::SHARED_FOLDER;
use super::hooks::{Format, Layout, Shape};

pub(super) struct Location {
    pub(super) folders: &'static [&'static str],
    pub(super) target: Option<&'static str>,
    pub(super) shape: Shape,
    pub(super) switch: Option<&'static str>,
}

impl Location {
    pub(super) fn of(adapter: IncludedAdapter) -> Self {
        let (folders, target, shape): (&'static [&'static str], _, Shape) = match adapter {
            IncludedAdapter::Claude => (
                &[".claude/local"],
                Some(".claude/settings.json"),
                Shape::Grouped,
            ),
            IncludedAdapter::Codex => (&[], Some(".codex/hooks.json"), Shape::Grouped),
            IncludedAdapter::Gemini => (&[], Some(".gemini/settings.json"), Shape::Grouped),
            IncludedAdapter::Actions => (&[], None, Shape::Grouped),
            IncludedAdapter::Cursor => (&[], Some(".cursor/hooks.json"), Shape::Flat),
            IncludedAdapter::OpenCode => (&[".opencode/bin"], None, Shape::Grouped),
            IncludedAdapter::Copilot => (&[], Some(".copilot/hooks/blossom.json"), Shape::Flat),
            IncludedAdapter::Antigravity => (&[], Some(".gemini/config/hooks.json"), Shape::Named),
            IncludedAdapter::Grok => (
                &[".grok/bin"],
                Some(".grok/hooks/blossom.json"),
                Shape::Grouped,
            ),
            IncludedAdapter::Kiro => (&[], Some(".kiro/hooks/blossom.json"), Shape::Listed),
            IncludedAdapter::Kimi => (
                &[".kimi-code/bin"],
                Some(".kimi-code/config.toml"),
                Shape::Flat,
            ),
            IncludedAdapter::Vibe => (&[], Some(".vibe/hooks.toml"), Shape::Flat),
            IncludedAdapter::Qoder => (&[], Some(".qoder/settings.json"), Shape::Grouped),
            IncludedAdapter::Qwen => (&[], Some(".qwen/settings.json"), Shape::Grouped),
            IncludedAdapter::ZCode => (&[], Some(".zcode/cli/config.json"), Shape::Nested),
            IncludedAdapter::Devin => (&[], Some(".config/devin/config.json"), Shape::Grouped),
            IncludedAdapter::CodeBuddy => (&[], Some(".codebuddy/settings.json"), Shape::Grouped),
            IncludedAdapter::Droid => (&[], Some(".factory/settings.local.json"), Shape::Grouped),
            IncludedAdapter::Codewhale => (&[], Some(".codewhale/config.toml"), Shape::Flat),
            IncludedAdapter::Hermes => (&[], Some(".hermes/config.yaml"), Shape::Flat),
            IncludedAdapter::Trae => (&[], Some(".trae/hooks.json"), Shape::Grouped),
            IncludedAdapter::QoderWork => (&[], Some(".qoderwork/settings.json"), Shape::Grouped),
            IncludedAdapter::QwenWork => (&[], Some(".qwenwork/settings.json"), Shape::Grouped),
        };
        Self {
            folders,
            target,
            shape,
            switch: match adapter {
                IncludedAdapter::Qwen | IncludedAdapter::CodeBuddy => Some("/disableAllHooks"),
                IncludedAdapter::Droid => Some("/hooks/hooksDisabled"),
                _ => None,
            },
        }
    }

    pub(super) fn layout(&self, adapter: IncludedAdapter) -> Option<Layout> {
        Some(Layout {
            marker: format!(
                "--unix-socket \"$HOME/{SHARED_FOLDER}/{}/socket\"",
                adapter.name()
            ),
            shape: self.shape,
            format: Format::of(Path::new(self.target?))?,
        })
    }
}
