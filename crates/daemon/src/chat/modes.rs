//! How much the modes of the agents clackatoo knows let them do, by the
//! IDs their adapters give them (CLACKA-197), so the daemon never takes an
//! agent's own word, nor the order it lists its modes in, for which is
//! safer: an agent that moves itself to a mode that may do more isn't
//! followed, and a chat an agent started gets the safest.
//!
//! - Claude Code's adapter (`@agentclientprotocol/claude-agent-acp` 0.98,
//!   `session-mode.js`): Plan, which changes nothing; Manual (`default`);
//!   Accept edits; Auto; and Bypass permissions, where allowed. It lists
//!   Plan third.
//! - Codex's (`codex-acp` 2.2.2, `AgentMode`): Read-only; Workspace
//!   access; Auto review (`agent`); Full access. Its Plan mode is another
//!   setting, `collaboration_mode`.
//!
//! Any other agent's modes aren't known: its own changes of them are never
//! followed.

/// The modes of the agent called `agent`, by their IDs, from the one that
/// may do least, if clackatoo knows them.
fn ranked(agent: &str) -> Option<&'static [&'static str]> {
    match agent {
        "claude" => Some(&[
            "plan",
            "default",
            "acceptEdits",
            "auto",
            "bypassPermissions",
        ]),
        "codex" => Some(&["read-only", "workspace-write", "agent", "agent-full-access"]),
        _ => None,
    }
}

/// How much the mode `value` lets `agent` do without asking, on one scale
/// for every agent clackatoo knows, so modes of different agents compare:
///
/// 0. Nothing is changed: Claude Code's Plan, Codex's Read-only.
/// 1. Edits and commands are asked about: Claude Code's Manual.
/// 2. Edits go ahead, and commands are asked about: Claude Code's Accept
///    edits.
/// 3. Edits go ahead, and commands run in a sandbox, which reads what it
///    likes: Codex's Workspace access.
/// 4. An automatic reviewer decides what's asked: Claude Code's Auto,
///    Codex's Auto review.
/// 5. Nothing is asked: Claude Code's Bypass permissions, Codex's Full
///    access.
///
/// `None` if clackatoo doesn't know the mode.
pub(super) fn level(agent: &str, value: &str) -> Option<u8> {
    let levels: &[u8] = match agent {
        "claude" => &[0, 1, 2, 4, 5],
        "codex" => &[0, 3, 4, 5],
        _ => return None,
    };
    levels.get(rank(agent, value)?).copied()
}

/// Whether clackatoo knows `agent`'s modes.
pub(super) fn knows(agent: &str) -> bool {
    ranked(agent).is_some()
}

/// Where the mode `value` is among `agent`'s modes, from 0, the one that
/// may do least, if clackatoo knows it.
pub(super) fn rank(agent: &str, value: &str) -> Option<usize> {
    ranked(agent)?.iter().position(|known| *known == value)
}

/// Whether the mode `value` is `agent`'s Plan mode, as its adapter names
/// it: only Claude Code's has one among its modes.
pub(super) fn is_plan(agent: &str, value: &str) -> bool {
    agent == "claude" && value == "plan"
}

/// Whether `agent` takes a mode only as a turn starts, so one chosen as it
/// answers changes nothing until the next: Codex's adapter sends Codex
/// what the mode lets it do with each turn it starts (`runPromptTurn`),
/// where Claude Code's puts it into the turn under way.
pub(super) fn takes_mode_as_turns_start(agent: &str) -> bool {
    agent == "codex"
}

/// The mode `agent`'s adapter leaves Plan mode for when the user answers
/// its plan's question with the option `option`: Claude Code's
/// `exit-plan-*` options (`permissions/effects.js`), with or without a
/// fresh context.
pub(super) fn leaving_plan_for(agent: &str, option: &str) -> Option<&'static str> {
    if agent != "claude" {
        return None;
    }
    match option {
        "exit-plan-bypass" | "exit-plan-clear-bypass" => Some("bypassPermissions"),
        "exit-plan-auto" | "exit-plan-clear-auto" => Some("auto"),
        "exit-plan-accept-edits" | "exit-plan-clear-accept-edits" => Some("acceptEdits"),
        "exit-plan-default" => Some("default"),
        _ => None,
    }
}

/// The safest of `offered`, the values of `agent`'s modes, to work in,
/// one that can still do something: Manual for Claude Code, Read-only for
/// Codex. `None` for an agent whose modes aren't known.
pub(super) fn safest<'a>(agent: &str, offered: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    offered
        .filter(|value| !is_plan(agent, value))
        .filter_map(|value| Some((rank(agent, value)?, value)))
        .min_by_key(|(rank, _)| *rank)
        .map(|(_, value)| value)
}

