// Skills reference:  https://docs.warp.dev/agent-platform/warp-agents/skills
// Global dirs:       ~/.warp/skills/, ~/.agents/skills/ (Universal Agent Skills)
// Project dirs:      .warp/skills/, .agents/skills/ — Warp also READS every
//                    other vendor's skill dir (.claude/skills, .github/skills,
//                    …); those are declared as read-only aliases below.
//
// Rules:             project-level WARP.md (AGENTS.md is honored too).
//                    Personal/global rules live in Warp Drive (account-synced)
//                    — there is no local file to track.
//
// MCP note:          Warp MCP servers are configured in Settings → Agents →
//                    MCP servers and synced to the user's Warp account
//                    (referenced by UUID, e.g. `oz mcp list`). There is NO
//                    local editable MCP config file, so MCP scanning and
//                    cross-agent MCP deploy are unsupported
//                    (`supports_mcp_file() = false`).
//
// Hooks/plugins:     Warp has no Claude-style hook or file-based plugin
//                    system (`HookFormat::None`, empty `plugin_dirs`).
//
// Workflows:         YAML command templates in ~/.warp/workflows/ (global)
//                    and .warp/workflows/ (project).
//                    https://docs.warp.dev/terminal/entry/yaml-workflows

use super::{files_with_ext, AgentAdapter, HookEntry, HookFormat, McpServerEntry, ProjectMarker};
use std::path::PathBuf;

pub struct WarpAdapter {
    home: PathBuf,
}

impl Default for WarpAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl WarpAdapter {
    pub fn new() -> Self {
        Self {
            home: dirs::home_dir().unwrap_or_default(),
        }
    }

    #[cfg(test)]
    pub fn with_home(home: PathBuf) -> Self {
        Self { home }
    }
}

impl AgentAdapter for WarpAdapter {
    fn name(&self) -> &str {
        "warp"
    }

    fn base_dir(&self) -> PathBuf {
        self.home.join(".warp")
    }

    fn detect(&self) -> bool {
        self.base_dir().exists()
    }

    fn skill_dirs(&self) -> Vec<PathBuf> {
        // Warp scans every vendor's global skill dir, but declaring them all
        // here would duplicate each Claude/Cursor/… skill as a warp row.
        // Declare only Warp's own dir plus the cross-vendor Universal path;
        // sibling propagation in service.rs handles the ~/.agents overlap.
        vec![
            self.base_dir().join("skills"),
            self.home.join(".agents").join("skills"),
        ]
    }

    fn project_skill_dirs(&self) -> Vec<String> {
        // `.warp/skills` first: it is Warp's own dir and the canonical write
        // target for HK installs; `.agents/skills` is the shared Universal
        // Agent Skills path Warp also scans.
        vec![".warp/skills".into(), ".agents/skills".into()]
    }

    fn project_skill_read_dirs(&self) -> Vec<String> {
        // Warp reads all supported vendors' project skill dirs.
        // Source: https://docs.warp.dev/agent-platform/warp-agents/skills#project-skills
        vec![
            ".claude/skills".into(),
            ".codex/skills".into(),
            ".cursor/skills".into(),
            ".gemini/skills".into(),
            ".copilot/skills".into(),
            ".github/skills".into(),
            ".opencode/skills".into(),
        ]
    }

    fn mcp_config_path(&self) -> PathBuf {
        // Warp has no local MCP config file (see module header) —
        // `supports_mcp_file() = false` keeps this a dead-code placeholder,
        // never read or written.
        self.base_dir().join("mcp.unused")
    }

    fn supports_mcp_file(&self) -> bool {
        false
    }

    fn read_mcp_servers(&self) -> Vec<McpServerEntry> {
        vec![]
    }

    fn hook_format(&self) -> HookFormat {
        HookFormat::None
    }

    fn hook_config_path(&self) -> PathBuf {
        // Warp has no hook system — `hook_format() = None` makes this a
        // dead-code placeholder, never read or written.
        self.base_dir().join("hooks.unused")
    }

    fn read_hooks(&self) -> Vec<HookEntry> {
        vec![]
    }

