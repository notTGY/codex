//! Covers role composition and attribution for captured model instructions.

use super::*;
use codex_context_fragments::AnnotatedContent;
use codex_context_fragments::ContextualUserFragment;
use codex_context_fragments::RenderedFragment;
use codex_protocol::models::ContentItem;
use codex_protocol::models::ContentItemMetadata;
use pretty_assertions::assert_eq;

#[test]
fn role_segment_filters_base_and_appends_bundled_guidance() {
    let shared = DEFAULT_MULTI_AGENT_V2_SHARED_USAGE_HINT_TEXT;
    let wait = DEFAULT_MULTI_AGENT_V2_WAIT_AGENT_USAGE_HINT_TEXT;
    let model_override = DEFAULT_MULTI_AGENT_V2_MODEL_OVERRIDE_USAGE_HINT_TEXT;
    let expected_body = format!(
        "Role.\n## Work\nContinue.\n{shared}\n{wait}\n\nThere are 2 available concurrency slots, meaning that up to 2 agents can be active at once, including you.\n\n{model_override}"
    );
    let instructions = MultiAgentRoleInstructions::Composed {
        version: codex_protocol::protocol::MultiAgentVersion::V2,
        base: "Role.\n## Plan tool\nOmit role checklist guidance.\n## Work\nContinue.".to_string(),
        omit_update_plan_instructions: true,
        max_concurrency: 2,
        config_tools_enabled: false,
        wait_agent_enabled: true,
        expose_model_overrides: true,
        direct_execution_tools: true,
    };
    assert_eq!(
        instructions.render_fragment(),
        RenderedFragment::new(
            "developer",
            AnnotatedContent::text(
                format!("<multi_agent_role>{expected_body}</multi_agent_role>"),
                ContentItemKind("multi_agent.role_instructions".to_string()),
                ContentItemMetadata::harness(),
            ),
        ),
    );
}

#[test]
fn strict_orchestrator_role_does_not_advertise_exec() {
    let instructions = MultiAgentRoleInstructions::Composed {
        version: codex_protocol::protocol::MultiAgentVersion::V2,
        base: "Coordinate.".to_string(),
        omit_update_plan_instructions: false,
        max_concurrency: 2,
        config_tools_enabled: false,
        wait_agent_enabled: false,
        expose_model_overrides: false,
        direct_execution_tools: false,
    };
    let ContentItem::InputText { text: body } = ContextualUserFragment::body(&instructions) else {
        panic!("expected text role instructions");
    };
    assert!(body.contains("You do not have `functions.exec`"));
    assert!(!body.contains("Available tools in `functions.exec`"));

    let prompt = strict_orchestrator_base_instructions(
        "## Shell commands\n\nWhen using the shell, prefer `rg`.\n\n## Next\n\nUse the `apply_patch` tool to edit files.\n",
    );
    assert!(prompt.starts_with("You are the root orchestrator."));
    assert!(!prompt.contains("When using the shell"));
    assert!(!prompt.contains("Use the `apply_patch` tool"));
    assert!(prompt.contains("## Next"));
}
