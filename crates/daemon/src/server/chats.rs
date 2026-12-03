//! Chats and their agents in the event loop: starting the agent a chat
//! asks for, routing what each agent says to its chats, installing an
//! agent the user agreed to install, and stopping an agent once its last
//! chat closes.
//!
//! One process runs for each agent chats talk to, by name: every Claude
//! Code chat shares one, every Codex chat another. An agent's process goes
//! on through an upgrade, with all it runs, when the next build can take
//! it (see `chats/live.rs`); otherwise it's stopped, and the next build
//! starts it again for interrupted turns, or when an idle chat is next
//! sent a message.
//!
//! A chat can move to another agent (see `handoff.rs`). The session it
//! leaves is closed, and its agent stopped if no chat talks to it now; the
//! chat keeps the session's ID, and going back opens it again, as after an
//! upgrade. The models each agent offers are kept as its sessions say,
//! for every chat's model menu to offer; an agent no session has spoken
//! for yet is asked, as the menu first opens, with a session made only
//! for that and closed at once.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use agent_client_protocol_schema::v1::{Meta, SessionUpdate, StopReason};
use clackatoo_protocol::{
    AgentSession, ChatChoices, Error, Event, NewAgent, NewTerminal, PaneId, PaneTerminal, Provider,
    ProviderModels, Remedy, Response, Setting, SettingKind, TerminalId,
};
use mio::unix::SourceFd;
use mio::{Interest, Token};

use super::groups::End;
use super::language::Pipe;
use super::stopping::AGENT_STOP_WAIT;
use super::{Daemon, FIRST_LOOK, Flood, Hosted, OUTPUT_BUDGET, Orphan, Reading, Slot, Source};
use crate::agent::{Agent, Answer, Failure, Incoming, Listed, Opened, Opening, Refused};
use crate::agents::{self, AgentSpec, Launch, Start};
use crate::chat::{Action, HostedChat, Limits, settings_of};
use crate::pty::Process;

mod live;

/// Identifies a running agent within one daemon. Never reused, so a
/// token left over from a stopped agent can't reach another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct AgentId(pub(super) u32);

/// An agent plus its event-loop registrations.
#[derive(Debug)]
pub(super) struct AgentSlot {
    /// What it is: chats with its name talk to it.
    spec: AgentSpec,
    /// What it was started with.
    command: Vec<OsString>,
    pub(super) agent: Agent,
    tokens: [Token; 4],
    /// Its read budget ran out with more of its stderr waiting.
    unread_errors: bool,
}

impl AgentSlot {
    /// Whether it was started through an adapter clackatoo installs that
    /// holds a session to a number of turns and a cost.
    pub(super) fn holds_budgets(&self) -> bool {
        matches!(&self.spec.launch, crate::agents::Launch::Known(known) if known.budgets)
    }
}

/// The agents chats talk to, and the ones being installed.
/// How long a turn an agent took by itself, which the user stopped, waits
/// for the agent to say it ended (see `chat/woken.rs`).
const WOKEN_STOP: Duration = Duration::from_secs(5);

#[derive(Debug, Default)]
pub(super) struct Agents {
    usage: crate::provider_usage::Cache,
    images: crate::tool_images::Queue,
    pub(super) running: BTreeMap<AgentId, AgentSlot>,
    next: u32,
    /// What the agents sent last, for the chats to act on.
    incoming: Vec<Incoming>,
    /// The agents being installed, by name, and the chats that asked, or
    /// wait for them.
    installing: HashMap<String, Vec<TerminalId>>,
    /// The agents a chat has suggested installing, to suggest it once.
    suggested: HashSet<String>,
    /// Those of [`installing`](Self::installing) being brought up from an
    /// earlier patch level, rather than installed with npm.
    upgrading: HashSet<String>,
    /// The agents that couldn't be brought up from an earlier patch
    /// level: they're offered to install with npm instead.
    unupgradable: HashSet<String>,
    /// Installs that have ended, put here by their threads.
    ended: Arc<Mutex<Vec<Ended>>>,
    /// Each agent's settings, by its name, as its sessions last gave
    /// them, for chats to offer its models, and to show at once when a
    /// chat moves to it.
    settings: HashMap<String, Vec<Setting>>,
    /// The agents being asked for their settings, and since when.
    learning: HashMap<String, Instant>,
    /// The agents that couldn't say, why, and when they were asked.
    unlearned: HashMap<String, (String, Instant)>,
    /// How many tokens each agent's context holds, by its name, as its
    /// sessions last said, to keep a digest for it to a quarter of that.
    context: HashMap<String, u64>,
    /// Each agent's account's limits, by its name, as any of its sessions
    /// last said, for every chat of it to show.
    limits: HashMap<String, Limits>,
    /// The chats in the background that have finished, and when each
    /// lets its session go if it's still idle (see
    /// [`Daemon::park_idle`]).
    parking: BTreeMap<TerminalId, Instant>,
    /// When each chat whose agent took a turn by itself, without saying
    /// when it ends, is taken to have ended it, the agent being quiet
    /// till then (see `chat/woken.rs`).
    woken: BTreeMap<TerminalId, Instant>,
    /// The chats whose agent has been asked for their session, and when,
    /// until it answers, or they've been told it's slow to (see
    /// [`Daemon::time_out_sessions`]).
    opening: BTreeMap<TerminalId, Asked>,
    /// The lists of sessions agents were asked for, by the daemon's number
    /// for each: the client that asked, its number for it, and the agent.
    listings: HashMap<u64, Listing>,
    /// The number the next listing gets.
    next_listing: u64,
    /// The agents that said they can't list the sessions they kept, by
    /// name: none is started again just to be asked.
    unlisting: HashSet<String>,
    /// The chats waiting for their agent, by its name, to have gone, to
    /// ask a new one for their session (see [`Daemon::connect`]).
    held: Vec<(TerminalId, String)>,
    /// The process each chat's agent runs its session in, where that's a
    /// process of its own, as Claude Code's adapter runs one for each:
    /// found from the process that connected for its tools (see
    /// `session_process.rs`).
    pub(super) session_processes: HashMap<TerminalId, super::session_process::Proc>,
}

/// A list of an agent's sessions a client asked for, waiting for the
/// agent.
#[derive(Debug)]
struct Listing {
    client: Token,
    id: u64,
    /// The agent's name.
    agent: String,
    /// The directory asked about: sessions listed in another are left out.
    cwd: String,
    /// When it's given up on, if the agent hasn't answered.
    due: Instant,
}

/// A chat's request for its session, waiting for an answer.
#[derive(Clone, Copy, Debug)]
struct Asked {
    /// When it was asked for.
    at: Instant,
    /// When the chat is told the agent is slow to answer.
    due: Instant,
    /// Whether the agent hadn't started when it was asked, and runs
    /// through `npx`, which may still be fetching it.
    fetching: bool,
}

/// How long an agent stopped has to end what it started, and how long
/// what's left of its process group then has once sent SIGTERM, before
/// it's sent SIGKILL (see [`super::groups`]).
const KILL_AFTER: Duration = Duration::from_secs(2);

/// How often a chat waiting for what was left of its agent to go looks
/// whether it has.
const GROUP_LOOK: Duration = Duration::from_millis(50);

/// What the process group of the agent called `name` is called as it goes
/// (see [`super::groups`]).
fn agent_group(name: &str) -> String {
    format!("agent {name}")
}

/// How many times longer a chat waits for a session from an agent run
/// through `npx` that hasn't started, before saying so: npx may be
/// fetching it, which takes a while the first time.
const FETCH_WAIT: u32 = 4;

/// How long an agent that couldn't say what models it has isn't asked
/// again, however often the model menu opens.
const ASK_AGAIN: Duration = Duration::from_mins(1);

/// An install that's ended: the agent's name, and how it went.
type Ended = (String, Result<(), String>);

impl Agents {
    /// Whether any agent's stderr read budget ran out with more waiting,
    /// or the parser's thread has parsed what one sent.
    pub(super) fn unread(&self) -> bool {
        (self.running.values()).any(|slot| slot.unread_errors || slot.agent.parsed())
    }

    /// The agent called `name`, if it's running.
    pub(super) fn named(&self, name: &str) -> Option<AgentId> {
        (self.running.iter())
            .find(|(_, slot)| slot.spec.name == name)
            .map(|(&id, _)| id)
    }
}

impl Daemon {
    /// Starts a chat with the agent asked for, or the default, working in
    /// the directory asked for, or the one the pane `beside` is in: on a
    /// session the agent kept, if it's asked to resume one. A session a
    /// chat holds already isn't opened twice: that chat is the answer,
    /// unless it's in a pane or of another workspace than `beside`'s,
    /// which would take it from there.
    pub(super) fn new_chat(
        &mut self,
        request: NewAgent,
        beside: Option<PaneId>,
    ) -> Result<TerminalId, Error> {
        let name = request.agent.as_deref().unwrap_or(agents::DEFAULT);
        if let Some(resume) = &request.resume
            && let Some(open) = self.holder_of(name, &resume.session)
        {
            let workspaces = self.workspaces.get();
            if workspaces.pane_showing(open).is_some() {
                return Err(Error::TerminalInPane(open));
            }
            let here = (beside.and_then(|pane| workspaces.find_pane(pane)))
                .map(|(workspace, ..)| workspace.id);
            let theirs = self.workspace_of_chat(open);
            if theirs.is_some() && theirs != here {
                return Err(Error::SessionOpen(open));
            }
            return Ok(open);
        }
        let id = self.next_terminal();
        let cwd = request
            .cwd
            .or_else(|| beside.and_then(|pane| self.working_directory(pane)))
            .unwrap_or_else(|| self.config.home.to_string_lossy().into_owned());
        let spec = self.agent_spec(name);
        let mut chat = HostedChat::new(
            id,
            request.size,
            cwd,
            &spec,
            request.tools,
            request.task,
            request.browser,
        );
        if let Some(model) = request.model {
            chat.want_model(model);
        }
        if let Some(resume) = request.resume {
            log::info!("chat {id} started, with {name}, resuming a session");
            chat.go_on_with(resume);
        } else {
            log::info!("chat {id} started, with {name}");
        }
        self.start_hosted_chat(chat);
        Ok(id)
    }

    /// The chat that holds the session `session` of the agent called
    /// `name`: its own now, or one it had before moving to another agent.
    fn holder_of(&mut self, name: &str, session: &str) -> Option<TerminalId> {
        if let Some((open, _)) = self.chat_in(name, session) {
            return Some(open);
        }
        (self.terminals.iter()).find_map(|(&id, slot)| {
            let chat = slot.terminal.chat_ref()?;
            (chat.parked().iter())
                .any(|parked| parked.agent == name && parked.session.as_deref() == Some(session))
                .then_some(id)
        })
    }

    /// Answers [`Request::ChatChoices`](clackatoo_protocol::Request::ChatChoices):
    /// what a new chat beside `pane` could be started with, and the chats
    /// in no pane.
    pub(super) fn chat_choices(&self, pane: Option<PaneId>) -> ChatChoices {
        let home = self.config.home.to_string_lossy().into_owned();
        let workspaces = self.workspaces.get();
        let unshown = (self.terminals.keys())
            .filter(|&&id| workspaces.pane_showing(id).is_none())
            .filter_map(|&id| self.chat_summary(id))
            .collect();
        ChatChoices {
            agents: self.providers(),
            default: agents::DEFAULT.to_owned(),
            cwd: (pane.and_then(|pane| self.working_directory(pane)))
                .unwrap_or_else(|| home.clone()),
            home,
            unshown,
        }
    }

    /// Asks the agent called `agent` for the sessions it kept that work in
    /// `cwd`, for the client at `token`, which numbered the ask `id`,
    /// starting the agent if it isn't running, unless it's known not to
    /// list them. The answer comes as an [`Event::Sessions`] once the agent
    /// has said, or it's given up on after the probe wait.
    pub(super) fn list_sessions(&mut self, token: Token, id: u64, agent: &str, cwd: &str) {
        let running = match self.agents.named(agent) {
            _ if self.agents.unlisting.contains(agent) => {
                Err("it can't list the sessions it kept".to_owned())
            }
            Some(running) => Ok(running),
            None => self.start_agent_named(agent),
        };
        let running = match running {
            Ok(running) => running,
            Err(why) => {
                let sessions = Err(why);
                return self.send_event(token, Event::Sessions { id, sessions });
            }
        };
        let listing = self.agents.next_listing;
        self.agents.next_listing += 1;
        (self.agents.listings).insert(
            listing,
            Listing {
                client: token,
                id,
                agent: agent.to_owned(),
                cwd: cwd.to_owned(),
                due: Instant::now() + self.config.probe_wait,
            },
        );
        if let Some(slot) = self.agents.running.get_mut(&running) {
            slot.agent.list_sessions(listing, cwd);
        }
        self.flush_agent(running);
    }

    /// Starts the agent called `name` for something that isn't a chat, as
    /// listing its sessions: never offering to install it, but saying
    /// why it can't start.
    fn start_agent_named(&mut self, name: &str) -> Result<AgentId, String> {
        let spec = self.config.agents.find(name)?;
        match self.config.agents.start(&spec) {
            Start::Ready { command, .. } => self
                .start_agent(spec, command)
                .map_err(|err| err.to_string()),
            Start::Upgrade(known) | Start::Install(known) => {
                Err(format!("{} isn't installed", known.title))
            }
            Start::Unavailable(why) => Err(why),
        }
    }

    /// The agent called `name` listed the sessions it kept for the listing
    /// numbered `listing`, or couldn't: the client that asked hears, with
    /// each session a chat has open marked as that chat's. Those it listed
    /// in another directory than the one asked about are left out, so a
    /// chat resuming one never works further afield than asked.
    fn sessions_listed(&mut self, listing: u64, name: &str, result: Result<Vec<Listed>, String>) {
        let Some(Listing {
            client, id, cwd, ..
        }) = self.agents.listings.remove(&listing)
        else {
            return;
        };
        // A window from before branches were marked would list them as
        // conversations of their own.
        let branches = self
            .client_wire(client)
            .is_some_and(|wire| wire >= clackatoo_protocol::wire::BRANCH_SESSIONS);
        let sessions = result.map(|listed| {
            (listed.into_iter())
                .filter(|listed| Path::new(&listed.cwd) == Path::new(&cwd))
                .filter(|listed| branches || !listed.branch)
                .map(|listed| AgentSession {
                    chat: self.holder_of(name, &listed.session),
                    session: listed.session,
                    title: listed.title,
                    cwd: listed.cwd,
                    updated: listed.updated,
                    branch: listed.branch,
                })
                .collect()
        });
        self.send_event(client, Event::Sessions { id, sessions });
    }

    /// Agent `agent`, called `name`, listed the sessions it kept for the
    /// listing numbered `listing`, or couldn't: one that can't is noted,
    /// not to be started again to be asked, and it's stopped if nothing
    /// else needs it.
    fn agent_listed(
        &mut self,
        (agent, name): (AgentId, &str),
        listing: u64,
        result: Result<Vec<Listed>, String>,
    ) {
        let unlisting = (self.agents.running.get(&agent))
            .is_some_and(|slot| slot.agent.can_list() == Some(false));
        if unlisting {
            self.agents.unlisting.insert(name.to_owned());
        }
        let result = result.map(|listed| self.without_branches(name, listed));
        self.sessions_listed(listing, name, result);
        self.stop_if_unneeded(agent);
    }

    /// Fails the listings waiting for the agent called `name`, which has
    /// gone, saying `why`.
    fn fail_listings(&mut self, name: &str, why: &str) {
        let failed: Vec<u64> = (self.agents.listings.iter())
            .filter(|(_, listing)| listing.agent == name)
            .map(|(&listing, _)| listing)
            .collect();
        for listing in failed {
            self.sessions_listed(listing, name, Err(why.to_owned()));
        }
    }

