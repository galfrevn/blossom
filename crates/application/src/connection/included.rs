use blossom_domain::agent::{AgentAppearance, AgentIdentifier, AgentIdentity, Color};
use blossom_domain::logo::Logo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IncludedAdapter {
    Claude,
    Codex,
    Gemini,
    Cursor,
    OpenCode,
    Copilot,
    Antigravity,
    Grok,
    Kiro,
    Kimi,
    Vibe,
    Qoder,
    Qwen,
    ZCode,
    Devin,
    CodeBuddy,
    Droid,
    Codewhale,
    Hermes,
    Trae,
    QoderWork,
    QwenWork,
    Actions,
}

impl IncludedAdapter {
    pub const ALL: [Self; 23] = [
        Self::Claude,
        Self::Codex,
        Self::Gemini,
        Self::Cursor,
        Self::OpenCode,
        Self::Copilot,
        Self::Antigravity,
        Self::Grok,
        Self::Kiro,
        Self::Kimi,
        Self::Vibe,
        Self::Qoder,
        Self::Qwen,
        Self::ZCode,
        Self::Devin,
        Self::CodeBuddy,
        Self::Droid,
        Self::Codewhale,
        Self::Hermes,
        Self::Trae,
        Self::QoderWork,
        Self::QwenWork,
        Self::Actions,
    ];

    pub const AGENTS: [Self; 22] = [
        Self::Claude,
        Self::Codex,
        Self::Gemini,
        Self::Cursor,
        Self::OpenCode,
        Self::Copilot,
        Self::Antigravity,
        Self::Grok,
        Self::Kiro,
        Self::Kimi,
        Self::Vibe,
        Self::Qoder,
        Self::Qwen,
        Self::ZCode,
        Self::Devin,
        Self::CodeBuddy,
        Self::Droid,
        Self::Codewhale,
        Self::Hermes,
        Self::Trae,
        Self::QoderWork,
        Self::QwenWork,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Gemini => "gemini",
            Self::Cursor => "cursor",
            Self::OpenCode => "opencode",
            Self::Copilot => "copilot",
            Self::Antigravity => "antigravity",
            Self::Grok => "grok",
            Self::Kiro => "kiro",
            Self::Kimi => "kimi",
            Self::Vibe => "vibe",
            Self::Qoder => "qoder",
            Self::Qwen => "qwen",
            Self::ZCode => "zcode",
            Self::Devin => "devin",
            Self::CodeBuddy => "codebuddy",
            Self::Droid => "droid",
            Self::Codewhale => "codewhale",
            Self::Hermes => "hermes",
            Self::Trae => "trae",
            Self::QoderWork => "qoderwork",
            Self::QwenWork => "qwenwork",
            Self::Actions => "actions",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|adapter| adapter.name() == name)
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Gemini => "Gemini CLI",
            Self::Cursor => "Cursor",
            Self::OpenCode => "OpenCode",
            Self::Copilot => "Copilot CLI",
            Self::Antigravity => "Antigravity CLI",
            Self::Grok => "Grok Build",
            Self::Kiro => "Kiro CLI",
            Self::Kimi => "Kimi Code",
            Self::Vibe => "Mistral Vibe",
            Self::Qoder => "Qoder CLI",
            Self::Qwen => "Qwen Code",
            Self::ZCode => "ZCode",
            Self::Devin => "Devin CLI",
            Self::CodeBuddy => "CodeBuddy Code",
            Self::Droid => "Droid",
            Self::Codewhale => "Codewhale",
            Self::Hermes => "Hermes Agent",
            Self::Trae => "Trae",
            Self::QoderWork => "QoderWork",
            Self::QwenWork => "QwenWork",
            Self::Actions => "GitHub Actions",
        }
    }

    fn logo_name(self) -> &'static str {
        match self {
            Self::Vibe => "mistral",
            Self::QwenWork => "qwen",
            _ => self.name(),
        }
    }

    pub fn is_an_agent(self) -> bool {
        self != Self::Actions
    }

    pub fn identity(self) -> AgentIdentity {
        let (background, foreground) = match self {
            Self::Claude => (0x00d9_7757, 0x00ff_ffff),
            Self::Codex
            | Self::Cursor
            | Self::OpenCode
            | Self::Copilot
            | Self::Antigravity
            | Self::Grok
            | Self::Kiro
            | Self::Kimi
            | Self::Qoder
            | Self::ZCode
            | Self::Devin
            | Self::Droid
            | Self::Codewhale
            | Self::Hermes
            | Self::QoderWork => (0x00f2_f2f0, 0x0000_0000),
            Self::Vibe => (0x00fa_520f, 0x0000_0000),
            Self::Qwen | Self::QwenWork => (0x0069_50ef, 0x00ff_ffff),
            Self::CodeBuddy => (0x006c_4dff, 0x00ff_ffff),
            Self::Trae => (0x0032_f08c, 0x0000_0000),
            Self::Gemini => (0x008e_75b2, 0x0000_0000),
            Self::Actions => (0x0020_88ff, 0x00ff_ffff),
        };
        AgentIdentity {
            identifier: AgentIdentifier(self.name().to_owned()),
            display_name: self.display_name().to_owned(),
            appearance: AgentAppearance {
                background: color(background),
                foreground: color(foreground),
            },
            logo: Logo::from_catalog(self.logo_name()),
        }
    }
}

fn color(value: u32) -> Color {
    let [_, red, green, blue] = value.to_be_bytes();
    Color { red, green, blue }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_included_adapter_is_found_by_its_name_and_by_no_other() {
        for adapter in IncludedAdapter::ALL {
            assert_eq!(IncludedAdapter::named(adapter.name()), Some(adapter));
        }
        assert_eq!(IncludedAdapter::named("mock"), None);
        assert_eq!(IncludedAdapter::named("Claude"), None);
    }

    #[test]
    fn the_tile_of_an_included_agent_has_the_colors_its_adapter_announces() {
        let claude = IncludedAdapter::Claude.identity();

        assert_eq!(claude.display_name, "Claude Code");
        assert_eq!(
            claude.appearance.background,
            Color::from_hexadecimal("#d97757").unwrap()
        );
        assert_eq!(claude.logo, Some(Logo::Catalog("claude".to_owned())));
    }
}