    fn translate_hook_event(&self, _event: &str) -> Option<String> {
        // No hook support: force cross-agent hook deploys to fail with a
        // clear "not supported by warp" error instead of writing a dead file.
        None
    }

    fn plugin_dirs(&self) -> Vec<PathBuf> {
        vec![]
    }

    fn global_settings_files(&self) -> Vec<PathBuf> {
        // Most Warp settings are internal/account-synced; keybindings are the
        // documented file-based knob.
        vec![self.base_dir().join("keybindings.yaml")]
    }

    fn global_workflow_files(&self) -> Vec<PathBuf> {
        files_with_ext(&self.base_dir().join("workflows"), "yaml").collect()
    }

    fn project_workflow_patterns(&self) -> Vec<String> {
        vec![".warp/workflows/*.yaml".into()]
    }

    fn project_rules_patterns(&self) -> Vec<String> {
        vec!["WARP.md".into(), "AGENTS.md".into()]
    }

    fn project_rules_target_relpath(&self) -> Option<String> {
        // Two concrete patterns above → the default unique-non-glob pick
        // returns None; WARP.md is the Warp-native write target.
        Some("WARP.md".into())
    }

    fn project_markers(&self) -> Vec<ProjectMarker> {
        vec![ProjectMarker::Dir(".warp"), ProjectMarker::File("WARP.md")]
    }
}

#[cfg(test)]
mod tests {
    use super::super::AgentAdapter;
    use super::*;

    #[test]
    fn detect_requires_base_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let adapter = WarpAdapter::with_home(tmp.path().to_path_buf());
        assert!(!adapter.detect());

        std::fs::create_dir_all(tmp.path().join(".warp")).unwrap();
        assert!(adapter.detect());
    }

    #[test]
    fn read_mcp_servers_returns_empty() {
        // Even with an mcp-looking file in base_dir, Warp has no local MCP
        // config — nothing must be read.
        let tmp = tempfile::tempdir().unwrap();
        let warp_dir = tmp.path().join(".warp");
        std::fs::create_dir_all(&warp_dir).unwrap();
        std::fs::write(
            warp_dir.join("mcp.json"),
            r#"{"mcpServers":{"github":{"command":"npx"}}}"#,
        )
        .unwrap();

        let adapter = WarpAdapter::with_home(tmp.path().to_path_buf());
        assert!(adapter.read_mcp_servers().is_empty());
        assert!(!adapter.supports_mcp_file());
    }

    #[test]
    fn read_hooks_returns_empty_and_events_untranslatable() {
        let adapter = WarpAdapter::with_home(tempfile::tempdir().unwrap().path().to_path_buf());
        assert!(adapter.read_hooks().is_empty());
        assert_eq!(adapter.hook_format(), HookFormat::None);
        assert_eq!(adapter.translate_hook_event("PreToolUse"), None);
    }

    #[test]
    fn skill_dirs_include_warp_and_universal() {
        let tmp = tempfile::tempdir().unwrap();
        let adapter = WarpAdapter::with_home(tmp.path().to_path_buf());
        let dirs = adapter.skill_dirs();
        assert_eq!(dirs[0], tmp.path().join(".warp/skills"));
        assert_eq!(dirs[1], tmp.path().join(".agents/skills"));
    }

    #[test]
    fn project_rules_target_is_warp_md() {
        let adapter = WarpAdapter::with_home(tempfile::tempdir().unwrap().path().to_path_buf());
        assert_eq!(
            adapter.project_rules_target_relpath().as_deref(),
            Some("WARP.md")
        );
    }

    #[test]
    fn global_workflow_files_reads_yaml_files() {
        let tmp = tempfile::tempdir().unwrap();
        let workflows = tmp.path().join(".warp/workflows");
        std::fs::create_dir_all(&workflows).unwrap();
        std::fs::write(workflows.join("deploy.yaml"), "name: deploy").unwrap();
        std::fs::write(workflows.join("notes.txt"), "skip").unwrap();

        let adapter = WarpAdapter::with_home(tmp.path().to_path_buf());
        let files = adapter.global_workflow_files();
        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with(".warp/workflows/deploy.yaml"));
    }
}