    /// Gives up on the listings whose agents haven't answered in time:
    /// each client hears so, and each agent is stopped if nothing else
    /// needs it. Cheap when none is due.
    fn time_out_listings(&mut self) {
        let now = Instant::now();
        if self.next_listing_due().is_none_or(|due| due > now) {
            return;
        }
        let late: Vec<(u64, String)> = (self.agents.listings.iter())
            .filter(|(_, listing)| listing.due <= now)
            .map(|(&listing, asked)| (listing, asked.agent.clone()))
            .collect();
        let wait = took(self.config.probe_wait);
        for (listing, name) in late {
            log::info!("{name} didn't list its sessions in time");
            let agent = self.agents.named(&name);
            if let Some(slot) = agent.and_then(|agent| self.agents.running.get_mut(&agent)) {
                slot.agent.forget_listing(listing);
            }
            let why = format!("it didn't list the sessions it kept within {wait}");
            self.sessions_listed(listing, &name, Err(why));
            if let Some(agent) = agent {
                self.stop_if_unneeded(agent);
            }
        }
    }

    /// When the next listing is given up on, if one waits.
    fn next_listing_due(&self) -> Option<Instant> {
        (self.agents.listings.values())
            .map(|listing| listing.due)
            .min()
    }

    /// Forgets the listings the client at `token`, which has gone, asked
    /// for: the agent's answers go nowhere.
    pub(super) fn forget_listings(&mut self, token: Token) {
        self.agents
            .listings
            .retain(|_, listing| listing.client != token);
    }