/// The mode a chat of `agent`'s, made again from the saved workspaces as
/// a chat an agent started, asks for: `saved`, the mode it had chosen, if
/// it may do no more than `cap`, its parent's, or with no parent to go by,
/// than the safest; or else the safest. `None` for an agent whose modes
/// aren't known, which is given none, never one the file says.
pub(super) fn restored(
    agent: &str,
    saved: Option<&str>,
    cap: Option<&str>,
) -> Option<&'static str> {
    let modes = ranked(agent)?;
    let safest = safest(agent, modes.iter().copied())?;
    let cap = cap
        .and_then(|cap| rank(agent, cap))
        .unwrap_or(rank(agent, safest)?);
    let saved = saved.and_then(|saved| modes.iter().copied().find(|known| *known == saved));
    Some(
        saved
            .filter(|saved| rank(agent, saved).is_some_and(|saved| saved <= cap))
            .unwrap_or(safest),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_modes_are_ranked_by_what_they_let_the_agent_do_not_as_listed() {
        assert!(rank("claude", "plan") < rank("claude", "default"));
        assert!(rank("claude", "acceptEdits") < rank("claude", "auto"));
        assert!(rank("codex", "read-only") < rank("codex", "agent-full-access"));
        assert_eq!(rank("mine", "read-only"), None);
        assert!(is_plan("claude", "plan") && !is_plan("mine", "plan"));
        let claude = ["default", "acceptEdits", "plan", "auto"];
        assert_eq!(safest("claude", claude.into_iter()), Some("default"));
        let codex = ["agent-full-access", "agent", "read-only"];
        assert_eq!(safest("codex", codex.into_iter()), Some("read-only"));
        assert_eq!(safest("mine", ["yolo", "careful"].into_iter()), None);
        assert_eq!(leaving_plan_for("claude", "exit-plan-auto"), Some("auto"));
        assert_eq!(leaving_plan_for("codex", "implement_plan"), None);
    }

    /// Every mode clackatoo knows has a level, which compares across
    /// agents: the two automatic modes are the same (CLACKA-257).
    #[test]
    fn every_known_mode_has_a_level_that_compares_across_agents() {
        for agent in ["claude", "codex"] {
            let modes = ranked(agent).unwrap();
            let levels: Vec<u8> = (modes.iter())
                .map(|mode| level(agent, mode).unwrap())
                .collect();
            assert!(levels.is_sorted(), "{agent}: {levels:?}");
        }
        assert_eq!(level("claude", "plan"), level("codex", "read-only"));
        assert_eq!(level("claude", "auto"), level("codex", "agent"));
        assert_eq!(
            level("claude", "bypassPermissions"),
            level("codex", "agent-full-access")
        );
        assert!(level("claude", "default") < level("codex", "workspace-write"));
        // Codex's sandbox runs commands unasked, and reads what it likes.
        assert!(level("claude", "acceptEdits") < level("codex", "workspace-write"));
        assert!(level("codex", "workspace-write") < level("claude", "auto"));
        assert_eq!(level("mine", "read-only"), None);
        assert_eq!(level("claude", "unheard-of"), None);
    }

    #[test]
    fn a_mode_made_again_is_never_above_its_parents_nor_unknown() {
        // At or below the parent's, it's kept.
        assert_eq!(
            restored("claude", Some("acceptEdits"), Some("auto")),
            Some("acceptEdits")
        );
        assert_eq!(restored("claude", Some("plan"), None), Some("plan"));
        // Above it, or with no parent above the safest, it's the safest.
        let bypass = Some("bypassPermissions");
        assert_eq!(restored("claude", bypass, Some("default")), Some("default"));
        assert_eq!(restored("claude", Some("auto"), None), Some("default"));
        assert_eq!(
            restored("codex", Some("agent-full-access"), Some("agent")),
            Some("read-only")
        );
        // A parent's mode not of this agent's goes by the safest.
        assert_eq!(
            restored("codex", Some("agent"), Some("auto")),
            Some("read-only")
        );
        // None kept, or one no build knows: the safest.
        assert_eq!(restored("claude", None, Some("auto")), Some("default"));
        assert_eq!(
            restored("claude", Some("yolo"), Some("auto")),
            Some("default")
        );
        // An agent whose modes aren't known gets none.
        assert_eq!(restored("mine", Some("careful"), Some("careful")), None);
    }
}
