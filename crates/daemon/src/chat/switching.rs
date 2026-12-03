//! A mode chosen while the agent answers takes effect at once, for an
//! agent that takes its mode only as a turn starts (CLACKA-268). Codex's
//! adapter (`codex-acp` 2.12.1, `runPromptTurn`) sends Codex what it may
//! do, as when to ask and its sandbox, with each turn it starts: a mode
//! changed mid-turn changes the adapter's own, and only the next turn
//! has it. So the turn is stopped, and goes on in the same visible turn,
//! in the new mode, as after the agent's process stopped (see
//! `upgrade.rs`). Claude Code's adapter puts a mode into the turn under
//! way, so its turns go on as they are.

use clackatoo_protocol::{ChatState, Item, Outcome};

use super::{Action, Asker, HostedChat, Link, Prompt, SettingKind, modes};

/// What the agent is told as its turn goes on in the mode the user chose.
const GO_ON: &str = "The user changed your mode while you were working, and clackatoo \
    stopped your turn so the new mode applies: your agent takes a mode only as a turn \
    starts. Continue the work of this turn from where you left off, in the new mode. A \
    tool may have been interrupted after it already acted: inspect its result or the \
    current state before repeating it, and don't assume an interrupted command failed. \
    A question you asked was left unanswered, which is not permission: ask again if you \
    still need to.";

impl HostedChat {
    /// The user chose the mode `value` while the agent answers: if its
    /// agent takes a mode only as a turn starts, the turn is stopped, to go
    /// on in it (see [`Self::go_on_in_new_mode`]), and says so. Not a turn
    /// the user asked to stop, nor one the agent took by itself, nor one
    /// it's telling again. The agent's own questions are answered with
    /// none, as the protocol asks of a cancelled turn.
    pub(super) fn mode_chosen_mid_turn(&mut self, value: &str, actions: &mut Vec<Action>) {
        let Some(index) = self.answering_turn() else {
            return;
        };
        if !modes::takes_mode_as_turns_start(&self.agent)
            || self.link != Link::Open
            || self.stop_requested
            || self.woken()
            || self.told_again()
        {
            return;
        }
        let name = (self.setting_of(SettingKind::Mode))
            .and_then(|setting| setting.choices.iter().find(|choice| choice.value == value))
            .map_or_else(|| value.to_owned(), |choice| choice.name.clone());
        let stopping = self.switching_to.replace(name.clone()).is_none();
        let turn = &mut self.node.turns[index];
        turn.items.push(Item::Other(format!(
            "Switching to {name}: the agent takes a mode only as a turn starts, so this one \
             stops and goes on in it."
        )));
        self.patch_turn(index);
        if !stopping {
            return;
        }
        // Those of clackatoo's tools wait for their calls, as a turn's
        // end leaves them, and are ruled on as the mode now says.
        for (asker, question) in std::mem::take(&mut self.asking) {
            match asker {
                Asker::Agent(_) | Asker::Elicit { .. } => {
                    actions.extend(self.answer(asker, None));
                }
                asker => self.asking.push_back((asker, question)),
            }
        }
        self.show_question();
        // Steering on its way is settled as a Stop settles it.
        if let Some((id, _, _)) = self.user_queue.native {
            self.steered(id, Err("Stopped before acknowledgment".into()));
        }
        actions.push(Action::Cancel);
    }

    /// The agent answered, as `outcome` says, a turn stopped to go on in
    /// the mode the user chose: having stopped, it goes on, in the same
    /// visible turn. Not if it finished first, failed, or the user stopped
    /// it meanwhile: it ends, and the next has the mode. Returns whether it
    /// goes on.
    pub(super) fn go_on_in_new_mode(&mut self, outcome: &Outcome) -> bool {
        if self.switching_to.take().is_none()
            || *outcome != Outcome::Stopped
            || self.stop_requested
            || self.link != Link::Open
        {
            return false;
        }
        if !self.answering() {
            return false;
        }
        // What it was running is the agent's to say the end of, as it goes
        // on: a command left in the background may outlast the stop, and
        // what's running still as the turn ends fails then.
        (self.asking).retain(|(asker, _)| !matches!(asker, Asker::Agent(_)));
        self.show_question();
        let prompt = Prompt {
            resolved_context: false,
            context: Vec::new(),
            text: GO_ON.to_owned(),
            images: Vec::new(),
        };
        // Under clackatoo's rules, it waits for the agent to say it's in
        // the mode (see `permission_mode_answered`).
        if self.permissions_ready() {
            let action = self.prompt(prompt);
            self.put_back.push(action);
            self.set_state(ChatState::Answering);
        } else {
            self.queued = Some(prompt);
            self.set_state(ChatState::Starting);
        }
        true
    }
}