    /// The ID the next terminal or chat gets.
    pub(super) fn next_terminal(&mut self) -> TerminalId {
        let id = TerminalId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Adds `chat`, made with an ID from [`next_terminal`](Self::next_terminal),
    /// and gets it a session.
    pub(super) fn start_hosted_chat(&mut self, chat: HostedChat) {
        let id = chat.info().id;
        // The limits on chats agents start, as the daemon's config set
        // them, are taken as a chat starts: never as an agent calls a tool.
        self.refresh_subagent_limits();
        self.add_chat(chat);
        // Its own value was worked out before the limits were read again.
        self.hold_subagents_of(id);
        self.offer_providers(Some(id));
        self.connect(id);
    }

    /// The agent called `name`, as it's set up now, or else one by that
    /// name that can't start, which says why when it's asked to.
    pub(super) fn agent_spec(&self, name: &str) -> AgentSpec {
        self.config.agents.find(name).unwrap_or_else(|_| AgentSpec {
            name: name.to_owned(),
            title: name.to_owned(),
            launch: Launch::Command(Vec::new()),
            starting_mode: None,
            tasks: false,
            login: None,
        })
    }

    pub(super) fn add_chat(&mut self, mut chat: HostedChat) {
        let id = chat.info().id;
        let cwd = std::path::Path::new(chat.working_directory());
        // The agent's folder can be one an agent chose, so nothing in it
        // may pass unseen in the line a new chat shows it on.
        let shown = super::tools::visible(&super::tools::homely(cwd, &self.config.home));
        // Worked out once, here, as it walks the disk: the chat's tools
        // and messages ask for it often.
        let dir = cwd.canonicalize().unwrap_or_else(|_| cwd.to_owned());
        // Against home as it really is: `dir` has its links followed.
        let project = clackatoo_syntax::git_root(&dir, self.real_home()).unwrap_or(dir.clone());
        chat.show_cwd(shown, &dir, project);
        let engine = chat
            .relations()
            .parent
            .and_then(|parent| self.chat_ref(parent))
            .map_or(
                self.config.permissions.engine,
                HostedChat::permission_engine,
            );
        chat.default_permission_engine(engine);
        // A chat from before the Subagents setting gets the default.
        chat.offer_subagents(&self.tools.subagent_limits());
        self.terminals.insert(
            id,
            Slot {
                terminal: Hosted::Chat(chat),
                output: None,
                exit: None,
                wants_writable: false,
                viewers: Vec::new(),
                typist: None,
                clipboard: None,
                fit: None,
            },
        );
        // Its turns may be of messages that went with context.
        self.context_history_changed(id);
    }

    /// The chat in terminal `id`.
    pub(super) fn chat(&mut self, id: TerminalId) -> Option<&mut HostedChat> {
        self.terminals.get_mut(&id)?.terminal.chat()
    }

    /// The chat with agent `agent` whose session is `session`.
    pub(super) fn chat_in(
        &mut self,
        agent: &str,
        session: &str,
    ) -> Option<(TerminalId, &mut HostedChat)> {
        self.terminals.iter_mut().find_map(|(&id, slot)| {
            let chat = slot.terminal.chat()?;
            (chat.agent() == agent && chat.session() == Some(session)).then_some((id, chat))
        })
    }

    /// Whether the agent `agent` takes files' text in a message, if it's
    /// running.
    pub(super) fn agents_can_embed(&self, agent: AgentId) -> Option<bool> {
        Some(self.agents.running.get(&agent)?.agent.can_embed())
    }

    /// The running agent chat `id` talks to, if it's running.
    pub(super) fn agent_of(&mut self, id: TerminalId) -> Option<AgentId> {
        let name = self.chat(id)?.agent().to_owned();
        self.agents.named(&name)
    }

    /// Asks the chat's agent for its session, starting the agent if it
    /// isn't running, or offering to install it if it isn't installed.
    /// One that has gone, though still running, would never hear: the
    /// chat waits, with any message it holds, and asks a new one once the
    /// old has been let go (see [`ask_for_held`](Self::ask_for_held)).
    /// Another isn't started beside it, as chats know their agent by its
    /// name, and letting the old one go would cut off the new one's chats
    /// as well.
    pub(super) fn connect(&mut self, id: TerminalId) {
        let Some(chat) = self.chat(id) else { return };
        let name = chat.agent().to_owned();
        let agent = self.agents.named(&name);
        let gone = |slot: &AgentSlot| slot.agent.has_gone();
        if agent.is_some_and(|agent| self.agents.running.get(&agent).is_some_and(gone)) {
            if let Some(chat) = self.chat(id) {
                chat.wait_for_agent_to_go();
            }
            // Once: a chat that moved to another agent since waits for
            // that one.
            self.agents.held.retain(|&(chat, _)| chat != id);
            self.agents.held.push((id, name));
            self.collect_damage(id);
            return;
        }
        // A session its agent's last process may still have open, as it
        // goes after the chat closed: a new one goes on with it only once
        // that one's group has gone, which is ended firmly now, so the two
        // never write it at once (CLACKA-240).
        let resumes = self.chat(id).is_some_and(|chat| chat.session().is_some());
        if agent.is_none() && resumes && self.groups.ending(&agent_group(&name)) {
            self.groups.hurry_named(&agent_group(&name));
            if let Some(chat) = self.chat(id) {
                chat.wait_for_agent_to_go();
            }
            log::info!("chat {id}: waiting for what was left of {name} to go");
            self.agents.held.retain(|&(chat, _)| chat != id);
            self.agents.held.push((id, name));
            self.collect_damage(id);
            return;
        }
        let Some(agent) = agent.or_else(|| self.start_agent_for(id, &name)) else {
            self.collect_damage(id);
            return;
        };
        let native_plugins = self.native_plugins_for(id, &name);
        // Start the runtime while the worker reads the catalogue, and keep
        // missing-agent failures and old-process cleanup immediate.
        if self.reading_skills(id) {
            return;
        }
        if !self.mcp_session_policy(id, agent, &name) {
            return;
        }
        if let Some(chat) = self.chat_ref(id)
            && let Err(why) = self.check_budget(chat.specialist_budget(), &name)
        {
            if let Some(chat) = self.chat(id) {
                chat.failed_to_connect(&why.to_string());
            }
            self.collect_damage(id);
            return;
        }
        let Some(chat) = self.chat(id) else { return };
        // The rest of a load it stopped waiting for is still being told:
        // it asks once that's done (see `late_session`), and is told it's
        // slow meanwhile as if it had asked.
        if chat.skipping() {
            let at = Instant::now();
            let due = at + self.config.session_wait;
            let fetching = false;
            (self.agents.opening).insert(id, Asked { at, due, fetching });
            return;
        }
        let (cwd, session, load, task, limits) = (
            chat.working_directory().to_owned(),
            chat.session().map(str::to_owned),
            chat.loading(),
            chat.task(),
            chat.limits(),
        );
        // A new branch's session, forked from the branch left's.
        let plan = chat.fork_plan().cloned().filter(|_| session.is_none());
        let opening = Opening {
            no_tools: chat.side_parent().is_some(),
            budget: chat.specialist_budget(),
            native_plugins,
            native_mcp: self.config.agents.configured.native_mcp(&name),
            tools: self.tools_server(id),
            managed_servers: self.managed_server_entries(id),
            task,
            limits,
        };
        let mut sent = false;
        if let Some(slot) = self.agents.running.get_mut(&agent) {
            match &plan {
                Some(plan) => {
                    let message = plan.message.as_deref();
                    sent = slot.agent.started() && slot.agent.forking().can(message.is_some());
                    (slot.agent).fork_session(id, &cwd, &plan.from, message, opening);
                }
                None => slot
                    .agent
                    .open_session(id, &cwd, session.as_deref(), load, opening),
            }
            let fetching = !slot.agent.started() && through_npx(&slot.command);
            let mut wait = self.config.session_wait;
            if fetching {
                wait *= FETCH_WAIT;
            }
            let at = Instant::now();
            let due = at + wait;
            (self.agents.opening).insert(id, Asked { at, due, fetching });
        }
        if sent && let Some(chat) = self.chat(id) {
            chat.fork_sent();
        }
        self.flush_agent(agent);
    }

    /// Starts the agent called `name` for the chat in `id`, unless it
    /// can't be: then the chat hears why, or is offered to install it.
    fn native_plugins_for(&mut self, id: TerminalId, name: &str) -> bool {
        let native_plugins = self.config.agents.configured.native_plugins(name)
            && self
                .chat_ref(id)
                .is_none_or(|chat| chat.side_parent().is_none());
        if let Some(chat) = self.chat(id) {
            chat.native_skills = native_plugins;
        }
        native_plugins
    }

    fn mcp_session_policy(&mut self, id: TerminalId, agent: AgentId, name: &str) -> bool {
        if !self.config.agents.configured.native_mcp(name)
            && matches!(name, "claude" | "codex")
            && self
                .agents
                .running
                .get(&agent)
                .is_some_and(|slot| slot.agent.started() && !slot.agent.managed_mcp_control())
        {
            self.mcp_refused(id, agent, name);
            return false;
        }
        if !self.config.agents.configured.native_mcp(name)
            && !matches!(name, "claude" | "codex")
            && let Some(chat) = self.chat(id)
        {
            chat.notify("This adapter does not have verified provider-managed MCP suppression. Its own servers may still load; managed Clackatoo servers remain separate.".into());
        }
        true
    }

    /// Agent `agent`, called `name`, can't keep the provider's own MCP
    /// servers out of the session of the chat in `id`, and they're off: an
    /// adapter upstream's, as `npx` or `PATH` give, or an earlier patch
    /// level's, as one kept through an upgrade runs. If what clackatoo would
    /// start now differs, as it's been installed since, or can be, it's
    /// started in its place, or offered to install, or brought up to date;
    /// with every chat that waits on it asking again. Else the chat hears
    /// what to change.
    fn mcp_refused(&mut self, id: TerminalId, agent: AgentId, name: &str) {
        let running = (self.agents.running.get(&agent)).map(|slot| slot.command.clone());
        let start = (self.config.agents.find(name)).map(|spec| self.start_for(&spec));
        let again = match start {
            Ok(Start::Ready { command, suggest }) if running.as_ref() == Some(&command) => suggest,
            Ok(Start::Ready { .. } | Start::Upgrade(_) | Start::Install(_)) => {
                log::info!(
                    "chat {id}: starting {name} again, from an adapter that can keep its MCP servers out"
                );
                if !self.restart_agent(agent, name).contains(&id) {
                    self.connect(id);
                }
                self.collect_damage(id);
                return;
            }
            Ok(Start::Unavailable(_)) | Err(_) => None,
        };
        log::info!("chat {id}: {name} can't keep its own MCP servers out");
        let title = self.agent_spec(name).title;
        let dir = self.config.agents.dir.clone().unwrap_or_default();
        let Some(chat) = self.chat(id) else { return };
        match again {
            // Run from PATH, at another version than the one pinned.
            Some(known) => chat.offer_install(&format!(
                "{title}'s adapter here can't keep its own MCP servers out of the chat, as \
                 Settings asks. Install the one clackatoo runs ({}, about {}, in {})? Or allow \
                 {title}'s provider-managed MCP servers in Settings, then restart the daemon.",
                known.package(),
                known.size,
                agents::install_dir(&dir, known).display()
            )),
            None => chat.failed_to_connect(&format!(
                "this adapter can't keep its own MCP servers out of the chat, as Settings asks. \
                 Let clackatoo run its own, which needs npm and no command for {name} in \
                 daemon/init.lua, or allow {title}'s provider-managed MCP servers in Settings, \
                 then restart the daemon."
            )),
        }
        self.collect_damage(id);
    }

    /// What it takes to start `spec`, as the config says, but never
    /// bringing up an earlier patch level again once that's failed.
    fn start_for(&self, spec: &AgentSpec) -> Start {
        (self.config.agents).starting(spec, !self.agents.unupgradable.contains(&spec.name))
    }

    fn start_agent_for(&mut self, id: TerminalId, name: &str) -> Option<AgentId> {
        let spec = match self.config.agents.find(name) {
            Ok(spec) => spec,
            Err(why) => {
                self.chat(id)?.failed_to_connect(&why);
                return None;
            }
        };
        match self.start_for(&spec) {
            Start::Ready { command, suggest } => match self.start_agent(spec, command) {
                Ok(agent) => {
                    if let Some(known) = suggest
                        && self.agents.suggested.insert(name.to_owned())
                    {
                        let dir = self.config.agents.dir.clone().unwrap_or_default();
                        self.chat(id)?.suggest_install(&format!(
                            "Install {}'s adapter for faster starts ({}, in {})? It runs \
                             without it, more slowly. The daemon's config, daemon/init.lua, \
                             can give it a command of your own.",
                            known.title,
                            known.size,
                            dir.display()
                        ));
                    }
                    Some(agent)
                }
                Err(err) => {
                    log::warn!("{name} couldn't start: {err}");
                    self.chat(id)?.failed_to_connect(&err.to_string());
                    None
                }
            },
            // The user agreed to install it once: it's brought up to date
            // without asking again, and the chat waits for that.
            Start::Upgrade(known) => {
                self.chat(id)?.installing();
                if let Some(waiting) = self.agents.installing.get_mut(name) {
                    waiting.push(id);
                } else {
                    self.spawn_install(name.to_owned(), known, vec![id], true);
                }
                None
            }
            Start::Install(known) => {
                if let Some(waiting) = self.agents.installing.get_mut(name) {
                    // Another chat asked for it already.
                    waiting.push(id);
                    self.chat(id)?.installing();
                } else {
                    let dir = self.config.agents.dir.as_deref();
                    let dir = dir.map(|dir| agents::install_dir(dir, known));
                    self.chat(id)?.offer_install(&format!(
                        "{} isn't installed. Install its ACP runtime ({})? It \
                         takes about {}, in {}. Or give it a command in daemon/init.lua.",
                        known.title,
                        if known.package().is_empty() {
                            "Google's official release, checked by SHA-256"
                        } else {
                            known.package()
                        },
                        known.size,
                        dir.unwrap_or_default().display()
                    ));
                }
                None
            }
            Start::Unavailable(why) => {
                self.chat(id)?.failed_to_connect(&why);
                None
            }
        }
    }

    /// Starts `spec`'s agent with `command`.
    pub(super) fn start_agent(
        &mut self,
        spec: AgentSpec,
        command: Vec<OsString>,
    ) -> io::Result<AgentId> {
        let command = if spec.name == "antigravity"
            && matches!(spec.launch, crate::agents::Launch::Known(_))
        {
            crate::antigravity::launch_command(&command, self.config.agents.dir.as_deref())?
        } else {
            command
        };
        let display = self.display_env();
        let agent = Agent::start(
            &spec.name,
            &command,
            (display.as_deref(), self.config.agents.trace.as_deref()),
            spec.tasks,
            self.config.agents.configured.native_plugins(&spec.name),
            self.config.agents.configured.native_mcp(&spec.name),
            &self.parser,
        )?;
        let id = AgentId(self.agents.next);
        self.agents.next += 1;
        match self.watch_agent(id, spec, command, agent) {
            Ok(()) => Ok(id),
            Err(failed) => {
                let (err, agent, name) = *failed;
                // Its pipes close as it's dropped, which ends it.
                self.let_agent_go(agent.stop(), &name, End::Gently(KILL_AFTER));
                Err(err)
            }
        }
    }

    /// Watches `agent`, `spec`'s, started with `command`, as agent `id`:
    /// its pipes and its process. If they can't be watched, it's given
    /// back, with why and its name, to be stopped.
    fn watch_agent(
        &mut self,
        id: AgentId,
        spec: AgentSpec,
        command: Vec<OsString>,
        agent: Agent,
    ) -> Result<(), Box<(io::Error, Agent, String)>> {
        let mut tokens: Vec<Token> = Vec::new();
        let sources = [
            (agent.stdout_fd(), Pipe::Output, Interest::READABLE),
            (agent.stderr_fd(), Pipe::Errors, Interest::READABLE),
            (agent.stdin_fd(), Pipe::Input, Interest::WRITABLE),
            (agent.exit_fd(), Pipe::Exit, Interest::READABLE),
        ];
        for (fd, pipe, interest) in sources {
            let entry = self.sources.vacant_entry();
            let token = Token(entry.key());
            if let Err(err) = self
                .poll
                .registry()
                .register(&mut SourceFd(&fd), token, interest)
            {
                for (token, (fd, ..)) in tokens.into_iter().zip(sources) {
                    self.sources.remove(token.0);
                    let _ = self.poll.registry().deregister(&mut SourceFd(&fd));
                }
                return Err(Box::new((err, agent, spec.name)));
            }
            entry.insert(Source::Agent(id, pipe));
            tokens.push(token);
        }
        self.agents.running.insert(
            id,
            AgentSlot {
                spec,
                command,
                agent,
                tokens: tokens.try_into().expect("four sources"),
                unread_errors: false,
            },
        );
        Ok(())
    }

    /// Acts on an event on one of agent `id`'s pipes.
    pub(super) fn agent_event(&mut self, id: AgentId, pipe: Pipe) {
        match pipe {
            // One already queued is read at the end of the turn, until it's
            // drained or queued again, which covers whatever this says came.
            Pipe::Output if self.unread.contains(&Flood::Agent(id)) => {}
            Pipe::Output => self.read_agent(id, Reading::Look),
            Pipe::Errors => self.read_agent_errors(id),
            Pipe::Input => self.flush_agent(id),
            // What it said last comes first: it's let go once that's been
            // read to the end.
            Pipe::Exit => {
                if let Some(slot) = self.agents.running.get_mut(&id) {
                    slot.agent.exited();
                }
                self.read_agent(id, Reading::Last);
            }
        }
    }

    /// Whether `action`, a message to the chat in `id` with images, is
    /// refused, as its agent `agent` takes none: the chat's told so.
    fn refuses_images(&mut self, id: TerminalId, agent: Option<AgentId>, action: &Action) -> bool {
        let images = match action {
            Action::Prompt(prompt)
            | Action::Briefed { text: prompt, .. }
            | Action::Carry { text: prompt, .. } => !prompt.images.is_empty(),
            _ => false,
        };
        let refused = images
            && agent
                .and_then(|agent| self.agents.running.get(&agent))
                .is_some_and(|slot| !slot.agent.can_image());
        if refused && let Some(chat) = self.chat(id) {
            chat.answered(Err("This agent does not support image messages.".into()));
        }
        refused
    }

    /// Carries out what a chat asked for.
    /// Closes `session`, which the chat `id`, with agent `agent`, has
    /// left for another branch of its conversation: the chat's own opens
    /// once it's closed, or at once if the agent can't close it, if a
    /// message waits for it.
    fn let_branch_session_go(&mut self, id: TerminalId, agent: Option<AgentId>, session: &str) {
        let slot = agent.and_then(|agent| self.agents.running.get_mut(&agent));
        let asked = slot.is_some_and(|slot| slot.agent.park_session(id, session));
        if let Some(agent) = agent.filter(|_| asked) {
            self.flush_agent(agent);
        } else if let Some(chat) = self.chat(id) {
            let next = chat.session_closed();
            self.act(id, next);
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "provider prompt dispatch and its existing start lifecycle"
    )]
    pub(super) fn act(&mut self, id: TerminalId, actions: Vec<Action>) {
        let actions = self.not_waiting(id, actions);
        self.act_with(id, actions, None);
    }

    /// Carries out `actions`, as [`act`](Self::act) does, the first of them
    /// a message to send with `context`, the files it mentions, if that's
    /// been read already (see `server/mentions.rs`).
    #[allow(
        clippy::too_many_lines,
        reason = "provider dispatch preserves the existing prompt and cancellation lifecycle"
    )]
    pub(super) fn act_with(
        &mut self,
        id: TerminalId,
        actions: Vec<Action>,
        mut context: Option<Vec<serde_json::Value>>,
    ) {
        let mut agent = self.agent_of(id);
        let mut actions = actions.into_iter();
        while let Some(action) = actions.next() {
            // What was read is the first action's alone: gone with it if it
            // isn't sent, never another's.
            let read = context.take();
            let gone = (agent.and_then(|agent| self.agents.running.get(&agent)))
                .is_some_and(|slot| slot.agent.has_gone());
            if gone && self.act_on_gone(id, &action) {
                continue;
            }
            if self.refuses_images(id, agent, &action) {
                continue;
            }
            // The files it mentions are read first, off the loop, and it
            // and what follows wait.
            let (action, context) = match read {
                Some(context) => (action, context),
                None => match self.mentioned(id, action, &mut actions) {
                    Ok(mentioned) => mentioned,
                    Err(()) => return,
                },
            };
            // A session a branch left: closed, and the chat's own opened
            // once it is, if a message waits for it.
            if let Action::LetGo(session) = &action {
                self.let_branch_session_go(id, agent, session);
                continue;
            }
            let session = self
                .chat(id)
                .and_then(|chat| chat.session().map(str::to_owned));
            let skill_brief = self.skill_brief_for(id, &action, session.as_deref());
            // No answer comes to end a turn the agent took by itself.
            let woken =
                matches!(action, Action::Cancel) && self.chat(id).is_some_and(|chat| chat.woken());
            let slot = agent.and_then(|agent| self.agents.running.get_mut(&agent));
            match (action, slot, session) {
                (Action::Connect, _, _) => {
                    self.connect(id);
                    agent = self.agent_of(id);
                }
                (Action::Install, _, _) => self.install_agent(id),
                (Action::Prompt(text), Some(slot), Some(session)) => {
                    let request = text.words();
                    let words = super::skills::words(&[], skill_brief.as_deref(), &request);
                    slot.agent
                        .prompt(id, &session, (&words, &context), &text.images);
                }
                (Action::Briefed { role, text }, Some(slot), Some(session)) => {
                    let request = text.words();
                    let words = super::skills::words(&[&role], skill_brief.as_deref(), &request);
                    slot.agent
                        .prompt(id, &session, (&words, &context), &text.images);
                }
                (Action::Carry { text, from, to }, Some(_), Some(session)) => {
                    let uids = (self.chat_ref(id)).map(|chat| chat.turn_uids(from..to).to_vec());
                    let files = self
                        .agent_files
                        .log
                        .changed_in(id, &uids.unwrap_or_default());
                    let digest = self.chat(id).and_then(|chat| chat.digest(from, to, &files));
                    let slot = agent.and_then(|agent| self.agents.running.get_mut(&agent));
                    if let Some(slot) = slot {
                        let before: Vec<&str> = digest.iter().map(String::as_str).collect();
                        let request = text.words();
                        let words = super::skills::words(&before, skill_brief.as_deref(), &request);
                        slot.agent
                            .prompt(id, &session, (&words, &context), &text.images);
                    }
                }
                (Action::Cancel, Some(slot), Some(session)) => slot.agent.cancel(&session),
                (Action::Set { setting, value }, Some(slot), Some(session)) => {
                    slot.agent.set_setting(id, &session, &setting, &value);
                }
                (Action::StopTask(task), Some(slot), Some(session)) => {
                    slot.agent.stop_task(id, &session, &task);
                }
                (Action::Answer { request, option }, Some(slot), _) => {
                    slot.agent.answer_permission(&request, option.as_deref());
                }
                (Action::Elicited { request, result }, Some(slot), _) => {
                    slot.agent.answer(&request, Ok(result));
                }
                (Action::Permit { call, allow }, _, _) => self.permitted(call, allow),
                (Action::PermitChat { call }, _, _) => self.permitted_always(call),
                (Action::PermitMcp { call, answer }, _, _) => self.answered_mcp(call, answer),
                (Action::Browser(on), _, _) => self.browser_turned(id, on),
                (Action::Abandon, slot, _) => {
                    if let Some(slot) = slot {
                        slot.agent.abandon_session(id);
                    }
                    self.agents.held.retain(|&(held, _)| held != id);
                    self.agents.opening.remove(&id);
                    // Nor is the agent waited for, if it's being installed.
                    for waiting in self.agents.installing.values_mut() {
                        waiting.retain(|&waiting| waiting != id);
                    }
                }
                (Action::Retry, _, _) => {
                    self.retry_session(id);
                    agent = self.agent_of(id);
                }
                // The agent has gone, which the chat has heard or will.
                _ => {}
            }
            if woken {
                self.stop_woken(id);
            }
        }
        if let Some(agent) = agent {
            self.flush_agent(agent);
        }
    }

    /// The user stopped the turn the chat in `id`'s agent took by itself,
    /// and the agent was asked to stop: it ends as the agent says it has,
    /// if it says when it does, or at most [`WOKEN_STOP`] later; or else
    /// now, as no answer comes to end it.
    fn stop_woken(&mut self, id: TerminalId) {
        let Some(chat) = self.chat(id) else {
            return;
        };
        let again = chat.woken_stopping();
        if chat.stop_woken() {
            // Asking again doesn't put that off.
            if !again {
                self.agents.woken.insert(id, Instant::now() + WOKEN_STOP);
            }
        } else {
            self.agents.woken.remove(&id);
            self.prompt_answered(id, Ok(Answer::stopped(StopReason::Cancelled)), false);
        }
    }

    /// Carries out `action`, which the chat in `id` asked of its agent,
    /// which has gone, if it's one the agent would have to hear: it never
    /// would, so it's done at once, not once the agent's let go. Returns
    /// whether it was.
    fn act_on_gone(&mut self, id: TerminalId, action: &Action) -> bool {
        let Some(chat) = self.chat(id) else {
            return false;
        };
        match action {
            // The turn ends, and the next message waits for the agent to
            // go, then starts it again.
            Action::Prompt(_) | Action::Briefed { .. } | Action::Carry { .. } => {
                chat.disconnected(None);
            }
            Action::Set { .. } => chat.settings_changed(Err("its agent is stopping".to_owned())),
            Action::StopTask(task) => {
                chat.task_stop_answered(task, Err("its agent is stopping".to_owned()));
            }
            Action::Cancel => {
                chat.answered(Ok(agent_client_protocol_schema::v1::StopReason::Cancelled));
                self.settle_turn(id);
            }
            _ => return false,
        }
        self.collect_damage(id);
        true
    }

    /// Writes what's queued for agent `id`. If writing fails, it has gone,
    /// but it may still be running, and what it sends meanwhile is still
    /// read: from the end of the turn, then as it comes, until it exits
    /// and that's been read to the end, or until it's been gone too long.
    /// Nothing more is written to one that has gone.
    pub(super) fn flush_agent(&mut self, id: AgentId) {
        let Some(slot) = self.agents.running.get_mut(&id) else {
            return;
        };
        if slot.agent.has_gone() || !slot.agent.has_outgoing() {
            return;
        }
        if let Err(err) = slot.agent.flush() {
            log::info!(
                "{}: its input broke, so it has gone: {err}",
                slot.agent.name()
            );
            slot.agent.gone();
            self.queue_flood(Flood::Agent(id));
        }
    }

    /// Agent `id` has gone by itself, and what it sent has been read to
    /// the end, or as far as the parser's thread lets: it's let go once
    /// what it sent last has been parsed and taken in, or once that has
    /// taken too long (see [`crate::rpc::Inbox::gone`]), so its last words
    /// still reach its chats.
    fn agent_ended(&mut self, id: AgentId) {
        let Some(slot) = self.agents.running.get_mut(&id) else {
            return;
        };
        if slot.agent.gone() {
            self.agent_gone(id);
        } else {
            // Read again once the rest has been parsed, not before.
            self.unread.retain(|&unread| unread != Flood::Agent(id));
        }
    }

    /// When the next agent that has gone is let go however much of what
    /// it sent is still being parsed, or still coming, if one has gone.
    pub(super) fn next_gone_agent_due(&self) -> Option<Instant> {
        let gone = (self.agents.running.values())
            .filter_map(|slot| slot.agent.gone_due())
            .min();
        // Chats waiting for what was left of a stopped agent to go look
        // again soon: only while one waits.
        let waiting = (self.agents.held.iter())
            .any(|(_, name)| self.agents.named(name).is_none())
            .then(|| Instant::now() + GROUP_LOOK);
        gone.into_iter().chain(waiting).min()
    }

    /// Lets go the agents that went a while ago, whose last messages have
    /// taken too long to parse, or which something they started keeps
    /// writing for.
    pub(super) fn let_gone_agents_go(&mut self) {
        // Those waiting for what was left of a stopped agent, now it's
        // gone.
        let names: Vec<String> = (self.agents.held.iter())
            .map(|(_, name)| name.clone())
            .filter(|name| self.agents.named(name).is_none())
            .filter(|name| !self.groups.ending(&agent_group(name)))
            .collect();
        for name in names {
            self.ask_for_held(&name);
        }
        let now = Instant::now();
        let due: Vec<AgentId> = (self.agents.running.iter())
            .filter(|(_, slot)| slot.agent.gone_due().is_some_and(|due| due <= now))
            .map(|(&id, _)| id)
            .collect();
        for id in due {
            self.agent_ended(id);
        }
    }

    /// Reads what every agent whose stderr read budget ran out has written
    /// since, and queues those whose messages the parser's thread has
    /// parsed to be read at the end of the turn.
    pub(super) fn read_agents_unread(&mut self) {
        let unread: Vec<(AgentId, bool, bool)> = (self.agents.running.iter())
            .map(|(&id, slot)| (id, slot.agent.parsed(), slot.unread_errors))
            .filter(|&(_, parsed, errors)| parsed || errors)
            .collect();
        for (id, parsed, errors) in unread {
            if parsed {
                self.queue_flood(Flood::Agent(id));
            }
            if errors {
                self.read_agent_errors(id);
            }
        }
    }

    /// Reads what agent `id` wrote to stderr, as much as one read budget
    /// allows, so one that writes on and on can't hold up the loop.
    fn read_agent_errors(&mut self, id: AgentId) {
        if let Some(slot) = self.agents.running.get_mut(&id) {
            slot.unread_errors = slot.agent.read_errors(&mut self.buffer, OUTPUT_BUDGET);
            if slot.agent.needs_login() {
                self.agent_gone(id);
            }
        }
    }

    /// Reads what agent `id` sent, as `reading` says, and hands it to its
    /// chats, queueing it to be read again if there may be more.
    pub(super) fn read_agent(&mut self, id: AgentId, reading: Reading) {
        let Some(slot) = self.agents.running.get(&id) else {
            return;
        };
        // Its stdout's token is the first.
        let own = Some(slot.tokens[0]);
        if self.read_peer(reading, own, |daemon| daemon.read_agent_once(id)) {
            self.queue_flood(Flood::Agent(id));
        }
    }

    /// Reads what agent `id` sent, [`FIRST_LOOK`] bytes or a little more if
    /// there are that many, and hands it to its chats. Returns how many
    /// bytes it read, or `None` once it's no longer read: its output ended,
    /// or it has exited and there's nothing more to read. One that has
    /// only gone, as its input broke, is still running, and may write more
    /// after a pause.
    fn read_agent_once(&mut self, id: AgentId) -> Option<usize> {
        let slot = self.agents.running.get_mut(&id)?;
        let mut incoming = std::mem::take(&mut self.agents.incoming);
        let buffer = &mut self.buffer[..FIRST_LOOK];
        let read = slot.agent.read(buffer, FIRST_LOOK, &mut incoming);
        let name = slot.spec.name.clone();
        if slot.agent.needs_login() {
            self.agent_gone(id);
            self.agents.incoming = incoming;
            self.agents.incoming.clear();
            return None;
        }
        for message in incoming.drain(..) {
            self.receive_from_agent(id, &name, message);
        }
        self.agents.incoming = incoming;
        let more = read.as_ref().is_ok_and(|&read| read >= FIRST_LOOK);
        let exited = |slot: &AgentSlot| slot.agent.has_exited();
        if read.is_err() || (!more && self.agents.running.get(&id).is_some_and(exited)) {
            self.agent_ended(id);
            return None;
        }
        self.flush_agent(id);
        read.ok().filter(|_| self.agents.running.contains_key(&id))
    }

    /// Takes in what agent `name` said of its account's limits in `meta`,
    /// a `usage_update`'s about `session`: every chat of that agent shows
    /// the latest, as they're the account's, and the chat with `session`
    /// shows those heard from any other with what it says next.
    fn limits_heard(&mut self, name: &str, session: &str, meta: Option<&Meta>) {
        let limits = self.agents.limits.entry(name.to_owned()).or_default();
        let changed = limits.heard(meta);
        let limits = *limits;
        if changed {
            let others: Vec<TerminalId> = (self.terminals.iter_mut())
                .filter_map(|(&id, slot)| {
                    let chat = slot.terminal.chat()?;
                    (chat.agent() == name && chat.session() != Some(session)).then(|| {
                        chat.set_limits(limits);
                        id
                    })
                })
                .collect();
            for id in others {
                self.collect_damage(id);
            }
        }
        if let Some((_, chat)) = self.chat_in(name, session) {
            chat.set_limits(limits);
        }
    }

    /// Hands `update`, from agent `name` about `session`, to its chat.
    /// Returns the chat, if there is one.
    /// An agent that `tells` when it takes a turn by itself opens one only
    /// as it says so (see `chat/woken.rs`).
    fn session_updated(
        &mut self,
        (name, tells): (&str, bool),
        session: &str,
        mut update: SessionUpdate,
    ) -> Option<TerminalId> {
        let (id, chat) = self.chat_in(name, session)?;
        // The conversation so far, written long ago. A load that goes on
        // telling isn't slow to open: it's waited for as long again.
        if chat.loading() {
            chat.replay(update);
            self.context_history_changed(id);
            let wait = self.config.session_wait;
            if let Some(asked) = self.agents.opening.get_mut(&id) {
                let wait = if asked.fetching {
                    wait * FETCH_WAIT
                } else {
                    wait
                };
                asked.due = Instant::now() + wait;
            }
            return Some(id);
        }
        // The rest of a load the chat stopped waiting for.
        if chat.skipping() {
            return None;
        }
        // Before anything is made of it: see `writing_ended`.
        if chat.finishes_writing(&update) {
            self.writing_ended(id);
        }
        // Heard live, never from a conversation told again, which says how
        // things stood long ago.
        if let SessionUpdate::UsageUpdate(usage) = &update {
            self.agents.context.insert(name.to_owned(), usage.size);
            self.limits_heard(name, session, usage.meta.as_ref());
        }
        let images = self.chat(id)?.image_sources(&mut update);
        let chat = self.chat(id)?;
        if chat.said_while_idle(&update, tells) {
            return Some(id);
        }
        // The agent at work with no turn open took one by itself.
        if chat.wakes(&update, tells) {
            chat.wake(None);
            log::info!("chat {id}: its agent took a turn by itself");
        }
        let settings = matches!(update, SessionUpdate::ConfigOptionUpdate(_));
        // Looked for on PATH, so only for a failure, as for a turn's.
        let login = (HostedChat::says_it_failed(&update))
            .then(|| self.login_of(name))
            .flatten();
        let chat = self.chat(id)?;
        if let Some(wrote) = chat.update_as(update, login.as_ref()) {
            self.take_written(id, &wrote);
        }
        let chat = self.chat(id)?;
        // A mode the agent raised itself, put back as the user chose.
        let put_back = chat.take_put_back();
        if !put_back.is_empty() {
            self.act(id, put_back);
        }
        let chat = self.chat(id)?;
        if chat.woken() && !chat.woken_says_when_it_ends() {
            let quiet = Instant::now() + self.config.quiet_turn;
            self.agents.woken.insert(id, quiet);
        }
        if settings {
            self.note_settings(id);
        }
        if let Some((tool, sources)) = images
            && let Some(chat) = self.chat(id)
            && let Some(target) = chat.image_target(&tool)
        {
            let job = crate::tool_images::Job {
                target,
                sources,
                cwd: PathBuf::from(chat.working_directory()),
            };
            self.agents.images.submit(job, self.waker.clone());
        }
        Some(id)
    }

    /// The agent of the chat in `terminal` answered its message, as
    /// `result` says; it has `gone`, if so. Returns whether the chat took
    /// the answer: it's there, and connected to the agent, if that has
    /// gone.
    fn prompt_answered(
        &mut self,
        terminal: TerminalId,
        result: Result<Answer, Failure>,
        gone: bool,
    ) -> bool {
        let Some(chat) = (self.chat(terminal)).filter(|chat| !gone || chat.is_connected()) else {
            return false;
        };
        // A tool still running as the turn ends finishes with it, before
        // anything is made of the end: see `writing_ended`.
        if chat.writing() {
            self.writing_ended(terminal);
        }
        // Looked for on PATH, so only for a failure, which may be that no
        // one's signed in.
        let failed =
            result.is_err() || result.as_ref().is_ok_and(|answer| answer.failure.is_some());
        let login = (self.chat(terminal).filter(|_| failed))
            .map(|chat| chat.agent().to_owned())
            .and_then(|name| self.login_of(&name));
        let Some(chat) = self.chat(terminal) else {
            return false;
        };
        chat.answered_by(result, login.as_ref());
        // A turn stopped to go on in the mode the user chose goes on.
        let going_on = chat.take_put_back();
        if !going_on.is_empty() {
            self.act(terminal, going_on);
        }
        if self
            .agents
            .usage
            .after_message(&self.config.agents, self.waker.clone())
        {
            self.offer_usage();
        }
        self.settle_turn(terminal);
        true
    }

    #[expect(
        clippy::too_many_lines,
        reason = "dispatches ACP messages to their handlers"
    )]
    fn receive_from_agent(&mut self, agent: AgentId, name: &str, message: Incoming) {
        // What one that has gone still says of a turn is taken only by
        // chats still connected to it: one it has been let go by may be
        // waiting with its next message, as a turn of its own, which what
        // came late of the last must neither join nor end.
        let gone = (self.agents.running.get(&agent)).is_some_and(|slot| slot.agent.has_gone());
        let id = match message {
            Incoming::Session {
                terminal,
                result,
                loaded,
                forked,
            } => {
                if !self.session_opened((agent, name), terminal, result, (loaded, forked)) {
                    return;
                }
                terminal
            }
            Incoming::Listed { listing, result } => {
                return self.agent_listed((agent, name), listing, result);
            }
            Incoming::Probed { result } => {
                self.probed(agent, name, result);
                return;
            }
            Incoming::Late { terminal, session } => {
                return self.late_session((agent, name), terminal, session.as_deref());
            }
            Incoming::Settings { terminal, result } => {
                // A chat that moved to another agent since asked its last.
                let Some(chat) = self.chat(terminal).filter(|chat| chat.agent() == name) else {
                    return;
                };
                chat.settings_changed(result);
                let put_back = chat.take_put_back();
                self.note_settings(terminal);
                self.act(terminal, put_back);
                terminal
            }
            Incoming::Update { session, update } => {
                if gone
                    && (self.chat_in(name, &session)).is_none_or(|(_, chat)| !chat.is_connected())
                {
                    return;
                }
                if matches!(
                    &*update,
                    SessionUpdate::ToolCall(_) | SessionUpdate::ToolCallUpdate(_)
                ) && let Some((side, _)) = self
                    .chat_in(name, &session)
                    .filter(|(_, c)| c.side_parent().is_some())
                {
                    let _ = self.chat_action(side, clackatoo_protocol::ChatAction::Stop);
                    if let Some(chat) = self.chat(side) {
                        chat.notify("The provider attempted a tool call. This context-only side answer was stopped.".into());
                    }
                    self.collect_damage(side);
                    return;
                }
                let tells =
                    (self.agents.running.get(&agent)).is_some_and(|slot| slot.agent.tells_turns());
                let Some(id) = self.session_updated((name, tells), &session, *update) else {
                    return;
                };
                id
            }
            Incoming::ReadFile {
                session,
                request,
                path,
                line,
                limit,
            } => {
                self.read_for_agent((agent, name), &session, &request, &path, (line, limit));
                return;
            }
            Incoming::WriteFile {
                session,
                request,
                path,
                content,
            } => {
                self.write_for_agent((agent, name), &session, &request, &path, &content);
                return;
            }
            Incoming::Closed { terminal } => return self.parked_session_ended(terminal, name),
            Incoming::Steered {
                terminal,
                message,
                result,
            } => {
                let Some(chat) = self.chat(terminal).filter(|c| c.agent() == name) else {
                    return;
                };
                chat.steered(message, result);
                terminal
            }
            Incoming::Answered { terminal, result } => {
                // Failed as the process it ran the chat's session in
                // stopped: it's opened again, and a turn goes on there.
                let failed = (result.as_ref()).map_or(true, |answer| answer.failure.is_some());
                if failed && !gone && self.session_process_gone(terminal) {
                    self.lose_session_process(terminal);
                    if self
                        .chat_ref(terminal)
                        .is_some_and(|chat| !chat.is_connected())
                    {
                        return;
                    }
                }
                if !self.prompt_answered(terminal, result, gone) {
                    return;
                }
                terminal
            }
            Incoming::Task { session, task } => {
                let Some((id, chat)) = self.chat_in(name, &session) else {
                    return;
                };
                // A load tells of tasks that ended long ago, and those
                // going then went with the process that ran them; and what
                // one that has gone says, the chat has stopped listening
                // for.
                if chat.loading() || chat.skipping() || (gone && !chat.is_connected()) {
                    return;
                }
                let ended = chat.task_said(task);
                // The agent says when the turn it took ends: no quiet ends it.
                if chat.woken_says_when_it_ends() && !chat.woken_stopping() {
                    self.agents.woken.remove(&id);
                }
                if let Some(ended) = ended {
                    self.agents.woken.remove(&id);
                    self.prompt_answered(id, Ok(Answer::stopped(ended)), false);
                }
                id
            }
            Incoming::ToolResults { session, results } => {
                let Some((id, chat)) = self.chat_in(name, &session) else {
                    return;
                };
                if chat.loading() || chat.skipping() || (gone && !chat.is_connected()) {
                    return;
                }
                chat.tool_results(results);
                id
            }
            Incoming::TaskStopped {
                terminal,
                task,
                result,
            } => {
                let Some(chat) = self.chat(terminal).filter(|c| c.agent() == name) else {
                    return;
                };
                chat.task_stop_answered(&task, result);
                terminal
            }
            Incoming::Permission {
                session,
                request,
                tool,
                options,
                unknown,
            } => {
                self.provider_permission(
                    super::permissions::ProviderRequest {
                        agent,
                        name: name.to_owned(),
                        session,
                        request,
                        tool,
                        options,
                        unknown,
                    },
                    None,
                );
                return;
            }
            Incoming::Elicit { request, asked } => {
                let asked = *asked;
                if self
                    .chat_in(name, &asked.session)
                    .is_some_and(|(_, c)| c.side_parent().is_some())
                {
                    if let Some(slot) = self.agents.running.get_mut(&agent) {
                        slot.agent
                            .answer(&request, Ok(serde_json::json!({"action":"decline"})));
                    }
                    return;
                }
                let shown = (self.chat_in(name, &asked.session))
                    .and_then(|(id, chat)| chat.elicit(request.clone(), asked).then_some(id));
                let Some(id) = shown else {
                    // No chat to show it in, one told again, or too many
                    // waiting: no, at once.
                    if let Some(slot) = self.agents.running.get_mut(&agent) {
                        slot.agent
                            .answer(&request, Ok(serde_json::json!({ "action": "decline" })));
                    }
                    return;
                };
                id
            }
            Incoming::TooBig { session } => {
                let Some((id, chat)) = self.chat_in(name, &session) else {
                    return;
                };
                chat.too_big();
                id
            }
            Incoming::Cancelled { request } => {
                let withdrawn = (self.terminals.iter_mut()).find_map(|(&id, slot)| {
                    let chat = slot.terminal.chat()?;
                    (chat.agent() == name && chat.withdraw_request(&request)).then_some(id)
                });
                let Some(id) = withdrawn else {
                    return;
                };
                // The protocol has a request answered even once cancelled:
                // the agent waits for that.
                if let Some(slot) = self.agents.running.get_mut(&agent) {
                    slot.agent
                        .answer(&request, Err((-32800, "Request cancelled".to_owned())));
                }
                id
            }
            Incoming::Completed { id: link } => {
                let done = (self.terminals.iter_mut()).find_map(|(&id, slot)| {
                    let chat = slot.terminal.chat().filter(|chat| chat.agent() == name)?;
                    chat.link_done(&link).map(|request| (id, request))
                });
                let Some((id, request)) = done else {
                    return;
                };
                // The user never opened it: it's done with all the same.
                if let Some(slot) = self.agents.running.get_mut(&agent) {
                    slot.agent
                        .answer(&request, Ok(serde_json::json!({ "action": "cancel" })));
                }
                id
            }
        };
        self.schedule_compaction(id);
        self.collect_damage(id);
    }

    /// Agent `agent`, called `name`, made or opened the session the chat
    /// in `terminal` asked for, or couldn't: one opened again told again
    /// as it went if `loaded`. Returns whether that chat is still there,
    /// with that agent, to hear of it.
    fn session_opened(
        &mut self,
        (agent, name): (AgentId, &str),
        terminal: TerminalId,
        result: Result<Opened, Refused>,
        (loaded, forked): (bool, bool),
    ) -> bool {
        // Looked for on PATH, so only when it's needed.
        let login = (result.as_ref().err())
            .filter(|refused| refused.login)
            .and_then(|_| self.login_hint(agent));
        if self.chat(terminal).is_none_or(|chat| chat.agent() != name) {
            // The chat closed while its session was being made, or moved
            // to another agent, whose session it may be waiting for now.
            if let (Ok(opened), Some(slot)) = (result, self.agents.running.get_mut(&agent))
                && !opened.session.is_empty()
            {
                slot.agent.close_session(&opened.session);
            }
            self.stop_if_unneeded(agent);
            return false;
        }
        self.agents.opening.remove(&terminal);
        let native = self
            .agents
            .running
            .get(&agent)
            .is_some_and(|s| s.agent.can_steer());
        let unheld = (result.as_ref().ok()).and_then(|opened| self.unheld(terminal, opened));
        if let (Some(why), Ok(opened)) = (&unheld, &result) {
            log::info!("chat {terminal}: {why}");
            if let Some(slot) = self.agents.running.get_mut(&agent)
                && !opened.session.is_empty()
            {
                slot.agent.close_session(&opened.session);
            }
        }
        let Some(chat) = self.chat(terminal) else {
            return false;
        };
        match result {
            Ok(_) if let Some(why) = unheld => chat.failed_to_connect(&why),
            Ok(opened) => {
                chat.set_native_steering(native);
                chat.fork_answered(forked);
                chat.opened_again(loaded);
                let actions = chat.connected(opened);
                self.act(terminal, actions);
                self.note_settings(terminal);
                // Its session may be a new one, leaving the one before a
                // branch: the start page leaves out that one, and lists
                // this, a branch once, gone on with.
                self.note_branches(terminal);
                self.keep_soon();
            }
            // The agent can't keep its own MCP servers out: the session
            // the chat had is kept, for one that can.
            Err(refused) if refused.mcp => self.mcp_refused(terminal, agent, name),
            // The session is open in another of the agent's clients: it's
            // still there, so no new one is made in its place.
            Err(refused) if refused.in_use => {
                let why = crate::chat::failure::in_use(chat.agent_title());
                chat.failed_to_connect(&why);
            }
            // A branch's session couldn't be forked: it's a new one, told
            // the conversation as a digest.
            Err(refused) if chat.fork_failed() => {
                log::info!(
                    "chat {terminal}: its session couldn't be forked: {}",
                    refused.message
                );
                self.connect(terminal);
            }
            // The session it had is gone, as one closed long ago may be: it
            // starts a new one, which hears the whole conversation.
            Err(refused) if !refused.login && chat.session().is_some() => {
                log::info!("chat {terminal}: its session is gone: {}", refused.message);
                chat.load_failed(&refused.message);
                chat.session_lost();
                self.connect(terminal);
            }
            Err(refused) => chat.failed_to_connect(&login.unwrap_or(refused.message)),
        }
        true
    }

    /// Agent `agent`, called `name`, answered a request for a session for
    /// the chat in `terminal`, which stopped waiting for it, or asked
    /// again: a load it was telling has been told, and the chat, if it
    /// waited for that to ask for its session again, asks now. A session
    /// made or opened after all, `session`, is closed, unless the chat
    /// holds it, as a session it asked to open again, and may be asking
    /// for again now. An agent that can't close sessions keeps it until it
    /// stops: ACP has no other way to end one.
    fn late_session(
        &mut self,
        (agent, name): (AgentId, &str),
        terminal: TerminalId,
        session: Option<&str>,
    ) {
        let ours = self.chat(terminal).filter(|chat| chat.agent() == name);
        if ours.is_some_and(HostedChat::load_answered) {
            self.connect(terminal);
            self.collect_damage(terminal);
        }
        let Some(session) = session else {
            return self.stop_if_unneeded(agent);
        };
        let held = (self.chat(terminal))
            .is_some_and(|chat| chat.agent() == name && chat.session() == Some(session));
        if held {
            return;
        }
        log::info!(
            "chat {terminal}: closing session {session}, which came after it was given up on"
        );
        if let Some(slot) = self.agents.running.get_mut(&agent) {
            slot.agent.close_session(session);
        }
        self.stop_if_unneeded(agent);
    }

    /// Answers agent `agent`'s request about a file: with its result, or
    /// an error code and why.
    pub(super) fn agent_answer(
        &mut self,
        agent: AgentId,
        request: &serde_json::Value,
        result: Result<serde_json::Value, (i64, String)>,
    ) {
        if let Some(slot) = self.agents.running.get_mut(&agent) {
            slot.agent.answer(request, result);
        }
        self.flush_agent(agent);
    }

    /// How to log in to the agent called `name`, if it's one clackatoo
    /// knows how to log in to: as it runs, or else as it's set up now.
    fn login_of(&self, name: &str) -> Option<agents::Login> {
        let running = (self.agents.running.values()).find(|slot| slot.spec.name == name);
        let spec = running.map_or_else(|| self.agent_spec(name), |slot| slot.spec.clone());
        let path = self.config.agents.login_path();
        agents::login_command(&spec, self.config.agents.dir.as_deref(), &path)
    }

    /// Answers [`ChatAction::Remedy`](clackatoo_protocol::ChatAction::Remedy):
    /// does what chat `id`'s turn `turn` failed asking for, as its end's
    /// `remedy` says, in a new tab of the chat's workspace, in the chat's
    /// folder. Signing in runs the agent's login command, from clackatoo's
    /// own table of agents, never anything the agent said, as its program
    /// and arguments with no shell; a new chat has the same agent, tools,
    /// Task tool and browser. Refused unless the turn is the chat's last,
    /// failed with a remedy, and the chat waits for a message or couldn't
    /// start.
    pub(super) fn remedy_chat(&mut self, id: TerminalId, turn: u32) -> Result<Response, Error> {
        let chat = self.chat_ref(id).ok_or(Error::NotAChat(id))?;
        let remedy = chat.remedy(turn).map_err(Error::Other)?;
        let (agent, title, cwd, tools, task, browser, size) = (
            chat.agent().to_owned(),
            chat.agent_title().to_owned(),
            chat.working_directory().to_owned(),
            chat.tools(),
            chat.task(),
            chat.browser(),
            chat.size(),
        );
        let workspaces = self.workspaces.get();
        let workspace = (workspaces.pane_showing(id))
            .and_then(|pane| Some(workspaces.find_pane(pane)?.0.id))
            .ok_or_else(|| Error::Other("The chat isn't in a pane to open a tab beside.".into()))?;
        let mut new_chat = false;
        let terminal = match remedy {
            Remedy::SignIn => {
                let command = (self.login_of(&agent))
                    .ok_or_else(|| format!("clackatoo doesn't know how to sign in to {title}."))
                    .and_then(|login| {
                        let program = login.said.first().cloned().unwrap_or_default();
                        login
                            .run
                            .ok_or_else(|| format!("{program} isn't installed here."))
                    })
                    .map_err(Error::Other)?;
                log::info!("chat {id}: signing in to {agent} in a new tab");
                PaneTerminal::New(NewTerminal {
                    size,
                    command: Some(command),
                    cwd: Some(cwd),
                    record_to: None,
                })
            }
            Remedy::NewChat => {
                log::info!("chat {id}: a new chat with {agent}, as its last turn hit the limit");
                new_chat = true;
                PaneTerminal::Agent(NewAgent {
                    size,
                    cwd: Some(cwd),
                    agent: Some(agent),
                    tools,
                    task,
                    browser,
                    model: None,
                    resume: None,
                })
            }
        };
        // As many may work under the new chat as under this one, not more,
        // as for a copy (see `fork_chat`).
        let subagents = self.subagents_cap(id);
        let made = self.new_tab(workspace, terminal)?;
        let new = match &made {
            Response::PaneCreated(pane) if new_chat => (self.workspaces.get().find_pane(*pane))
                .and_then(|(.., found)| found.content.terminal()),
            _ => None,
        };
        if let Some(new) = new
            && let Some(chat) = self.chat(new)
        {
            chat.set_subagents(subagents);
            self.collect_damage(new);
        }
        Ok(made)
    }

    /// What to tell a chat whose agent `agent` needs logging in to, if
    /// the agent is one clackatoo knows how to log in to.
    fn login_hint(&self, agent: AgentId) -> Option<String> {
        let slot = self.agents.running.get(&agent)?;
        let path = self.config.agents.login_path();
        let login = agents::login_command(&slot.spec, self.config.agents.dir.as_deref(), &path)?;
        Some(format!(
            "no one's signed in to it. Sign in with `{}` in a terminal, then send a \
             message.",
            login.said.join(" ")
        ))
    }

    /// Agent `id` has gone: its chats hear, and open their sessions again
    /// when they're next needed. One that stopped before it started says
    /// why, as far as its last words on stderr do.
    fn agent_gone(&mut self, id: AgentId) {
        let Some(slot) = self.agents.running.get_mut(&id) else {
            return;
        };
        // What it said last, which its stdout closing may come before: to
        // the end, or as much as a read budget allows, if something it
        // started holds its stderr open and writes on.
        slot.agent.read_errors(&mut self.buffer, OUTPUT_BUDGET);
        let name = slot.spec.name.clone();
        let needs_login = slot.agent.needs_login();
        let why = (!slot.agent.started()).then(|| slot.agent.last_errors());
        let why = if needs_login {
            self.login_hint(id)
        } else {
            why.map(|why| why.unwrap_or_else(|| "it said nothing".to_owned()))
        };
        let stopped = why.as_deref().map_or_else(
            || "it stopped".to_owned(),
            |why| format!("it stopped, saying: {why}"),
        );
        self.fail_listings(&name, &stopped);
        // Nothing can talk to what it started now, such as the Claude Code
        // its adapter ran, which would otherwise go on with the session as
        // the next message starts the agent again on it: its group is told
        // to stop at once. Only this agent's: another of its name started
        // since has a group of its own.
        self.kill_agent(id);
        let mut chats = Vec::new();
        let held = &self.agents.held;
        for (&id, slot) in &mut self.terminals {
            // Those waiting for it to go never asked it for anything.
            if let Some(chat) = slot.terminal.chat()
                && chat.agent() == name
                && !held
                    .iter()
                    .any(|(held, agent)| *held == id && *agent == name)
            {
                // Having started, it stopped by itself: what it was
                // answering goes on, once it's started again.
                let goes_on = match why.as_deref() {
                    Some(why) => {
                        chat.disconnected(Some(why));
                        false
                    }
                    None => chat.agent_died(),
                };
                chats.push((id, goes_on));
            }
        }
        for (id, goes_on) in chats {
            self.agents.opening.remove(&id);
            if goes_on {
                log::info!("chat {id}: starting {name} again, to go on with its turn");
                self.connect(id);
            }
            self.collect_damage(id);
        }
        // Asked for its settings, it never said.
        if self.agents.learning.remove(&name).is_some() {
            let why = why.unwrap_or_else(|| "it stopped".to_owned());
            self.agents
                .unlearned
                .insert(name.clone(), (why, Instant::now()));
            self.offer_providers(None);
        }
        self.ask_for_held(&name);
    }

    /// The chats waiting for the agent called `name` to go, now it has,
    /// that are still waiting: those it was let go for.
    fn take_held(&mut self, name: &str) -> Vec<TerminalId> {
        let (held, others): (Vec<_>, Vec<_>) = std::mem::take(&mut self.agents.held)
            .into_iter()
            .partition(|(_, agent)| agent == name);
        self.agents.held = others;
        let mut waiting = Vec::new();
        for (id, _) in held {
            // One that moved to another agent since waits for that one.
            let chat = self.chat(id).filter(|chat| chat.agent() == name);
            if chat.is_some_and(HostedChat::agent_went) {
                waiting.push(id);
            }
            self.collect_damage(id);
        }
        waiting
    }

    /// The chats waiting for the agent called `name` to go ask a new one
    /// for their session, now it has, and send what they hold once it's
    /// open. If it fails to start, they say why.
    fn ask_for_held(&mut self, name: &str) {
        for id in self.take_held(name) {
            log::info!("chat {id}: asking {name} again, now the one that was going has gone");
            self.connect(id);
        }
    }

    /// Stops agent `id` if nothing needs it: no chat talks to it, and it's
    /// making no session.
    fn stop_if_unneeded(&mut self, id: AgentId) {
        let Some(slot) = self.agents.running.get(&id) else {
            return;
        };
        let name = slot.spec.name.clone();
        let busy = slot.agent.waiting().next().is_some() || slot.agent.probing();
        let talked_to = (self.terminals.values())
            .any(|slot| matches!(&slot.terminal, Hosted::Chat(chat) if chat.agent() == name));
        if busy || talked_to {
            self.flush_agent(id);
        } else {
            self.stop_agent(id);
        }
    }

    // --- Moving between agents ----------------------------------------------

    /// Moves the chat in `id` to the agent called `name`, on `model`, as
    /// its user asked: its session with the agent it leaves is closed,
    /// and that agent stopped if no chat talks to it now, and it gets a
    /// session with the new one. Asked for the agent it has, it changes
    /// the model instead.
    pub(super) fn switch_chat(
        &mut self,
        id: TerminalId,
        name: &str,
        model: Option<String>,
        budget: usize,
    ) {
        let spec = self.agent_spec(name);
        let known = self.agents.settings.get(name).cloned();
        // At most a quarter of its context, if it's said how big that is.
        let context = (self.agents.context.get(name)).map_or(usize::MAX, |size| {
            usize::try_from(size / 4).unwrap_or(usize::MAX)
        });
        let budget = budget.min(crate::handoff::MOST).min(context);
        let Some(chat) = self.chat(id) else { return };
        if chat.agent() == name {
            // The same agent: only the model changes, as in the menu.
            let setting = (chat.agent_settings().into_iter())
                .find(|setting| setting.kind == SettingKind::Model);
            if let (Some(setting), Some(value)) = (setting, model) {
                let actions = chat.act(clackatoo_protocol::ChatAction::Set {
                    setting: setting.id,
                    value,
                });
                self.act(id, actions);
            }
            return;
        }
        let Some((old, session)) = chat.switch(&spec, model, known.as_deref(), budget) else {
            return;
        };
        log::info!("chat {id} moved from {old} to {name}");
        let left_forms = chat.take_left_forms();
        // It no longer waits for the agent it left to go.
        self.agents.held.retain(|&(held, _)| held != id);
        // An install of the agent it left no longer has it waiting.
        for waiting in self.agents.installing.values_mut() {
            waiting.retain(|&waiting| waiting != id);
        }
        if let Some(agent) = self.agents.named(&old) {
            if let Some(slot) = self.agents.running.get_mut(&agent) {
                // What it asked the user is answered as cancelled, as
                // stopping answers it.
                for request in &left_forms {
                    slot.agent
                        .answer(request, Ok(serde_json::json!({ "action": "cancel" })));
                }
                // A session it was still waiting for from the old agent
                // is closed once it comes, and never heard of.
                slot.agent.abandon_session(id);
                if let Some(session) = session {
                    slot.agent.close_session(&session);
                }
            }
            self.flush_agent(agent);
            self.stop_if_unneeded(agent);
        }
        self.offer_providers(Some(id));
        self.connect(id);
    }

    /// Notes the settings the chat in `id`'s agent gives, for every chat
    /// to offer its models: if they've changed, chats are told.
    fn note_settings(&mut self, id: TerminalId) {
        let Some(chat) = self.chat(id) else { return };
        let (name, settings) = (chat.agent().to_owned(), chat.agent_settings());
        if settings.is_empty() || self.agents.settings.get(&name) == Some(&settings) {
            return;
        }
        let models = |settings: Option<&Vec<Setting>>| {
            settings
                .and_then(|settings| model_choices(settings))
                .map(<[clackatoo_protocol::SettingChoice]>::to_vec)
        };
        let changed = models(self.agents.settings.get(&name)) != models(Some(&settings));
        self.agents.unlearned.remove(&name);
        self.agents.settings.insert(name, settings);
        if changed {
            self.offer_providers(None);
        }
    }

    /// Notes the settings each chat has, and had with other agents, as
    /// they come through an upgrade, and tells every chat what other
    /// agents it could move to.
    pub(super) fn learn_from_chats(&mut self) {
        for slot in self.terminals.values() {
            let Hosted::Chat(chat) = &slot.terminal else {
                continue;
            };
            let settings = std::iter::once((chat.agent().to_owned(), chat.agent_settings())).chain(
                (chat.parked().iter())
                    .map(|parked| (parked.agent.clone(), parked.settings.clone())),
            );
            for (name, settings) in settings {
                if !settings.is_empty() {
                    self.agents.settings.entry(name).or_insert(settings);
                }
            }
        }
        self.offer_providers(None);
    }

    pub(super) fn refresh_usage(&mut self, force: bool) {
        self.agents
            .usage
            .refresh(&self.config.agents, force, self.waker.clone());
        self.offer_usage();
    }

    fn offer_usage(&mut self) {
        let reports = self.agents.usage.reports.clone();
        let mut changed = Vec::new();
        for (&id, slot) in &mut self.terminals {
            if let Some(chat) = slot.terminal.chat() {
                chat.set_provider_usage(reports.clone());
                changed.push(id);
            }
        }
        for id in changed {
            self.collect_damage(id);
        }
    }

    /// Tells the chat in `id`, or every chat, which other agents it could
    /// move to, and their models, as far as they're known.
    fn offer_providers(&mut self, only: Option<TerminalId>) {
        let offered = self.providers();
        let mut told = Vec::new();
        for (&id, slot) in &mut self.terminals {
            if only.is_some_and(|only| only != id) {
                continue;
            }
            let Some(chat) = slot.terminal.chat() else {
                continue;
            };
            let others = (offered.iter())
                .filter(|provider| provider.agent != chat.agent())
                .cloned()
                .collect();
            chat.set_providers(others);
            chat.set_provider_usage(self.agents.usage.reports.clone());
            told.push(id);
        }
        for id in told {
            self.collect_damage(id);
        }
    }

    /// Every agent, and its models, as far as they're known.
    fn providers(&self) -> Vec<Provider> {
        (self.config.agents.all().into_iter())
            .map(|spec| {
                let name = spec.name.as_str();
                let models = if !self.config.agents.installed(&spec) {
                    ProviderModels::NotInstalled
                } else if self.agents.learning.contains_key(name) {
                    ProviderModels::Learning
                } else if let Some(choices) =
                    (self.agents.settings.get(name)).and_then(|settings| model_choices(settings))
                {
                    ProviderModels::Known(choices.to_vec())
                } else if let Some((why, _)) = self.agents.unlearned.get(name) {
                    ProviderModels::Failed(why.clone())
                } else {
                    ProviderModels::Unknown
                };
                Provider {
                    agent: spec.name,
                    title: spec.title,
                    models,
                }
            })
            .collect()
    }

    /// Asks each other agent the chat in `id` could move to, that's
    /// installed and whose models aren't known, for its settings, with a
    /// session made only for that, in the chat's directory.
    pub(super) fn learn_models(&mut self, id: TerminalId) {
        let Some(chat) = self.chat(id) else { return };
        let (cwd, own) = (chat.working_directory().to_owned(), chat.agent().to_owned());
        let mut asked = false;
        for spec in self.config.agents.all() {
            let name = spec.name.clone();
            let known = (self.agents.settings.get(&name))
                .is_some_and(|settings| model_choices(settings).is_some());
            let lately = (self.agents.unlearned.get(&name))
                .is_some_and(|(_, asked)| asked.elapsed() < ASK_AGAIN);
            if name == own
                || known
                || lately
                || self.agents.learning.contains_key(&name)
                || !self.config.agents.installed(&spec)
            {
                continue;
            }
            let agent = if let Some(agent) = self.agents.named(&name) {
                agent
            } else {
                let Start::Ready { command, .. } = self.start_for(&spec) else {
                    continue;
                };
                match self.start_agent(spec, command) {
                    Ok(agent) => agent,
                    Err(err) => {
                        (self.agents.unlearned).insert(name, (err.to_string(), Instant::now()));
                        asked = true;
                        continue;
                    }
                }
            };
            if matches!(name.as_str(), "claude" | "codex")
                && self
                    .agents
                    .running
                    .get(&agent)
                    .is_some_and(|slot| slot.agent.started() && !slot.agent.managed_mcp_control())
            {
                self.agents.unlearned.insert(name,("Install the bundled adapter to probe models without provider-managed MCP servers.".into(),Instant::now()));
                asked = true;
                continue;
            }
            log::info!("asking {name} for its models");
            if let Some(slot) = self.agents.running.get_mut(&agent) {
                slot.agent
                    .probe(&cwd, self.config.agents.configured.native_plugins(&name));
            }
            self.flush_agent(agent);
            self.agents.unlearned.remove(&name);
            self.agents.learning.insert(name, Instant::now());
            asked = true;
        }
        if asked {
            self.offer_providers(None);
        }
    }

    /// Agent `agent`, called `name`, made the session it was asked for to
    /// learn its settings, or couldn't: its settings are noted, and the
    /// session closed, and the agent stopped if nothing else needs it.
    fn probed(&mut self, agent: AgentId, name: &str, result: Result<Opened, Refused>) {
        // Given up on already, it's said after all.
        self.agents.learning.remove(name);
        match result {
            Ok(opened) => {
                let settings = settings_of(opened.settings.as_deref().unwrap_or_default());
                self.agents.unlearned.remove(name);
                self.agents.settings.insert(name.to_owned(), settings);
                if let Some(slot) = self.agents.running.get_mut(&agent)
                    && !opened.session.is_empty()
                {
                    slot.agent.close_session(&opened.session);
                }
            }
            Err(refused) => {
                let why = if refused.login {
                    self.login_hint(agent).unwrap_or(refused.message)
                } else {
                    refused.message
                };
                (self.agents.unlearned).insert(name.to_owned(), (why, Instant::now()));
            }
        }
        self.stop_if_unneeded(agent);
        self.offer_providers(None);
    }

    /// Starts the agents whose installs have ended, gives up on those
    /// asked for their models that haven't said in time, tells chats whose
    /// sessions are slow to open, and lets idle sessions go.
    pub(super) fn agent_chores(&mut self) {
        if self.agents.usage.take() {
            self.offer_usage();
        }
        self.take_settled();
        for done in self.agents.images.take() {
            let id = done.target.terminal;
            if let Some(chat) = self.chat(id)
                && chat.tool_originals(&done.target, done.images)
            {
                self.collect_damage(id);
            }
        }
        self.take_agent_installs();
        self.take_mentions();
        self.time_out_probes();
        self.time_out_sessions();
        self.time_out_listings();
        self.park_idle();
        self.end_quiet_turns();
    }

    /// Ends the turns agents took by themselves, without saying when they
    /// end, once they've been quiet a while with no tool running. Cheap
    /// when none is due.
    fn end_quiet_turns(&mut self) {
        let now = Instant::now();
        if self
            .agents
            .woken
            .values()
            .min()
            .is_none_or(|due| *due > now)
        {
            return;
        }
        let due: Vec<TerminalId> = (self.agents.woken.iter())
            .filter(|(_, due)| **due <= now)
            .map(|(&chat, _)| chat)
            .collect();
        for id in due {
            self.agents.woken.remove(&id);
            let Some(chat) = self.chat(id).filter(|chat| chat.woken()) else {
                continue;
            };
            if chat.woken_stopping() {
                log::info!("chat {id}: its agent didn't say the turn it was asked to stop ended");
                if self.prompt_answered(id, Ok(Answer::stopped(StopReason::Cancelled)), false) {
                    self.collect_damage(id);
                }
                continue;
            }
            if chat.woken_says_when_it_ends() {
                continue;
            }
            if chat.tool_running() {
                let quiet = now + self.config.quiet_turn;
                self.agents.woken.insert(id, quiet);
                continue;
            }
            log::info!("chat {id}: the turn its agent took by itself has gone quiet");
            if self.prompt_answered(id, Ok(Answer::stopped(StopReason::EndTurn)), false) {
                self.collect_damage(id);
            }
        }
    }

    /// When the next chat waiting for its session is to be told its agent
    /// is slow to open it.
    fn next_session_due(&self) -> Option<Instant> {
        (self.agents.opening.values()).map(|asked| asked.due).min()
    }

    /// Tells each chat whose agent hasn't opened its session in a while
    /// that it hasn't, and why it may not have, offering to start it again
    /// or to stop. It's told once for each time it asks; it goes on
    /// waiting, as a slow agent may still answer. Cheap when none is due.
    fn time_out_sessions(&mut self) {
        let now = Instant::now();
        if self.next_session_due().is_none_or(|due| due > now) {
            return;
        }
        let late: Vec<(TerminalId, Asked)> = (self.agents.opening.iter())
            .filter(|(_, asked)| asked.due <= now)
            .map(|(&chat, &asked)| (chat, asked))
            .collect();
        for (id, asked) in late {
            self.agents.opening.remove(&id);
            if !self.chat(id).is_some_and(|chat| chat.is_opening()) {
                continue;
            }
            let why = self.why_slow(id, asked.due - asked.at, asked.fetching);
            log::info!("chat {id}: {why}");
            if let Some(chat) = self.chat(id) {
                chat.slow_to_open(why);
            }
            self.collect_damage(id);
        }
    }

    /// What to tell the chat in `id` whose agent hasn't opened its session
    /// in `waited`: that it hasn't started, if it hasn't answered the
    /// daemon at all, as through `npx`, if `fetching`, it may be fetched
    /// still; else what it may be waiting on to open it.
    fn why_slow(&mut self, id: TerminalId, waited: Duration, fetching: bool) -> String {
        let started = (self.agent_of(id))
            .and_then(|agent| self.agents.running.get(&agent))
            .is_some_and(|slot| slot.agent.started());
        let Some(chat) = self.chat(id) else {
            return String::new();
        };
        let (name, title) = (chat.agent().to_owned(), chat.node().agent.clone());
        let waited = took(waited);
        if started {
            let hint = agents::stuck_hint(&name, &self.config.home);
            format!("{title} hasn't opened its session in {waited}. {hint}")
        } else if fetching {
            format!(
                "{title} hasn't started in {waited}. It runs through npx, which may still be \
                 fetching it."
            )
        } else {
            format!("{title} hasn't started in {waited}: it hasn't answered clackatoo at all yet.")
        }
    }

    /// Starts the agent of the chat in `id` again, and asks again for the
    /// session the chat waits for, as its user asked, the agent being slow
    /// to open it. The old process is stopped firmly, as one stuck may
    /// never end by itself. Every other chat waiting for a session from it
    /// asks again too, as does one that let its session go with a message
    /// waiting; the rest open theirs again with their next message. If
    /// another chat is in the middle of a turn with it, which starting it
    /// again would cut off, it's only asked again.
    fn retry_session(&mut self, id: TerminalId) {
        self.agents.opening.remove(&id);
        let Some(agent) = self.agent_of(id) else {
            return self.connect(id);
        };
        let name = self.chat(id).map(|chat| chat.agent().to_owned());
        let Some(name) = name else { return };
        let busy = (self.terminals.iter()).any(|(&other, slot)| {
            other != id
                && matches!(&slot.terminal, Hosted::Chat(chat)
                    if chat.agent() == name && chat.is_connected() && chat.is_answering())
        });
        let Some(slot) = self.agents.running.get_mut(&agent) else {
            return;
        };
        if busy {
            log::info!("chat {id}: asking {name} again, as another chat is busy with it");
            slot.agent.abandon_session(id);
            if let Some(chat) = self.chat(id) {
                chat.asked_again();
            }
            self.connect(id);
            return;
        }
        log::info!("chat {id}: starting {name} again, as it's slow to open a session");
        self.restart_agent(agent, &name);
    }

    /// Stops agent `agent`, called `name`, firmly, for a new one to start
    /// in its place: each chat with it hears, and those that must ask for
    /// a session now do, of the new process. Returns those.
    fn restart_agent(&mut self, agent: AgentId, name: &str) -> Vec<TerminalId> {
        self.kill_agent(agent);
        // Those waiting for it to go ask the new one below, as those
        // waiting for a session from it do.
        self.take_held(name);
        // Asked for its models, it's asked again when the menu next opens.
        if self.agents.learning.remove(name).is_some() {
            self.offer_providers(None);
        }
        let mut chats = Vec::new();
        for (&chat_id, slot) in &mut self.terminals {
            if let Some(chat) = slot.terminal.chat()
                && chat.agent() == name
            {
                chats.push((chat_id, chat.agent_restarted()));
            }
        }
        let mut asked = Vec::new();
        for (chat, ask) in chats {
            self.agents.opening.remove(&chat);
            if ask {
                self.connect(chat);
                asked.push(chat);
            }
            self.collect_damage(chat);
        }
        asked
    }

    /// The session the chat `terminal` let go with the agent `name` has
    /// ended: it opens it again if a message came meanwhile.
    /// A chat that moved to another agent since isn't waiting.
    fn parked_session_ended(&mut self, terminal: TerminalId, name: &str) {
        let Some(chat) = self.chat(terminal).filter(|chat| chat.agent() == name) else {
            return;
        };
        let actions = chat.session_closed();
        self.act(terminal, actions);
        self.collect_damage(terminal);
    }

    /// The chat `chat`, an agent's, lets its session go in a while if
    /// `idle`, having finished in the background; or else keeps it.
    pub(super) fn park_later(&mut self, chat: TerminalId, idle: bool) {
        if idle {
            (self.agents.parking).insert(chat, Instant::now() + self.config.park_after);
        } else {
            self.agents.parking.remove(&chat);
        }
    }

    /// When the next chat in the background lets its session go.
    fn next_park_due(&self) -> Option<Instant> {
        self.agents.parking.values().min().copied()
    }

    /// Lets the sessions go of the chats in the background that have been
    /// idle a while, where their agent can close a session: they're opened
    /// again with their next message. Cheap when none is due.
    fn park_idle(&mut self) {
        let now = Instant::now();
        if self.next_park_due().is_none_or(|due| due > now) {
            return;
        }
        let due: Vec<TerminalId> = (self.agents.parking.iter())
            .filter(|(_, due)| **due <= now)
            .map(|(&chat, _)| chat)
            .collect();
        for chat in due {
            self.agents.parking.remove(&chat);
            let Some(agent) = self.agent_of(chat) else {
                continue;
            };
            let closes =
                (self.agents.running.get(&agent)).is_some_and(|slot| slot.agent.can_close());
            let background = self.workspaces.get().pane_showing(chat).is_none();
            if !closes || !background {
                continue;
            }
            let Some(session) = self.chat(chat).and_then(HostedChat::park) else {
                // Still open, kept by something waiting on it, as a
                // suggestion to install: it's let go once that's done, or
                // tried again in a while if nothing says so.
                let open = (self
                    .terminals
                    .get(&chat)
                    .and_then(|slot| slot.terminal.chat_ref()))
                .is_some_and(HostedChat::is_connected);
                self.park_later(chat, open);
                continue;
            };
            log::info!("chat {chat}: its session is let go while it's idle in the background");
            let asked = (self.agents.running.get_mut(&agent))
                .is_some_and(|slot| slot.agent.park_session(chat, &session));
            if !asked && let Some(parked) = self.chat(chat) {
                parked.parked_without_closing();
            }
            self.flush_agent(agent);
        }
    }

    /// When the agents next need the loop's attention: an agent asked for
    /// its models is to have said, a chat in the background lets its
    /// session go, or a chat's session is slow to open.
    pub(super) fn next_agent_due(&self) -> Option<Instant> {
        (self.next_probe_due().into_iter())
            .chain(self.next_park_due())
            .chain(self.agents.woken.values().min().copied())
            .chain(self.next_session_due())
            .chain(self.next_listing_due())
            .chain(self.next_mentions_due())
            .chain(self.next_skills_due())
            .chain(self.next_specialist_due())
            .min()
    }

    /// When the next agent asked for its models is to have said, if one
    /// is being asked.
    fn next_probe_due(&self) -> Option<Instant> {
        (self.agents.learning.values().min()).map(|asked| *asked + self.config.probe_wait)
    }

    /// Gives up on agents asked for their models that haven't said in
    /// time: the menu says so, and what it may be waiting on, as a chat
    /// whose session is slow to open does, and each is stopped unless a
    /// chat talks to it.
    fn time_out_probes(&mut self) {
        let wait = self.config.probe_wait;
        let late: Vec<String> = (self.agents.learning.iter())
            .filter(|(_, asked)| asked.elapsed() >= wait)
            .map(|(name, _)| name.clone())
            .collect();
        if late.is_empty() {
            return;
        }
        for name in late {
            self.agents.learning.remove(&name);
            let slot = (self.agents.named(&name)).and_then(|agent| self.agents.running.get(&agent));
            let started = slot.is_some_and(|slot| slot.agent.started());
            let hint = if started {
                agents::stuck_hint(&name, &self.config.home)
            } else if slot.is_some_and(|slot| through_npx(&slot.command)) {
                "It hasn't started: it runs through npx, which may still be fetching it.".to_owned()
            } else {
                "It hasn't started: it hasn't answered clackatoo at all yet.".to_owned()
            };
            log::info!("{name} didn't say what models it has in time. {hint}");
            let why = format!(
                "it didn't say what models it has within {}. {hint}",
                took(wait)
            );
            self.agents
                .unlearned
                .insert(name.clone(), (why, Instant::now()));
            let talked_to = (self.terminals.values())
                .any(|slot| matches!(&slot.terminal, Hosted::Chat(chat) if chat.agent() == name));
            let listing = (self.agents.listings.values()).any(|listing| listing.agent == name);
            if let Some(agent) = self.agents.named(&name)
                && !talked_to
                && !listing
            {
                self.stop_agent(agent);
            }
        }
        self.offer_providers(None);
    }

    /// Ends a closed chat's session, and its agent with the agent's last
    /// chat.
    pub(super) fn close_chat(&mut self, id: TerminalId, chat: &HostedChat) {
        for waiting in self.agents.installing.values_mut() {
            waiting.retain(|&waiting| waiting != id);
        }
        self.agents.parking.remove(&id);
        self.agents.opening.remove(&id);
        self.agents.held.retain(|&(held, _)| held != id);
        let Some(agent) = self.agents.named(chat.agent()) else {
            return;
        };
        let Some(slot) = self.agents.running.get_mut(&agent) else {
            return;
        };
        if let Some(session) = chat.session() {
            slot.agent.close_session(session);
        }
        let waiting = slot.agent.waiting().any(|terminal| terminal != id) || slot.agent.probing();
        let chats_left = (self.terminals.values()).any(
            |slot| matches!(&slot.terminal, Hosted::Chat(other) if other.agent() == chat.agent()),
        );
        if chats_left || waiting {
            self.flush_agent(agent);
        } else {
            // Unsent, the close goes with the agent, whose sessions all end
            // as it does.
            self.stop_agent(agent);
        }
    }

    /// Stops agent `id`, if it's running, and watches its process until it
    /// exits, to reap it. Closing its pipes ends it, and it's left
    /// [`KILL_AFTER`] to end what it started. Whatever of its process
    /// group is still there then is sent SIGTERM, and SIGKILL if it's still
    /// there after [`KILL_AFTER`] more (see [`super::groups`]).
    fn stop_agent(&mut self, id: AgentId) {
        self.end_agent(id, End::Gently(KILL_AFTER));
    }

    /// Stops agent `id` as [`stop_agent`](Self::stop_agent) does, but
    /// firmly: one stuck, as on a prompt to unlock the keyring, may never
    /// read that its pipes have closed. Its process group, it and what it
    /// started, is sent SIGTERM at once, and SIGKILL if anything in it is
    /// still there after [`KILL_AFTER`].
    fn kill_agent(&mut self, id: AgentId) {
        self.end_agent(id, End::Firmly(KILL_AFTER));
    }

    /// Stops agent `id`, ending its process group as `end` says.
    fn end_agent(&mut self, id: AgentId, end: End) {
        let Some(slot) = self.agents.running.remove(&id) else {
            return;
        };
        // What it was asked to list goes unanswered.
        let name = slot.spec.name.clone();
        self.fail_listings(&name, "it was stopped");
        self.unread.retain(|&unread| unread != Flood::Agent(id));
        for token in slot.tokens {
            self.sources.remove(token.0);
        }
        // Its pidfd is registered under a token just freed: it's watched
        // anew, as an orphan's.
        let process = slot.agent.stop();
        let fd = std::os::fd::AsRawFd::as_raw_fd(&process);
        if let Err(err) = self.poll.registry().deregister(&mut SourceFd(&fd)) {
            log::warn!("agent: unwatching its process failed: {err}");
        }
        self.let_agent_go(process, &name, end);
    }

    /// Watches `process`, agent `name`'s, until it exits, to reap it, and
    /// ends its process group as `end` says.
    fn let_agent_go(&mut self, process: Process, name: &str, end: End) {
        match process.group() {
            Ok(group) => self.groups.end(group, &agent_group(name), end),
            Err(err) => log::warn!("agent {name}: what it started can't be stopped: {err}"),
        }
        self.watch_orphan(Orphan::new(process));
    }

    /// Stops every agent but those in `keep`, as the daemon stops or
    /// upgrades: those go on through the upgrade (see `live.rs`), and
    /// nothing of them is ended, nor their process groups. Each stopped is
    /// left [`AGENT_STOP_WAIT`] to end by itself once its pipes close, as
    /// an adapter may be writing its session down for the next build to go
    /// on with, and then its process group is sent SIGTERM. They're waited
    /// for with the language servers (see [`super::stopping`]). The next
    /// build, if there's one, reaps them.
    pub(super) fn stop_agents(&mut self, keep: &[AgentId]) {
        self.agents.usage.stop();
        let running: Vec<AgentId> = (self.agents.running.keys().copied())
            .filter(|id| !keep.contains(id))
            .collect();
        for id in running {
            self.end_agent(id, End::Gently(AGENT_STOP_WAIT));
        }
    }

    // --- Installing ---------------------------------------------------------

    /// Installs the agent of the chat in `id`, as its user agreed to, on a
    /// thread of its own, as it takes a while.
    fn install_agent(&mut self, id: TerminalId) {
        let Some(chat) = self.chat(id) else { return };
        let name = chat.agent().to_owned();
        if let Some(waiting) = self.agents.installing.get_mut(&name) {
            waiting.push(id);
            return;
        }
        // Given a command since it was offered, it needs none.
        let Ok(Launch::Known(known)) = self.config.agents.find(&name).map(|spec| spec.launch)
        else {
            return self.connect(id);
        };
        if self.config.agents.dir.is_none() {
            return self.connect(id);
        }
        self.spawn_install(name, known, vec![id], false);
    }

    /// Installs `known`, called `name`, for the chats in `waiting`, on a
    /// thread of its own, as it takes a while: with npm, or, if `upgrade`,
    /// from an earlier patch level (see [`agents::upgrade`]).
    fn spawn_install(
        &mut self,
        name: String,
        known: &'static agents::Known,
        waiting: Vec<TerminalId>,
        upgrade: bool,
    ) {
        let Some(dir) = self.config.agents.dir.clone() else {
            return;
        };
        log::info!(
            "installing {name}{}",
            if upgrade {
                " in place of the version installed before"
            } else {
                ""
            }
        );
        self.agents.installing.insert(name.clone(), waiting);
        if upgrade {
            self.agents.upgrading.insert(name.clone());
        }
        // What running agents were started from stays, as does what
        // the daemon's config names.
        let keep: Vec<PathBuf> = (self.agents.running.values())
            .filter_map(|slot| slot.command.first().map(PathBuf::from))
            .chain(self.config.agents.named_dirs())
            .collect();
        let ended = Arc::clone(&self.agents.ended);
        let waker = Arc::clone(&self.waker);
        let name_again = name.clone();
        let spawned = std::thread::Builder::new()
            .name("agent install".into())
            .spawn(move || {
                let outcome = if upgrade {
                    agents::upgrade(&dir, known, &keep)
                } else {
                    agents::install(&dir, known, &keep)
                };
                (ended.lock().unwrap_or_else(PoisonError::into_inner)).push((name, outcome));
                if let Err(err) = waker.wake() {
                    log::warn!("waking the event loop for an install failed: {err}");
                }
            });
        if let Err(err) = spawned {
            log::error!("an install couldn't start: {err}");
            let ended = Err(format!("the install couldn't start: {err}"));
            (self
                .agents
                .ended
                .lock()
                .unwrap_or_else(PoisonError::into_inner))
            .push((name_again, ended));
        }
    }

    /// Starts the agents whose installs have ended for the chats waiting
    /// for them, or tells them why they couldn't be installed.
    fn take_agent_installs(&mut self) {
        if self.agents.installing.is_empty() {
            return;
        }
        let ended = std::mem::take(
            &mut *(self.agents.ended.lock()).unwrap_or_else(PoisonError::into_inner),
        );
        for (name, outcome) in ended {
            log::info!("installing {name}: {outcome:?}");
            let waiting = self.agents.installing.remove(&name).unwrap_or_default();
            // Not brought up to date: it's offered to install as any other,
            // or run as it can be.
            if self.agents.upgrading.remove(&name)
                && let Err(why) = &outcome
            {
                log::warn!("{why}");
                self.agents.unupgradable.insert(name.clone());
                for id in waiting {
                    self.connect(id);
                    self.collect_damage(id);
                }
                continue;
            }
            // Chats offered it meanwhile needn't be asked again.
            let offered: Vec<TerminalId> = (self.terminals.iter_mut())
                .filter_map(|(&id, slot)| {
                    let chat = slot.terminal.chat()?;
                    (chat.agent() == name && chat.offering_install()).then_some(id)
                })
                .collect();
            for id in waiting.into_iter().chain(offered) {
                let Some(chat) = self.chat(id) else { continue };
                match &outcome {
                    // Running another way meanwhile: it carries on.
                    _ if chat.is_connected() => chat.installed_meanwhile(&outcome),
                    Ok(()) => {
                        chat.installed();
                        self.connect(id);
                    }
                    Err(why) => chat.failed_to_connect(why),
                }
                self.collect_damage(id);
            }
        }
        // It may be offered for models now.
        self.offer_providers(None);
    }
}

