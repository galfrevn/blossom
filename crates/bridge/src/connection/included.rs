use blossom_application::connection;

#[derive(uniffi::Enum, Clone, Copy)]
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

impl From<connection::IncludedAdapter> for IncludedAdapter {
    fn from(adapter: connection::IncludedAdapter) -> Self {
        match adapter {
            connection::IncludedAdapter::Claude => Self::Claude,
            connection::IncludedAdapter::Codex => Self::Codex,
            connection::IncludedAdapter::Gemini => Self::Gemini,
            connection::IncludedAdapter::Cursor => Self::Cursor,
            connection::IncludedAdapter::OpenCode => Self::OpenCode,
            connection::IncludedAdapter::Copilot => Self::Copilot,
            connection::IncludedAdapter::Antigravity => Self::Antigravity,
            connection::IncludedAdapter::Grok => Self::Grok,
            connection::IncludedAdapter::Kiro => Self::Kiro,
            connection::IncludedAdapter::Kimi => Self::Kimi,
            connection::IncludedAdapter::Vibe => Self::Vibe,
            connection::IncludedAdapter::Qoder => Self::Qoder,
            connection::IncludedAdapter::Qwen => Self::Qwen,
            connection::IncludedAdapter::ZCode => Self::ZCode,
            connection::IncludedAdapter::Devin => Self::Devin,
            connection::IncludedAdapter::CodeBuddy => Self::CodeBuddy,
            connection::IncludedAdapter::Droid => Self::Droid,
            connection::IncludedAdapter::Codewhale => Self::Codewhale,
            connection::IncludedAdapter::Hermes => Self::Hermes,
            connection::IncludedAdapter::Trae => Self::Trae,
            connection::IncludedAdapter::QoderWork => Self::QoderWork,
            connection::IncludedAdapter::QwenWork => Self::QwenWork,
            connection::IncludedAdapter::Actions => Self::Actions,
        }
    }
}

impl From<IncludedAdapter> for connection::IncludedAdapter {
    fn from(adapter: IncludedAdapter) -> Self {
        match adapter {
            IncludedAdapter::Claude => Self::Claude,
            IncludedAdapter::Codex => Self::Codex,
            IncludedAdapter::Gemini => Self::Gemini,
            IncludedAdapter::Cursor => Self::Cursor,
            IncludedAdapter::OpenCode => Self::OpenCode,
            IncludedAdapter::Copilot => Self::Copilot,
            IncludedAdapter::Antigravity => Self::Antigravity,
            IncludedAdapter::Grok => Self::Grok,
            IncludedAdapter::Kiro => Self::Kiro,
            IncludedAdapter::Kimi => Self::Kimi,
            IncludedAdapter::Vibe => Self::Vibe,
            IncludedAdapter::Qoder => Self::Qoder,
            IncludedAdapter::Qwen => Self::Qwen,
            IncludedAdapter::ZCode => Self::ZCode,
            IncludedAdapter::Devin => Self::Devin,
            IncludedAdapter::CodeBuddy => Self::CodeBuddy,
            IncludedAdapter::Droid => Self::Droid,
            IncludedAdapter::Codewhale => Self::Codewhale,
            IncludedAdapter::Hermes => Self::Hermes,
            IncludedAdapter::Trae => Self::Trae,
            IncludedAdapter::QoderWork => Self::QoderWork,
            IncludedAdapter::QwenWork => Self::QwenWork,
            IncludedAdapter::Actions => Self::Actions,
        }
    }
}