/// Whether `command` runs its program through `npx`, which fetches it
/// first if it isn't cached.
fn through_npx(command: &[OsString]) -> bool {
    (command.first()).is_some_and(|program| {
        std::path::Path::new(program).file_name() == Some(std::ffi::OsStr::new("npx"))
    })
}

/// How long `wait` is, as a notice says it: in seconds, or for the short
/// waits tests give, milliseconds.
fn took(wait: Duration) -> String {
    if wait.as_secs() > 0 {
        format!("{} s", wait.as_secs())
    } else {
        format!("{} ms", wait.as_millis())
    }
}

/// The models `settings` offer, if they offer any.
fn model_choices(settings: &[Setting]) -> Option<&[clackatoo_protocol::SettingChoice]> {
    (settings.iter())
        .find(|setting| setting.kind == SettingKind::Model)
        .map(|setting| setting.choices.as_slice())
        .filter(|choices| !choices.is_empty())
}

impl Daemon {
    pub(super) fn steer_queued(&mut self, chat: TerminalId, id: u64) -> Result<(), Error> {
        let state = self.chat_ref(chat).ok_or(Error::NotAChat(chat))?;
        let pending = state
            .queued_user(id)
            .ok_or_else(|| Error::Other("The queued message is gone.".into()))?;
        if state.node().delivery.sending.is_some() {
            return Err(Error::Other(
                "A steering message is already being delivered.".into(),
            ));
        }
        // Steering sends words alone: a message with images starts the
        // turn again instead, sent whole, as does one that mentions a file,
        // once what it mentions has been read (see `steer_read`).
        let native = state.node().delivery.native_steering
            && pending.target.is_none()
            && pending.prompt.images.is_empty()
            && pending.prompt.context.is_empty();
        let text = pending.prompt.text.clone();
        if self.reading_to_steer(chat, id) {
            return Err(Error::Other(
                "The files the message mentions are being read, to steer with it.".into(),
            ));
        }
        if native && self.read_for_steering(chat, id, &text) {
            return Ok(());
        }
        self.steer_now(chat, id, native)
    }

    /// Steers with the chat's queued message `id`, its files read, as
    /// [`steer_queued`](Self::steer_queued) does: with its words unless it
    /// mentions a file, `files`. Nothing, if it's gone, or another is being
    /// delivered, meanwhile.
    pub(super) fn steer_read(&mut self, chat: TerminalId, id: u64, files: bool) {
        let still = self.chat_ref(chat).is_some_and(|state| {
            state.queued_user(id).is_some() && state.node().delivery.sending.is_none()
        });
        if !still {
            return;
        }
        if let Err(err) = self.steer_now(chat, id, !files) {
            log::warn!("steering with chat {chat:?}'s message {id}: {err:?}");
        }
    }

    /// Steers with the chat's queued message `id`: natively, its words
    /// added to the turn, if `native`, or else by stopping the turn and
    /// sending it whole.
    fn steer_now(&mut self, chat: TerminalId, id: u64, native: bool) -> Result<(), Error> {
        let session = (self.chat_ref(chat).ok_or(Error::NotAChat(chat))?)
            .session()
            .map(str::to_owned);
        if native {
            let agent = self
                .agent_of(chat)
                .ok_or_else(|| Error::Other("The agent disconnected.".into()))?;
            let session =
                session.ok_or_else(|| Error::Other("The session disconnected.".into()))?;
            let text = self
                .chat(chat)
                .ok_or(Error::NotAChat(chat))?
                .begin_steering(id)
                .map_err(Error::Other)?;
            if let Some(slot) = self.agents.running.get_mut(&agent) {
                slot.agent.steer(chat, id, &session, &text);
            } else if let Some(state) = self.chat(chat) {
                state.steered(id, Err("The agent disconnected.".into()));
            }
            self.flush_agent(agent);
        } else {
            let actions = self
                .chat(chat)
                .ok_or(Error::NotAChat(chat))?
                .steer_restart(id);
            self.act(chat, actions);
        }
        self.watch_chat_queue(chat);
        self.collect_damage(chat);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::os::fd::BorrowedFd;

    use super::*;
    use crate::server::agent_files::tests::daemon_with_chat;
    use crate::server::stopping::tests::example;
    use clackatoo_protocol::ChatState;

    /// A chat going on with a session waits for what was left of its
    /// agent's last process to go, which is ended firmly, before a new one
    /// opens it (CLACKA-240).
    #[test]
    fn a_session_waits_for_what_was_left_of_its_agent_to_go() {
        use std::os::unix::process::CommandExt as _;
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, _) = daemon_with_chat(dir.path());
        // What a stopped Claude Code left in its group, given long to go.
        let mut left = std::process::Command::new("sleep")
            .arg("100")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap();
        let pidfd = rustix::process::pidfd_open(
            rustix::process::Pid::from_child(&left),
            rustix::process::PidfdFlags::empty(),
        )
        .unwrap();
        let group = crate::group::Group::new(pidfd);
        daemon.groups.end(
            group,
            &agent_group("claude"),
            End::Gently(Duration::from_mins(1)),
        );
        // Past the chat made with the daemon, numbered by hand.
        let mut id = daemon.next_terminal();
        while daemon.chat_ref(id).is_some() {
            id = daemon.next_terminal();
        }
        let agent = crate::AgentConfig::default().find("claude").unwrap();
        let mut chat = HostedChat::new(
            id,
            clackatoo_protocol::Size::new(40, 10).unwrap(),
            dir.path().display().to_string(),
            &agent,
            clackatoo_protocol::AgentTools::Ask,
            true,
            false,
        );
        chat.go_on_with(clackatoo_protocol::ResumeSession {
            session: "s1".into(),
            title: String::new(),
        });
        daemon.add_chat(chat);
        daemon.connect(id);
        assert!(daemon.agents.held.iter().any(|(held, _)| *held == id));
        assert!(daemon.agents.named("claude").is_none(), "none started yet");
        assert!(
            daemon.next_gone_agent_due().is_some(),
            "it looks again soon"
        );
        // Ended firmly at once, it goes.
        let status = left.wait().unwrap();
        assert!(!status.success(), "it was stopped: {status:?}");
        daemon.let_gone_agents_go();
        assert!(!daemon.agents.held.iter().any(|(held, _)| *held == id));
        assert!(daemon.next_gone_agent_due().is_none());
    }

    #[test]
    fn what_a_subagent_did_stays_under_its_task_through_an_upgrade() {
        use clackatoo_protocol::Item;
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = daemon_with_chat(dir.path());
        let from = serde_json::json!({ "claudeCode": { "parentToolUseId": "task" } });
        for update in [
            serde_json::json!({ "sessionUpdate": "tool_call", "toolCallId": "task",
                                "title": "Find the parser", "kind": "think" }),
            serde_json::json!({ "sessionUpdate": "agent_message_chunk", "_meta": from,
                                "content": { "type": "text", "text": "Looking." } }),
            serde_json::json!({ "sessionUpdate": "tool_call", "toolCallId": "read",
                                "title": "Read a.rs", "kind": "read", "_meta": from }),
        ] {
            let update = serde_json::from_value(update).unwrap();
            daemon.chat(id).unwrap().update(update);
        }
        let before = daemon.chat(id).unwrap().node().turns[0].items.clone();
        assert_eq!(before[1].parent(), Some("task"));
        assert_eq!(before[2].parent(), Some("task"));
        let config = daemon.config.clone();
        let handover = daemon.hand_over(Instant::now()).unwrap();
        assert_eq!(handover.state.nested.len(), 2);
        drop(daemon);
        let mut resumed = Daemon::resume(handover, config).unwrap();
        // As they were, but for the tools the upgrade cut off.
        let items = &resumed.chat(id).unwrap().node().turns[0].items;
        let parents: Vec<_> = items[..3].iter().map(Item::parent).collect();
        assert_eq!(parents, [None, Some("task"), Some("task")]);
        assert_eq!(items[1], before[1]);
        assert!(matches!(&items[0], Item::Tool(tool) if tool.id == "task"));
        assert!(items[2].tool().is_some_and(|tool| tool.id == "read"));
        resumed.stop_agents(&[]);
    }

    /// Turn and cost budgets go by the agent that's running, which is the
    /// one a chat would be given: taking the user's own command for
    /// `claude` out of the config doesn't make the process it started
    /// one that holds them, nor putting one in make the installed
    /// adapter that's running one that doesn't.
    #[test]
    fn budgets_go_by_the_agent_running_when_the_config_changes_under_it() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = daemon_with_chat(dir.path());
        let turns = crate::specialists::Budget {
            turns: Some(3),
            ..crate::specialists::Budget::default()
        };
        assert!(daemon.check_budget(turns, "claude").is_ok(), "as installed");
        daemon.config.agents.custom = vec![crate::agents::CustomAgent {
            name: "claude".into(),
            title: None,
            starting_mode: None,
            tasks: None,
            command: vec![example("fake_agent").into_os_string()],
        }];
        assert!(daemon.start_agent_for(id, "claude").is_some());
        assert!(daemon.check_budget(turns, "claude").is_err());
        // The config no longer has the command: the process still runs.
        daemon.config.agents.custom.clear();
        assert!(daemon.config.agents.holds_budgets("claude"));
        assert!(daemon.check_budget(turns, "claude").is_err());
        daemon.stop_agents(&[]);
        daemon.agents.running.clear();
        assert!(daemon.check_budget(turns, "claude").is_ok(), "none running");
    }

    /// A chat waiting for its catalogue to connect, as the daemon
    /// upgrades, isn't left waiting: the read ends with the old daemon's
    /// workers, and the new daemon reads the catalogue again as the chat
    /// connects to go on with its message.
    #[test]
    fn a_chat_waiting_on_its_skills_through_an_upgrade_connects_after_it() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = daemon_with_chat(dir.path());
        let skill = dir.path().join(".agents/skills/check");
        std::fs::create_dir_all(&skill).unwrap();
        let text = "---\nname: check\ndescription: A procedure.\n---\nCheck it.\n";
        std::fs::write(skill.join("SKILL.md"), text).unwrap();
        daemon.config.agents.custom = vec![crate::agents::CustomAgent {
            name: "claude".into(),
            title: None,
            starting_mode: None,
            tasks: None,
            command: vec![example("fake_agent").into_os_string()],
        }];
        assert!(daemon.reading_skills(id), "it waits for its catalogue");
        assert!(daemon.next_skills_due().is_some());
        let config = daemon.config.clone();
        let handover = daemon.hand_over(Instant::now()).unwrap();
        assert!(daemon.next_skills_due().is_none(), "nothing left waiting");
        drop(daemon);
        let mut resumed = Daemon::resume(handover, config).unwrap();
        run_until(&mut resumed, |daemon| {
            !daemon.chat(id).is_some_and(|chat| chat.answering())
        });
        let chat = resumed.chat(id).unwrap();
        assert_eq!(chat.session(), Some("s1"));
        assert_eq!(chat.node().turns.len(), 1);
        assert!(resumed.is_shared_skill(id, "/check"));
        resumed.stop_agents(&[]);
    }

    #[test]
    fn an_upgrade_restarts_the_interrupted_agent_without_a_user_message() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = daemon_with_chat(dir.path());
        let log = dir.path().join("agent.log");
        daemon.config.agents.custom = vec![crate::agents::CustomAgent {
            name: "claude".into(),
            title: None,
            starting_mode: None,
            tasks: None,
            command: vec![
                example("fake_agent").into_os_string(),
                "--log".into(),
                log.clone().into_os_string(),
            ],
        }];
        let config = daemon.config.clone();
        let handover = daemon.hand_over(Instant::now()).unwrap();
        drop(daemon);
        let mut resumed = Daemon::resume(handover, config).unwrap();
        assert_eq!(resumed.agents.running.len(), 1, "starts without Send");
        let deadline = Instant::now() + Duration::from_secs(10);
        while resumed.chat(id).unwrap().answering() {
            resumed.take_skills();
            let agents: Vec<_> = resumed.agents.running.keys().copied().collect();
            for agent in agents {
                resumed.flush_agent(agent);
                resumed.read_agent(agent, Reading::Look);
                resumed.read_agent_errors(agent);
            }
            resumed.read_agents_unread();
            assert!(Instant::now() < deadline, "continuation did not finish");
            std::thread::sleep(Duration::from_millis(5));
        }
        let chat = resumed.chat(id).unwrap();
        assert_eq!(chat.session(), Some("s1"));
        assert_eq!(chat.node().turns.len(), 1);
        assert_eq!(chat.node().turns[0].prompt, "go");
        assert!(matches!(
            chat.node().turns[0].end.as_ref().unwrap().outcome,
            clackatoo_protocol::Outcome::Done
        ));
        assert!(chat.node().turns[0].items.iter().any(|item| matches!(item, clackatoo_protocol::Item::Words(text) if text.contains("echo: Clackatoo resumed"))));
        assert!(std::fs::read_to_string(log).unwrap().contains("resumed s1"));
        resumed.stop_agents(&[]);
    }

    #[test]
    fn chats_get_cached_usage_before_the_modal_opens_and_completions_refresh_it() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = daemon_with_chat(dir.path());
        // Never probe real credentials from this test.
        daemon.config.agents.dir = None;
        daemon.config.agents.path = Some(OsString::new());
        let cached = clackatoo_protocol::ProviderUsage {
            agent: "claude".into(),
            title: "Claude Code".into(),
            checked: 123,
            ..Default::default()
        };
        daemon.agents.usage.reports = vec![cached.clone()];
        daemon.offer_providers(Some(id));
        assert_eq!(daemon.chat(id).unwrap().node().provider_usage, vec![cached]);
        assert!(daemon.prompt_answered(
            id,
            Ok(Answer::stopped(
                agent_client_protocol_schema::v1::StopReason::EndTurn
            )),
            false
        ));
        assert!(
            daemon.chat(id).unwrap().node().provider_usage.is_empty(),
            "completion refreshes the cache using installed providers"
        );
    }

    #[test]
    #[allow(unsafe_code)]
    fn an_agents_stderr_beyond_its_read_budget_is_read_again_until_its_all_read() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let (mut daemon, _) = daemon_with_chat(&root);
        let agent = crate::AgentConfig::default().find("claude").unwrap();
        let written = root.join("written");
        let command = vec![
            example("fake_agent").into_os_string(),
            "--errors-first".into(),
            written.clone().into_os_string(),
        ];
        let id = daemon.start_agent(agent, command).unwrap();
        // SAFETY: the agent's stderr is open as long as it's running,
        // which it is throughout.
        let errors =
            unsafe { BorrowedFd::borrow_raw(daemon.agents.running[&id].agent.stderr_fd()) };
        // Room in the pipe for a whole read budget, filled before it's
        // read, so a read stops at its budget with more still waiting, and
        // the agent held up writing it.
        rustix::pipe::fcntl_setpipe_size(errors, OUTPUT_BUDGET).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while rustix::io::ioctl_fionread(errors).unwrap() < OUTPUT_BUDGET as u64 {
            assert!(Instant::now() < deadline, "it never filled the pipe");
            std::thread::sleep(Duration::from_millis(5));
        }

        daemon.agent_event(id, Pipe::Errors);
        assert!(daemon.agents.unread(), "it knows there's more");
        // The loop reads again by itself while there's more, as nothing
        // new may say so, and as poll would when something new does.
        let mut again = 0;
        while !written.exists() {
            if daemon.agents.unread() {
                daemon.read_agents_unread();
                again += 1;
            } else {
                daemon.agent_event(id, Pipe::Errors);
            }
            assert!(Instant::now() < deadline, "it never wrote it all");
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(again > 0);
        daemon.stop_agents(&[]);
    }

    /// A daemon in `dir`, as [`daemon_with_chat`] makes, installing known
    /// agents in its `agents`, and finding programs only in its `bin`,
    /// with a Codex chat in it that has a message to send. Returns it,
    /// and that chat.
    fn codex_daemon(dir: &Path) -> (Daemon, TerminalId) {
        let (mut daemon, _) = daemon_with_chat(dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        daemon.config.agents.dir = Some(dir.join("agents"));
        daemon.config.agents.path = Some(dir.join("bin").into());
        let id = TerminalId(2);
        let spec = daemon.config.agents.find("codex").unwrap();
        let mut chat = HostedChat::new(
            id,
            clackatoo_protocol::Size::new(40, 10).unwrap(),
            dir.display().to_string(),
            &spec,
            clackatoo_protocol::AgentTools::Ask,
            true,
            false,
        );
        chat.act(clackatoo_protocol::ChatAction::Send("hi".into()));
        daemon.add_chat(chat);
        (daemon, id)
    }

    /// Writes a shell script that does `body` at `path`, ready to run.
    fn script(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Runs the fake agent with `args`, as a script does.
    fn fake(args: &str) -> String {
        format!("exec {} {args}", example("fake_agent").display())
    }

    /// Where Codex is installed in `dir`'s agents, at the patch level
    /// pinned.
    fn codex_program(dir: &Path) -> PathBuf {
        let codex = agents::known("codex").unwrap();
        codex.installed_program(&agents::install_dir(&dir.join("agents"), codex))
    }

    /// Does what the daemon's loop does with agents and installs until
    /// `done`, for ten seconds at most.
    fn run_until(daemon: &mut Daemon, done: impl Fn(&mut Daemon) -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done(daemon) {
            daemon.take_skills();
            daemon.take_agent_installs();
            let agents: Vec<_> = daemon.agents.running.keys().copied().collect();
            for agent in agents {
                daemon.flush_agent(agent);
                daemon.read_agent(agent, Reading::Look);
                daemon.read_agent_errors(agent);
            }
            daemon.read_agents_unread();
            if Instant::now() > deadline {
                let states: Vec<_> = (daemon.terminals.iter_mut())
                    .filter_map(|(id, slot)| {
                        Some((*id, slot.terminal.chat()?.node().state.clone()))
                    })
                    .collect();
                let started: Vec<_> = (daemon.agents.running.values())
                    .map(|slot| (slot.command.clone(), slot.agent.started()))
                    .collect();
                panic!("it never happened: {states:?} {started:?}");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Starts upstream's Codex adapter, as `npx` ran it, or an earlier
    /// patch level, with `args`, which can't keep its own MCP servers out,
    /// and waits for it to start.
    fn start_stock_codex(daemon: &mut Daemon, args: &str) -> AgentId {
        let spec = daemon.config.agents.find("codex").unwrap();
        let mut command: Vec<OsString> = vec![example("fake_agent").into()];
        command.extend(args.split(' ').map(OsString::from));
        let agent = daemon.start_agent(spec, command).unwrap();
        run_until(daemon, |daemon| {
            daemon.agents.running[&agent].agent.started()
        });
        assert!(!daemon.agents.running[&agent].agent.managed_mcp_control());
        agent
    }

    /// What the chat in `id` runs Codex from, once its session is open.
    fn connected_from(daemon: &mut Daemon, id: TerminalId) -> OsString {
        run_until(daemon, |daemon| daemon.chat(id).unwrap().is_connected());
        let agent = daemon.agents.named("codex").unwrap();
        daemon.agents.running[&agent].command[0].clone()
    }

    /// Jack's case: Codex ran through `npx`, as upstream's adapter, which
    /// can't keep its own MCP servers out; installed since, a chat asking
    /// for a session gets one from a new agent run from the install, not
    /// a failure from the old one.
    #[test]
    fn upstreams_adapter_still_running_gives_way_to_the_one_installed_since() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = codex_daemon(dir.path());
        let stock = start_stock_codex(&mut daemon, "--codex --no-managed-mcp");
        script(&codex_program(dir.path()), &fake("--codex"));
        daemon.connect(id);
        assert_eq!(
            connected_from(&mut daemon, id),
            codex_program(dir.path()).into_os_string()
        );
        assert!(!daemon.agents.running.contains_key(&stock));
        daemon.stop_agents(&[]);
    }

    /// An agent carried on through the daemon's upgrade from a build that
    /// let it run, here an earlier patch level of Codex's adapter, which
    /// can't keep its own MCP servers out, isn't taken over: the next
    /// session comes from the adapter as this build has it.
    #[test]
    fn an_earlier_patch_level_kept_through_an_upgrade_isnt_taken_over() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, _) = codex_daemon(dir.path());
        let kept = start_stock_codex(
            &mut daemon,
            "--codex-steering --codex-version=2.12.1+clackatoo.0 --no-managed-mcp",
        );
        let mut fds = crate::handover::Fds::default();
        let mut live = daemon.hand_over_agents(&[kept], &[], &mut fds);
        assert_eq!(live.agents.len(), 1);
        drop(daemon);
        let next = dir.path().join("next");
        std::fs::create_dir_all(&next).unwrap();
        let (mut next_daemon, id) = codex_daemon(&next);
        assert!(next_daemon.resume_agents(&mut live, &mut fds).is_empty());
        assert!(next_daemon.agents.running.is_empty());
        script(&codex_program(&next), &fake("--codex"));
        next_daemon.connect(id);
        assert_eq!(
            connected_from(&mut next_daemon, id),
            codex_program(&next).into_os_string()
        );
        next_daemon.stop_agents(&[]);
    }

    /// An earlier patch level installed is brought up to the one pinned
    /// as the chat asks, with no npm there to fetch anything, the chat
    /// waiting meanwhile; then its session opens.
    #[test]
    fn an_earlier_patch_level_is_brought_up_and_the_chat_starts() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = codex_daemon(dir.path());
        let agents_dir = dir.path().join("agents");
        let earlier = agents_dir.join("codex-2.12.1+clackatoo.0");
        script(
            &earlier.join("codex-acp/node_modules/@agentclientprotocol/codex-acp/dist/index.js"),
            "exit 1",
        );
        script(
            &earlier
                .join("codex-acp/node_modules/@agentclientprotocol/codex-acp/dist/clackatoo.js"),
            &fake("--codex-steering --no-managed-mcp"),
        );
        crate::agents::tests::prepare_in(&agents_dir, format!("#!/bin/sh\n{}\n", fake("--codex")));
        daemon.connect(id);
        assert!(daemon.agents.installing.contains_key("codex"));
        assert!(daemon.agents.running.is_empty(), "it waits");
        assert_eq!(
            connected_from(&mut daemon, id),
            codex_program(dir.path()).into_os_string()
        );
        assert!(!dir.path().join("bin/npm").exists());
        daemon.stop_agents(&[]);
    }

    /// An earlier patch level whose bundle isn't the one pinned isn't
    /// brought up: the chat is offered to install Codex, as any chat with
    /// an agent not installed is, and isn't brought up again.
    #[test]
    fn an_earlier_patch_level_that_fails_its_check_is_offered_to_install() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = codex_daemon(dir.path());
        script(&dir.path().join("bin/npm"), "exit 1");
        let earlier = dir.path().join("agents/codex-2.12.1+clackatoo.0");
        script(
            &earlier.join("codex-acp/node_modules/@agentclientprotocol/codex-acp/dist/index.js"),
            "changed",
        );
        daemon.connect(id);
        run_until(&mut daemon, |daemon| {
            daemon.chat(id).unwrap().offering_install()
        });
        assert!(daemon.agents.unupgradable.contains("codex"));
        assert!(daemon.agents.installing.is_empty());
        assert!(daemon.agents.running.is_empty());
        assert!(!codex_program(dir.path()).exists());
    }

    /// Codex through `npx` alone, which runs upstream's adapter, can't keep
    /// its own MCP servers out: the chat is offered the install, which can,
    /// rather than failing once the adapter has started.
    #[test]
    fn codex_through_npx_alone_is_offered_to_install_not_failed() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = codex_daemon(dir.path());
        script(&dir.path().join("bin/npm"), "exit 1");
        script(
            &dir.path().join("bin/npx"),
            &fake("--codex --no-managed-mcp"),
        );
        daemon.connect(id);
        let chat = daemon.chat(id).unwrap();
        assert!(chat.offering_install());
        assert!(!matches!(chat.node().state, ChatState::Failed(_)));
        assert!(daemon.agents.running.is_empty());
    }

    /// Without npm, nothing can be offered: the adapter that can't keep its
    /// own MCP servers out runs, and the chat hears what to change.
    #[test]
    fn codex_that_cant_be_installed_says_what_to_change() {
        let dir = tempfile::tempdir().unwrap();
        let (mut daemon, id) = codex_daemon(dir.path());
        script(
            &dir.path().join("bin/npx"),
            &fake("--codex --no-managed-mcp"),
        );
        daemon.connect(id);
        run_until(&mut daemon, |daemon| {
            matches!(daemon.chat(id).unwrap().node().state, ChatState::Failed(_))
        });
        let ChatState::Failed(why) = &daemon.chat(id).unwrap().node().state else {
            unreachable!()
        };
        assert!(
            why.contains("provider-managed MCP servers in Settings"),
            "{why}"
        );
        assert!(why.contains("needs npm"), "{why}");
        daemon.stop_agents(&[]);
    }
}
