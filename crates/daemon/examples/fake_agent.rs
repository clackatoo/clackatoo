//! An agent for tests: speaks ACP as Claude Code's adapter does, and
//! answers each message by a script its words choose, with no model.
//!
//! | Message | Answer |
//! |---|---|
//! | `cwd` | The session's working directory |
//! | `tool` | A tool call that runs and finishes, then `done` |
//! | `ask` | Asks permission first, then says which option was picked |
//! | `bash-ask COMMAND` | Asks, as Claude Code's adapter does, to run COMMAND with its Bash tool, offering to allow it always, once, or reject it once; then says which option was picked. `bash-ask-no-reject COMMAND` offers no way to reject it once |
//! | `wait` | Nothing until the message is cancelled |
//! | `busy` | Starts running a command, which goes on until the message is cancelled |
//! | `exit` | Exits, as if it crashed |
//! | `hang-up` | Closes its input, then asks to read `/dev/null` through the daemon, so answering fails, and asks again 300 ms later; then, 300 ms after that, says `still here`, ends its turn, and waits, still running, until it's stopped |
//! | `hang-up-until PATH` | As `hang-up`, but once PATH, an absolute path, is there, says `late` in each session with a message waiting (`wait`), answers it, and exits |
//! | `settings` | Its mode and model, as `mode model` |
//! | `limits` | Says its account's limits as Claude Code's adapter does, in `usage_update`'s `_meta`: five hours' 42% used, the week's reached, with a nonsense time |
//! | `read PATH` | Reads the file through the daemon, and says `read:` and its text |
//! | `write PATH`, a line's end, then text | Writes the text to the file through the daemon, in a tool call, and says `wrote` |
//! | `disk PATH`, a line's end, then text | Writes the text to the file itself, as Claude Code's tools do, then says so as its adapter does: the tool call finished, then what it changed, the file's old and new text, in an update of its own; and `done` |
//! | `tools` | The MCP servers it was given, as JSON |
//! | `meta` | The `_meta` its session was opened with, as JSON |
//! | `mcp NAME ARGS`, a line each | Calls each of clackatoo's tools `NAME` with the JSON `ARGS`, in turn, and says what each answered |
//! | `edit PATH`, a line's end, then text | As `disk`, but asks permission first, as Claude Code does in Manual mode, and writes the file only once it's allowed |
//! | `disk-spaces PATH`, a line's end, then text | As `disk`, but says the change as Claude Code's adapter says one to a tab-indented file: each line's leading tabs as two spaces, as the tool finishes |
//! | `disk-swap PATH`, a line's end, a line, then text | As `disk`, but the file's text is its own, with the first line's text, where it's first found, replaced by the text after it: a small change to a big file, which the change said still carries whole |
//! | `run PATH`, a line's end, then text | Writes the text to the file in a command, as `sed -i` would, saying nothing of what it changed, and says `ran` |
//! | `stream N`, and anything after a space | Says the numbers from 0 to N − 1, each followed by a space, in N updates, all in one write, as an agent streaming fast; then `done` |
//! | `bounce`, from another chat | Sends that chat `bounce` back with `send_to_chat`, and says what it answered |
//! | `framing`, from another chat | Says, after `framing: `, what clackatoo put before the message: who sent it, and anything it said beside it |
//! | `background` | Runs `npm run dev` in the background, as Claude Code's adapter says one to a client that asked for AIR's `asyncTasks`: a command that finishes at once, then a task, `t1`, "Serve the docs", that goes on; and says `started`, or `no tasks` to a client that didn't ask |
//! | `finish` | Says task `t1` completed, then `finished` |
//! | `background-out DIR` | As `background`, to a client that asked for AIR's `asyncTasks`, but writes `listening on :3000` to `DIR/tasks/t1.output`, DIR an absolute path (or `tmp`, a folder of its own in `$TMPDIR/claude-UID`), and says that's where `t1`'s output goes in a progress beat after the spawn; then spawns `t2`, "Watch", whose output it says is `/etc/passwd`; then `started` |
//! | `pid` | `pid` and its process ID |
//! | `sleep-bg PATH` | As `background`, but what it runs is `sleep 1000`, in its process group, whose pid it writes to PATH, an absolute path; then `started` |
//! | `stream-slow N MS` | As `stream N`, but MS milliseconds apart, reading nothing meanwhile |
//! | `build PATH` | As `sleep-bg PATH`, but its task is named by PATH's file name, NAME, as `NAME`, "Serve NAME"; then says `building NAME` and goes on, reading on meanwhile, until the file `PATH.go` is there; then says `built NAME` |
//! | `deploy PATH` | Runs a command in its turn, as `scripts/deploy --wait`, which goes on until the file `PATH.go` is there, writing its pid to PATH, an absolute path; then says it finished, and `deployed` |
//! | `wake` | Says `started` and ends its turn; 300 ms later takes a turn by itself, as Claude Code does when something it ran in the background ends: runs `git commit` and says `committed`. To a client that asked for AIR's `asyncTasks`, it says the turn starts and ends, as a task of kind `turn` |
//! | `wake-wait` | As `wake`, but its turn goes on, saying `working`, until it's cancelled: then it says `late` as words in flight would, and that the turn stopped |
//! | `wake-missed` | As `wake`, to a client that asked for AIR's `asyncTasks`, but as if what said the turn started went missing: it runs `git commit`, says `committed`, and says task `autonomous-turn-9` completed |
//! | `look` | Reads `notes.txt` and searches for `needle`, as Claude Code's adapter says them to a client that asks as AIR does: each ends with nothing of what it found, which, if the session asked for raw messages (`_meta.claudeCode.emitRawSDKMessages`), comes before in a `_claude/sdkMessage`; then `done` |
//! | `plan STATES` | Gives its plan, a step for each character of STATES, `Step 1` on: `x` done, `>` in progress, anything else to do; then `planned` |
//! | `elicit` | Asks the user, as Claude Code's adapter asks its `AskUserQuestion` tool's questions (`elicitation/create`, `e1`), and some more: a choice of one, a box of words, a choice of several, a whole number from 1 to 9 and a yes-or-no; then says `answered:` and the answer as JSON, or the error. To a client that can't show forms, says `no forms` |
//! | `elicit-url` | As `elicit`, but asks the user to open `https://example.com/oauth`, elicitation `u1` |
//! | `elicit-done` | As `elicit-url`, but 300 ms later says the link is done with (`elicitation/complete`) |
//! | `elicit-huge` | As `elicit`, but asks a form of 32 fields of 64 options, each option's value and title 1000 bytes: about 4 MB |
//! | `elicit-later` | Says `asking later` and ends its turn; 300 ms later asks the user to open a link, as an MCP server's sign-in asks between turns, and notes the answer as `answered later:` and the answer as JSON |
//! | `elicit-cancel` | As `elicit`, but 300 ms later no longer waits for the answer (`$/cancel_request`) |
//! | `approve-plan` | Asks permission to leave plan mode, as Claude Code's adapter asks a client that asks as AIR does: its plan in the tool's input, the options that leave plan mode; then says which option was picked |
//! | `task` | Hands a search to a subagent, as Claude Code's Task tool does: the Task call `toolu_task`, "Find the parser", then the subagent's words and tools, each marked as its in `_meta.claudeCode.parentToolUseId`, then the Task's result, then `The parser is in src/parse.rs.` |
//! | `task-ask` | Starts a Task, `toolu_task`, whose subagent's edit, `toolu_edit`, is marked as the Task's, then asked about as `ask` is; then says which option was picked |
//! | `commands SPEC` | Gives its slash commands, as `available_commands_update`: a word of SPEC each, `NAME` or `NAME:HINT`, each described `Does NAME`; then `commands given` |
//! | `retry` | Says it's trying its request again, as Claude Code's adapter does to a client that asked for AIR's `sessionFailure` ("Retrying Claude, attempt 1 of 10."), or Codex's in `_meta.codex.error` ("Reconnecting... 1/5"); then says `recovered` |
//! | `retry-wait` | As `retry`, but then waits until the message is cancelled |
//! | `signed-out` | Refuses the message with ACP's `-32000`, as a sign-in that ran out mid-turn |
//! | `usage-limit` | Fails as the account's usage limit is reached: as AIR's `sessionFailure` on the answer, to a client that asked for it; as Codex's `usageLimitExceeded` with `--codex`; else as Claude Code's SDK's `billing_error` |
//! | `compact` | Compacts its context: a tool call "Compact conversation" as Claude Code's adapter says one, finished, then finished again with its facts, or with `--codex`, Codex's tool call "Compact conversation" of kind `think`; then `compacted` |
//! | `compact-legacy` | Compacts its context as Codex reports a compaction the older way: a notice "Context compacted", or Codex's words for it to a client that can't show notices; then `compacted` |
//! | `odd-failure` | Ends its turn failed, as AIR's `sessionFailure` on the answer, of a category no build knows |
//! | `conversation-full` | Ends its turn failed, as AIR's `sessionFailure` on the answer, as the conversation hit the model's limit (`limit`, with the `new_session` action) |
//! | `wake-fail` | As `wake`, to a client that asked for AIR's `asyncTasks`, but its turn hits the usage limit, which it says as AIR's `sessionFailure` by itself, with nothing more |
//! | `session-error` | Says, by itself, as AIR's `sessionFailure`, that its connection was lost, then `carried on` |
//! | `session-signed-out` | Says, by itself, as AIR's `sessionFailure`, that its sign-in ran out, then `carried on` |
//! | `session-error-fail` | Says, by itself, that the usage limit is reached, then ends its turn failed with the same, as AIR's `sessionFailure` |
//! | `compact-late` | Compacts its context, as `compact` does, but says its last report with the next message |
//! | `image-bad` | Shows an image in its words with no data, then `shown` |
//! | `context`, and anything after it | Says `context:` and the files the message came with (its `resource_link` and `resource` blocks), as JSON. Any message's are noted as `context:` and the block. With `--no-embed`, it says it takes no files' text |
//!
//! With `--in-use`, it refuses to open a session again, as Codex's
//! adapter does one open in another Codex client.
//! | `fail-command N` | Runs `false` in a terminal, which fails with exit code N; then `failed` |
//! | `cost` | Says the session has cost $0.0421, then 1200 tokens more, `spent`, and answers with what the turn spent |
//! | `image` | Shows a small image in its words, then `shown` |
//! | `ask-new` | As `ask`, with an answer between allow and reject of a kind no build knows, `allow_for_session` |
//!
//! It lists the sessions it kept two at a time, as pages, saying where the
//! next page starts in `nextCursor`.
//! | anything else | `echo:` and the message, in two pieces |
//!
//! Asked to stop a task (`_session/async_task/stop`), it says it stopped
//! `t1`, and that it did, and gives the notice "Task stopped by user", as
//! Claude Code's adapter does: as a notice to a client that can show them,
//! else as words; any other task it says it didn't stop.
//!
//! A message from another chat's agent comes framed as clackatoo frames
//! it, saying which chat sent it: the script is chosen by the message
//! inside. So is a notice from clackatoo itself, by what it says.
//!
//! Run as `fake_agent mcp --chat ID --socket PATH`, it relays MCP for a
//! chat's tools, as `clackatoo mcp` does.
//!
//! Each session has a mode (Manual, `default`, or Auto) and a model
//! (`haiku` or `sonnet`), as Claude Code's adapter offers them, starting
//! as Manual and Haiku, and each answer ends with how much context it uses.
//!
//! Run with `--log FILE`, it notes each session it's asked to close or
//! resume there, each new one it's asked for (`new CWD`, answered or not),
//! and what came before the message in a prompt of several
//! pieces of text, as a chat that moved to it sends what happened before:
//! `carried SESSION`, the text, then `end carried`. A message is the last
//! piece of its prompt.
//!
//! Run with `--codex`, it sends what Codex's adapter sends where that
//! differs: Codex's settings (its modes, Read-only to Full access, starting
//! at Auto review, and models, efforts and more), a notification of its
//! own with the account's email address, commands with their output in
//! `_meta.terminal_output_delta` rather than in their content, and
//! questions that call every change "Edit files". It has Codex's Plan mode
//! (`collaboration_mode`): `propose` in it says a plan and asks to
//! implement it, as Codex's plan review does, and approved, leaves Plan
//! mode (`config_option_update`) and says `implemented`; out of it,
//! `propose` says `changed the notes`. `warn` gives a warning, as a notice
//! to a client that can show one, else in Codex's words (`Warning: …`),
//! then says `warned`. With `--logged-out`, it
//! refuses sessions as Codex does when no one's logged in. With
//! `--broken`, it says why on stderr and exits before it starts. With
//! `--mute`, it never answers a request for a new session; with
//! `--mute-after N`, only the first N; with `--mute-init`, it never
//! answers `initialize`, as one still being fetched; with `--stubborn`,
//! it doesn't end when its stdin closes, as one stuck on a prompt to
//! unlock the keyring. With `--once FILE`, an absolute path, those four
//! hold only unless FILE is there, and it makes it: started again, it
//! answers, and ends. With `--slow-new MS`, it answers a request for a
//! new session only after MS milliseconds.
//!
//! With `--grandchild FILE`, an absolute path, it starts a process that
//! sleeps, holding its stdout and stderr, as `npx` starts node, and writes
//! that process's pid to FILE. With `--flood-errors`, it writes to stderr
//! without end, as fast as it's read. With `--linger FILE`, an absolute
//! path, once its stdin closes it takes 200 ms more, as an adapter writing
//! its session down, then makes FILE, and ends. With `--errors-first
//! FILE`, an absolute path, as it starts it writes 3 MiB to stderr, all
//! of it before it goes on, then makes FILE.
//!
//! It keeps sessions from before it started, in whatever directory it's
//! asked about, as an agent keeps the sessions of a terminal: `past-1`,
//! "Fix the parser", whose conversation edits `a.txt` in that directory,
//! and, as it went, asked to read it and to edit it; `past-2`, "Write the
//! docs"; and `past-odd`, whose title is long and of several lines.
//! `session/list` lists them, the sessions it made in that directory,
//! untitled, and two a daemon must leave out: one in another directory,
//! and one with an ID far too long. It notes the answers to what
//! `past-1` asked as `replay read: ANSWER` and `replay asked: OUTCOME`.
//! `session/load` of `past-task`, a session it doesn't list, tells "find
//! the parser" and what `task` does again, with the subagent's prompt as
//! the user's words, marked as the subagent's.
//! `session/load` tells a session's conversation again before it
//! answers, as Claude Code's and Codex's adapters do, noting `told
//! SESSION` once it has, and refuses a session it doesn't know.
//!
//! With `--no-load`, it says it can't load sessions, as an older adapter
//! would; with `--no-list`, that it can't list them; with `--mute-list`,
//! it never answers a request to list them. With `--slow-load MS`, it
//! waits MS milliseconds before telling a session it loads again, and with
//! `--replay-gap MS`, between its pieces, going on with what else it's
//! asked meanwhile. With `--notices-wait FILE`, an absolute path, it
//! answers a notice from clackatoo, `echo:` and what it says, only once
//! FILE is there, reading on meanwhile. With `--no-managed-mcp`, it says
//! it can't keep its own MCP servers out, as upstream's adapters can't.
//! With `--codex-steering`, it says it's Codex's adapter as clackatoo
//! pins it, which steers; `--codex-version=V` has it say version V.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn relay_mcp(args: &[String]) -> bool {
    if let [_, mcp, chat_flag, chat, socket_flag, socket, tail @ ..] = args
        && mcp == "mcp"
        && chat_flag == "--chat"
        && socket_flag == "--socket"
    {
        let chat = clackatoo_protocol::TerminalId(chat.parse().unwrap());
        let (input, output) = (std::io::stdin(), std::io::stdout());
        let token = std::env::var(clackatoo_daemon::mcp::TOKEN_VARIABLE).ok();
        let relayed = if let [flag, server] = tail
            && flag == "--server"
        {
            use std::os::fd::AsFd as _;
            clackatoo_daemon::managed_mcp::relay(
                socket.as_ref(),
                chat,
                server,
                token.as_deref().unwrap_or_default(),
                input.as_fd().try_clone_to_owned().unwrap().into(),
                output.as_fd().try_clone_to_owned().unwrap().into(),
            )
            .map_err(|e| e.to_string())
        } else {
            clackatoo_daemon::mcp::relay(socket.as_ref(), chat, token.as_deref(), input, output)
                .map_err(|e| e.to_string())
        };
        if let Err(err) = relayed {
            eprintln!("fake_agent mcp: {err}");
            std::process::exit(1);
        }
        return true;
    }
    false
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if relay_mcp(&args) {
        return;
    }
    let flag = |name: &str| args.iter().any(|arg| arg == name);
    let value = |name: &str| {
        (args.iter().position(|arg| arg == name)).and_then(|at| args.get(at + 1).cloned())
    };
    // Muted only the first time: the next one started finds the file.
    let first = value("--once").is_none_or(|file| {
        let path = std::path::Path::new(&file);
        let first = !path.exists();
        if first {
            std::fs::write(path, "").unwrap();
        }
        first
    });
    if flag("--broken") {
        eprintln!("npm ERR! notarget No matching version found for left-pad@^9");
        return;
    }
    let mut agent = Fake {
        log: value("--log"),
        codex: flag("--codex"),
        async_tasks: false,
        session_failure: false,
        notices: false,
        forms: false,
        elicited: None,
        woken: None,
        logged_out: flag("--logged-out"),
        in_use: flag("--in-use"),
        late_compaction: None,
        mute_init: first && flag("--mute-init"),
        answers: (flag("--mute").then_some(0))
            .or_else(|| value("--mute-after").map(|most| most.parse().unwrap()))
            .filter(|_| first),
        slow: value("--slow-new").map(|ms| std::time::Duration::from_millis(ms.parse().unwrap())),
        load: !flag("--no-load"),
        list: !flag("--no-list"),
        mute_list: flag("--mute-list"),
        slow_load: value("--slow-load")
            .map(|ms| std::time::Duration::from_millis(ms.parse().unwrap())),
        replay_gap: value("--replay-gap")
            .map(|ms| std::time::Duration::from_millis(ms.parse().unwrap())),
        notices_wait: value("--notices-wait"),
        sessions: BTreeMap::new(),
        settings: BTreeMap::new(),
        planning: BTreeSet::new(),
        tools: BTreeMap::new(),
        meta: BTreeMap::new(),
        waiting: None,
        waits: Vec::new(),
        asked: None,
        editing: None,
        images: Vec::new(),
    };
    if let Some(file) = value("--grandchild") {
        grandchild(&file);
    }
    if let Some(file) = value("--errors-first") {
        let errors = format!("{}\n", "e".repeat(3 * 1024 * 1024 - 1));
        std::io::stderr().write_all(errors.as_bytes()).unwrap();
        std::fs::write(file, "").unwrap();
    }
    if flag("--flood-errors") {
        std::thread::spawn(|| {
            let line = format!("{}\n", "x".repeat(1023));
            let mut errors = std::io::stderr().lock();
            while errors.write_all(line.as_bytes()).is_ok() {}
        });
    }
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if !agent.receive(&serde_json::from_str(&line).unwrap()) {
            break;
        }
    }
    if let Some(file) = value("--linger") {
        std::thread::sleep(std::time::Duration::from_millis(200));
        std::fs::write(file, "").unwrap();
    }
    // Stuck, as on a prompt to unlock the keyring: its stdin closing
    // doesn't end it.
    if first && flag("--stubborn") {
        loop {
            std::thread::sleep(std::time::Duration::from_mins(1));
        }
    }
}

#[allow(
    clippy::struct_excessive_bools,
    reason = "each a flag it was started with"
)]
struct Fake {
    /// Whether the client asked for AIR's `asyncTasks`.
    async_tasks: bool,
    /// Whether the client asked for AIR's `sessionFailure`.
    session_failure: bool,
    /// Whether the client can show notices.
    notices: bool,
    /// Whether the client can show forms and links to open.
    forms: bool,
    /// A message waiting on the user's answer to what it asked: its
    /// request's ID and session.
    elicited: Option<(Value, String)>,
    /// The session whose turn it took by itself waits to be cancelled.
    woken: Option<String>,
    images: Vec<tempfile::TempPath>,
    log: Option<String>,
    /// Sends what Codex's adapter sends.
    codex: bool,
    /// Refuses sessions, as no one's logged in.
    logged_out: bool,
    /// Refuses to open a session again, as Codex's adapter does one open
    /// in another Codex client (`thread_active_writer`).
    in_use: bool,
    /// The session whose compaction's last report is still to come, with
    /// its next message (`compact-late`).
    late_compaction: Option<String>,
    /// Never answers `initialize`, as one still being fetched.
    mute_init: bool,
    /// The most requests for a new session it answers, if it stops.
    answers: Option<usize>,
    /// How long it takes to answer a request for a new session, if it's
    /// slow to.
    slow: Option<std::time::Duration>,
    /// Can load a session, telling its conversation again.
    load: bool,
    /// Can list the sessions it kept.
    list: bool,
    /// Never answers a request to list its sessions.
    mute_list: bool,
    /// How long it waits before telling a session it loads again, if it's
    /// slow to, going on with other requests meanwhile.
    slow_load: Option<std::time::Duration>,
    /// How long it waits between the pieces of a session it tells again.
    replay_gap: Option<std::time::Duration>,
    /// The file, an absolute path, it answers a notice from clackatoo
    /// only once it's there, if any.
    notices_wait: Option<String>,
    /// Each session's working directory.
    sessions: BTreeMap<String, String>,
    /// Each session's mode and model.
    settings: BTreeMap<String, (String, String)>,
    /// The sessions in Codex's Plan mode (its `collaboration_mode`).
    planning: BTreeSet<String>,
    /// The MCP servers each session was given.
    tools: BTreeMap<String, Value>,
    /// The `_meta` each session was last opened with.
    meta: BTreeMap<String, Value>,
    /// A message waiting to be answered: its request's ID and session.
    waiting: Option<(Value, String)>,
    /// Messages answered only once cancelled, one a session: each
    /// request's ID and session.
    waits: Vec<(Value, String)>,
    /// A message waiting on the daemon's answer about a file: its
    /// request's ID, its session, and the tool call it's in, if any.
    asked: Option<(Value, String, Option<String>)>,
    /// A message waiting on permission to write a file itself: its
    /// request's ID, its session, the file's path and its new text.
    editing: Option<(Value, String, String, String)>,
}

/// Starts a process that sleeps, holding this one's stdout and stderr, as
/// `npx` starts node, and writes its pid to `file`, renamed into place, so
/// it's never read half written.
#[allow(
    clippy::zombie_processes,
    reason = "it's meant to outlive this one, and be stopped with it"
)]
fn grandchild(file: &str) {
    let sleeping = Command::new("sleep")
        .arg("1000")
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    let new = format!("{file}.new");
    std::fs::write(&new, sleeping.id().to_string()).unwrap();
    std::fs::rename(&new, file).unwrap();
}

/// The native Codex resource-link shape and Claude/MCP inline-image shape.
fn image_results(session: &str) -> tempfile::TempPath {
    use base64::Engine;
    let image = image::RgbImage::from_fn(400, 240, |x, y| {
        image::Rgb([
            u8::try_from(x * 200 / 400 + 30).unwrap(),
            u8::try_from(y * 180 / 240 + 40).unwrap(),
            130,
        ])
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    let path = tempfile::Builder::new()
        .suffix(".png")
        .tempfile()
        .unwrap()
        .into_temp_path();
    std::fs::write(&path, bytes.get_ref()).unwrap();
    for (id, title, content) in [
        (
            "linked-image",
            "View Image linked.png",
            json!({"type":"resource_link", "name":"linked.png", "uri":path.to_str().unwrap()}),
        ),
        (
            "inline-image",
            "Read inline.png",
            json!({"type":"image", "mimeType":"image/png", "data":base64::engine::general_purpose::STANDARD.encode(bytes.get_ref())}),
        ),
    ] {
        update(
            session,
            &json!({"sessionUpdate":"tool_call", "toolCallId":id, "title":title, "kind":"read", "status":"completed", "content":[{"type":"content", "content":content}]}),
        );
    }
    path
}

/// The plan `plan` asks to go ahead with.
const PLAN: &str =
    "## Plan\n\n1. Write the failing test.\n2. Fix `parse_line`.\n3. Run `cargo test`.";

fn send(message: &Value) {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{message}").unwrap();
    out.flush().unwrap();
}

fn reply(id: &Value, result: &Value) {
    send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }));
}

fn update(session: &str, update: &Value) {
    send(&json!({ "jsonrpc": "2.0", "method": "session/update",
                  "params": { "sessionId": session, "update": update } }));
}

fn say(session: &str, text: &str) {
    update(
        session,
        &json!({ "sessionUpdate": "agent_message_chunk",
                             "content": { "type": "text", "text": text } }),
    );
}

/// Answers `asked`, `stream N` and perhaps more, the message `id` in
/// `session`: says the numbers from 0 to N − 1, each followed by a space,
/// an update each, in one write, so they come as fast as they're read,
/// then `done`.
fn stream(id: &Value, session: &str, asked: &str) {
    let count: usize = (asked.split(' ').nth(1))
        .and_then(|count| count.parse().ok())
        .unwrap_or(0);
    // The updates differ only in their numbers, so they're written from a
    // template: building each as JSON would take longer than reading it.
    let mut before = json!({ "jsonrpc": "2.0", "method": "session/update",
                             "params": { "sessionId": session,
                                         "update": { "sessionUpdate": "agent_message_chunk",
                                                     "content": { "type": "text", "text": "@" } } } })
    .to_string();
    let after = before
        .split_off(before.find('@').unwrap())
        .replacen('@', " ", 1);
    let mut out = String::new();
    for number in 0..count {
        writeln!(out, "{before}{number}{after}").unwrap();
    }
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(out.as_bytes()).unwrap();
    stdout.flush().unwrap();
    drop(stdout);
    say(session, "done\n");
    done(id, "end_turn");
}

/// Answers `sleep-bg PATH` in `session`: starts `sleep` in the background,
/// in this process's group, as Claude Code's shells run, and writes its
/// pid to PATH, an absolute path, renamed into place; then says so as
/// `background` does, as task `t1`, which `finish` ends.
#[allow(
    clippy::zombie_processes,
    reason = "it's meant to outlive the turn, and be stopped with its agent"
)]
fn sleep_in_background(session: &str, path: &str) {
    serve_in_background(session, path, "t1", "Sleep");
}

/// Starts `sleep` in the background as [`sleep_in_background`] does, as
/// the task `task`, called `name`.
#[allow(
    clippy::zombie_processes,
    reason = "it's meant to outlive the turn, and be stopped with its agent"
)]
fn serve_in_background(session: &str, path: &str, task: &str, name: &str) {
    let sleeping = Command::new("sleep")
        .arg("1000")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let new = format!("{path}.new");
    std::fs::write(&new, sleeping.id().to_string()).unwrap();
    std::fs::rename(&new, path).unwrap();
    update(
        session,
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "bg", "title": "sleep 1000",
                 "kind": "execute", "status": "completed" }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "async_task_spawned", "asyncTaskId": task,
                 "name": name, "taskType": "shell", "description": name,
                 "showInTranscript": false, "canStop": true, "toolCallId": "bg" }),
    );
}

/// Answers `build PATH`, the message `id` in `session`, as a builder an
/// agent started works: serves something in the background, as
/// `sleep-bg PATH` does, as a task named by PATH's file name, NAME, says
/// `building NAME`, and goes on, reading on meanwhile, until the file
/// `PATH.go` is there, so a test says when it's done; then `built NAME`.
fn build(id: Value, session: String, path: &str) {
    let name = Path::new(path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    serve_in_background(&session, path, &name, &format!("Serve {name}"));
    say(&session, &format!("building {name}\n"));
    let gate = format!("{path}.go");
    std::thread::spawn(move || {
        while !Path::new(&gate).exists() {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        say(&session, &format!("built {name}\n"));
        done(&id, "end_turn");
    });
}

/// Answers `background-out DIR`, in `session`: as `background`, but its
/// output goes to `DIR/tasks/t1.output`, DIR an absolute path, which it
/// writes `listening on :3000`, and says where in a progress beat after
/// the spawn, as Claude Code's adapter does once the tool call's result
/// names the file; `tmp` for DIR is a folder of its own in Claude Code's
/// temp area, `$TMPDIR/claude-UID`. Then it says, of `t2`, an output
/// file that isn't Claude Code's, which the daemon leaves out.
fn background_with_output(session: &str, dir: &str) {
    // `tmp`: in Claude Code's own temp area, as the daemon has it.
    let dir = if dir == "tmp" {
        let uid = rustix::process::getuid().as_raw();
        let area = std::env::temp_dir().join(format!("claude-{uid}"));
        area.join(format!("fake-{}", std::process::id()))
    } else {
        Path::new(dir).to_owned()
    };
    let tasks = dir.join("tasks");
    std::fs::create_dir_all(&tasks).unwrap();
    let file = tasks.join("t1.output");
    std::fs::write(&file, "listening on :3000\n").unwrap();
    update(
        session,
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "bg", "title": "npm run dev",
                 "kind": "execute", "status": "completed" }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "async_task_spawned", "asyncTaskId": "t1",
                 "name": "Serve the docs", "taskType": "shell",
                 "description": "Serve the docs", "showInTranscript": false,
                 "canStop": true, "toolCallId": "bg" }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "async_task_progress", "asyncTaskId": "t1",
                 "outputFilePath": file.to_string_lossy() }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "async_task_spawned", "asyncTaskId": "t2",
                 "name": "Watch", "taskType": "shell", "canStop": true,
                 "outputFilePath": "/etc/passwd" }),
    );
}

/// Answers `stream-slow N MS`, the message `id` in `session`: says the
/// numbers from 0 to N − 1, each followed by a space, MS milliseconds
/// apart, as an agent thinking as it writes, then `done`. It reads
/// nothing meanwhile.
fn stream_slowly(id: &Value, session: &str, asked: &str) {
    let mut words = asked.split(' ').skip(1);
    let mut number = || -> u64 { words.next().and_then(|n| n.parse().ok()).unwrap_or(0) };
    let (count, gap) = (number(), number());
    for number in 0..count {
        if number > 0 {
            std::thread::sleep(std::time::Duration::from_millis(gap));
        }
        say(session, &format!("{number} "));
    }
    say(session, "done\n");
    done(id, "end_turn");
}

/// Answers `deploy PATH`, the message `id` in `session`, as an agent runs
/// `scripts/deploy --wait`: a command in its turn, which the turn waits
/// for, in this process's group, and which runs until the file `PATH.go`
/// is there, or, if the message goes on, after a line's end, that, with
/// `sh -c`. It writes the command's pid to PATH, an absolute path, renamed
/// into place, and once the command has finished, says so, and
/// `deployed`. It reads on meanwhile.
fn deploy(id: Value, session: String, asked: &str) {
    update(
        &session,
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "deploy",
                 "title": "scripts/deploy --wait", "kind": "execute",
                 "status": "in_progress" }),
    );
    let (path, command) = asked.split_once('\n').unwrap_or((asked, ""));
    let gate = format!("{path}.go");
    let wait = r#"while [ ! -e "$1" ]; do sleep 0.05; done"#;
    let command = if command.is_empty() { wait } else { command };
    let mut running = Command::new("sh")
        .args(["-c", command, "sh", &gate])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let new = format!("{path}.new");
    std::fs::write(&new, running.id().to_string()).unwrap();
    std::fs::rename(&new, path).unwrap();
    std::thread::spawn(move || {
        let status = running.wait().unwrap();
        update(
            &session,
            &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "deploy",
                     "status": if status.success() { "completed" } else { "failed" },
                     "content": [{ "type": "content", "content": { "type": "text",
                                   "text": format!("```console\n{status}\n```") } }] }),
        );
        say(&session, "deployed\n");
        done(&id, "end_turn");
    });
}

/// Says the account's limits as Claude Code's adapter says a
/// subscription's, one at a time, in `usage_update`'s `_meta` with the
/// context again, and says `limits`: five hours' 42% used, and the week's
/// reached, at a time that's nonsense.
fn say_limits(session: &str) {
    for info in [
        json!({ "status": "allowed", "rateLimitType": "five_hour",
                "utilization": 0.42, "resetsAt": 1_760_018_400 }),
        json!({ "status": "rejected", "rateLimitType": "seven_day", "resetsAt": 1e300 }),
    ] {
        update(
            session,
            &json!({ "sessionUpdate": "usage_update", "used": 84_000, "size": 200_000,
                     "_meta": { "_claude/rateLimit": info,
                                "_claude/model": "claude-haiku-4-5" } }),
        );
    }
    say(session, "limits\n");
}

/// Writes `text` to the file at `path`, as tool call `td`, as Claude
/// Code's tools do, then says so as its adapter does: the tool call
/// finished, then what it changed, the file's old and new text, in an
/// update of its own.
fn write_itself(session: &str, path: &str, text: &str) {
    let old = std::fs::read_to_string(path).ok();
    std::fs::write(path, text).unwrap();
    update(
        session,
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "td",
                 "status": "completed" }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "td",
                 "content": [{ "type": "diff", "path": path,
                               "oldText": old, "newText": text }],
                 "locations": [{ "path": path, "line": 1 }] }),
    );
}

/// Tells `past-1`'s conversation again, as loading it does: two messages,
/// the first in two pieces, and what the agent did with each, an edit to
/// `a.txt` in `cwd` among it, and how full its account's 5-hour limit was
/// then, 99%.
fn tell_again(session: &str, cwd: &str, gap: Option<std::time::Duration>) {
    let pause = || {
        if let Some(gap) = gap {
            std::thread::sleep(gap);
        }
    };
    let user = |text: &str| {
        pause();
        update(
            session,
            &json!({ "sessionUpdate": "user_message_chunk",
                     "content": { "type": "text", "text": text } }),
        );
    };
    let path = format!("{cwd}/a.txt");
    user("fix the parser");
    user("in src/parse.rs");
    pause();
    say(session, "Looking.");
    // How its account's limits stood long ago, as Claude Code's adapter
    // tells a session again: never to be taken as how they stand now.
    update(
        session,
        &json!({ "sessionUpdate": "usage_update", "used": 9_000, "size": 200_000,
                 "_meta": { "_claude/rateLimit": { "status": "allowed_warning",
                     "rateLimitType": "five_hour", "utilization": 0.99 } } }),
    );
    // What it asked as it worked, long ago: the daemon turns both down.
    send(
        &json!({ "jsonrpc": "2.0", "id": "f-replay", "method": "fs/read_text_file",
                  "params": { "sessionId": session, "path": path } }),
    );
    send(
        &json!({ "jsonrpc": "2.0", "id": "p-replay", "method": "session/request_permission",
                  "params": { "sessionId": session,
                              "toolCall": { "toolCallId": "r1", "title": "Edit a.txt" },
                              "options": [{ "optionId": "allow", "name": "Allow",
                                            "kind": "allow_once" }] } }),
    );
    pause();
    update(
        session,
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "r1", "title": "Edit a.txt",
                 "kind": "edit", "status": "completed",
                 "content": [{ "type": "diff", "path": path,
                               "oldText": "old\n", "newText": "new\n" }],
                 "locations": [{ "path": path, "line": 1 }] }),
    );
    pause();
    // Its to-do list as it last gave it, which the chat shows again.
    give_plan(session, "x>");
    say(session, "Fixed.");
    user("thanks");
    pause();
    say(session, "You're welcome.");
}

/// Hands a search to a subagent, as Claude Code's adapter says its Task
/// tool's work to a client that asked for `forwardSubagentText`: the Task
/// call, `toolu_task`, then what the subagent says and the tools it uses,
/// each marked with that call in `_meta.claudeCode.parentToolUseId` (a
/// call asked about first, `toolu_grep`, only once an update names it,
/// and a finished call's update without it), then the Task's result. Told
/// again as a session loads, the subagent's prompt comes as the user's
/// words, marked so too.
fn delegate(session: &str, told_again: bool) {
    let from = json!({ "claudeCode": { "parentToolUseId": "toolu_task" } });
    let prompt = "Find where lines are parsed.";
    update(
        session,
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "toolu_task",
                 "title": "Find the parser", "kind": "think", "status": "pending",
                 "rawInput": { "description": "Find the parser", "prompt": prompt,
                               "subagent_type": "Explore" },
                 "content": [{ "type": "content", "content": { "type": "text", "text": prompt } }],
                 "_meta": { "claudeCode": { "toolName": "Agent" },
                            "jetbrains": { "air": { "subagent": true } } } }),
    );
    if told_again {
        update(
            session,
            &json!({ "sessionUpdate": "user_message_chunk",
                     "content": { "type": "text", "text": prompt }, "_meta": from }),
        );
    }
    for text in ["I'll look", " in src."] {
        update(
            session,
            &json!({ "sessionUpdate": "agent_message_chunk",
                     "content": { "type": "text", "text": text }, "_meta": from }),
        );
    }
    update(
        session,
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "toolu_read",
                 "title": "Read /src/parse.rs", "kind": "read", "status": "in_progress",
                 "locations": [{ "path": "/src/parse.rs" }], "_meta": from }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "toolu_read",
                 "status": "completed" }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "tool_call", "toolCallId": "toolu_grep",
                 "title": "grep -n parse_line", "kind": "search", "status": "pending" }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "toolu_grep",
                 "status": "completed", "_meta": from }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "agent_message_chunk",
                 "content": { "type": "text", "text": "It's parse_line." }, "_meta": from }),
    );
    update(
        session,
        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "toolu_task",
                 "status": "completed",
                 "content": [{ "type": "content", "content": { "type": "text",
                               "text": "Lines are parsed in src/parse.rs, parse_line." } }] }),
    );
    say(session, "The parser is in src/parse.rs.");
}

/// Gives the slash commands `spec` says in `session`, as `commands`
/// does: a word each, `NAME` or `NAME:HINT`.
fn give_commands(session: &str, spec: &str) {
    let commands: Vec<Value> = (spec.split_whitespace())
        .map(|word| {
            let (name, hint) = word
                .split_once(':')
                .map_or((word, None), |(n, h)| (n, Some(h)));
            let mut command = json!({ "name": name, "description": format!("Does {name}") });
            if let Some(hint) = hint {
                command["input"] = json!({ "hint": hint });
            }
            command
        })
        .collect();
    update(
        session,
        &json!({ "sessionUpdate": "available_commands_update", "availableCommands": commands }),
    );
}

/// Gives the plan `states` says in `session`, as `plan` does.
fn give_plan(session: &str, states: &str) {
    let entries: Vec<Value> = (states.chars().enumerate())
        .map(|(index, state)| {
            let how = match state {
                'x' => "completed",
                '>' => "in_progress",
                _ => "pending",
            };
            json!({ "content": format!("Step {}", index + 1), "priority": "medium",
                    "status": how })
        })
        .collect();
    update(
        session,
        &json!({ "sessionUpdate": "plan", "entries": entries }),
    );
}

/// Hangs up in `session`, answering the message `id`, as `hang-up` says:
/// then waits, still running, until it's stopped, or until `until`, a
/// path, is there, says `late` to each of the messages `waiting`, as a
/// turn still going, answers them, and exits.
fn hang_up(session: &str, id: &Value, until: Option<&str>, waiting: &[(Value, String)]) -> ! {
    // Nothing reads what the daemon writes from now on, so its answer
    // fails. Then a pause, as if thinking: an empty pipe isn't the end of
    // what it says. It asks twice, a pause apart: a program another thread
    // of a test is starting may hold its input open a moment, until it
    // runs, and the first answer then goes through.
    let nothing = std::fs::File::open("/dev/null").unwrap();
    rustix::stdio::dup2_stdin(&nothing).unwrap();
    for asked in ["f1", "f2"] {
        send(
            &json!({ "jsonrpc": "2.0", "id": asked, "method": "fs/read_text_file",
                      "params": { "sessionId": session, "path": "/dev/null" } }),
        );
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    say(session, "still here\n");
    done(id, "end_turn");
    // Still running, so it's found to have gone only because answering it
    // failed, not because it exited.
    let Some(until) = until else {
        loop {
            std::thread::park();
        }
    };
    while !std::path::Path::new(until).exists() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    for (id, session) in waiting {
        say(session, "late\n");
        done(id, "end_turn");
    }
    std::process::exit(0);
}

/// A small PNG, a red and blue gradient, in base64.
fn small_png() -> String {
    use base64::Engine;
    let image = image::RgbImage::from_fn(96, 64, |x, y| {
        image::Rgb([
            u8::try_from(200 - x).unwrap(),
            60,
            u8::try_from(y * 3 + 40).unwrap(),
        ])
    });
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    base64::engine::general_purpose::STANDARD.encode(bytes.get_ref())
}

fn done(id: &Value, reason: &str) {
    reply(id, &json!({ "stopReason": reason }));
}

/// A session's settings, as Codex's adapter gives them.
fn codex_options((mode, model): &(String, String), planning: bool) -> Value {
    let collaboration = if planning { "plan" } else { "default" };
    json!([
        { "id": "mode", "name": "Mode", "category": "mode", "type": "select", "currentValue": mode,
          "options": [
              { "value": "read-only", "name": "Read-only" },
              { "value": "workspace-write", "name": "Workspace access" },
              { "value": "agent", "name": "Auto review" },
              { "value": "agent-full-access", "name": "Full access" }] },
        { "id": "collaboration_mode", "name": "Collaboration mode",
          "category": "collaboration_mode", "type": "select", "currentValue": collaboration,
          "options": [{ "value": "default", "name": "Default" },
                      { "value": "plan", "name": "Plan", "description": "Plan before making changes" }] },
        { "id": "model", "name": "Model", "category": "model", "type": "select", "currentValue": model,
          "options": [{ "value": "gpt-6-astra", "name": "6 Astra" },
                      { "value": "gpt-6-luna", "name": "6 Luna" }] },
        { "id": "reasoning_effort", "name": "Reasoning effort", "category": "thought_level",
          "type": "select", "currentValue": "high",
          "options": [{ "value": "low", "name": "Low" }, { "value": "high", "name": "High" }] },
        { "id": "fast-mode", "name": "Fast mode", "category": "model_config", "type": "select",
          "currentValue": "off",
          "options": [{ "value": "off", "name": "Off" }, { "value": "on", "name": "On" }] },
    ])
}

/// A session's settings, as Claude Code's adapter gives them.
fn config_options((mode, model): &(String, String)) -> Value {
    json!([
        { "id": "mode", "name": "Mode", "category": "mode", "type": "select", "currentValue": mode,
          "options": [{ "value": "default", "name": "Manual" }, { "value": "auto", "name": "Auto" }] },
        { "id": "model", "name": "Model", "category": "model", "type": "select", "currentValue": model,
          "options": [{ "value": "haiku", "name": "Haiku" }, { "value": "sonnet", "name": "Sonnet" }] },
    ])
}

impl Fake {
    /// Notes `line` in the log, if there is one.
    fn note(&self, line: &str) {
        if let Some(log) = &self.log {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(log)
                .unwrap();
            writeln!(file, "{line}").unwrap();
        }
    }

    /// A new session's settings.
    fn starting_settings(&self) -> (String, String) {
        if self.codex {
            ("agent".to_owned(), "gpt-6-astra".to_owned())
        } else {
            ("default".to_owned(), "haiku".to_owned())
        }
    }

    /// A session's settings, as the agent impersonated gives them, in
    /// Codex's Plan mode if `planning`: with `--no-modes`, none of them a
    /// mode.
    fn options(&self, settings: &(String, String), planning: bool) -> Value {
        let mut options = if self.codex {
            codex_options(settings, planning)
        } else {
            config_options(settings)
        };
        if std::env::args().any(|arg| arg == "--no-modes")
            && let Some(options) = options.as_array_mut()
        {
            options.retain(|option| option["category"] != "mode");
        }
        options
    }

    /// Answers `initialize`, and as Codex's adapter does, says who's
    /// logged in.
    fn initialize(&self, id: &Value) {
        self.note("initialized");
        reply(
            id,
            &json!({
                "protocolVersion": 1,
                "agentCapabilities": {
                    "loadSession": self.load,
                    "promptCapabilities": {
                        "image": !std::env::args().any(|arg| arg == "--no-images"),
                        "embeddedContext": !std::env::args().any(|arg| arg == "--no-embed"),
                    },
                    "sessionCapabilities": if self.list {
                        json!({ "close": {}, "resume": {}, "list": {} })
                    } else {
                        json!({ "close": {}, "resume": {} })
                    },
                },
                "agentInfo": if std::env::args().any(|a| a == "--codex-steering") { json!({ "name": "@agentclientprotocol/codex-acp", "version": std::env::args().find_map(|a| a.strip_prefix("--codex-version=").map(str::to_owned)).unwrap_or_else(|| "2.12.1+clackatoo.1".to_owned()) }) } else if std::env::args().any(|a| a == "--steering") { json!({ "name": "@agentclientprotocol/claude-agent-acp", "version": "0.98.0" }) } else { json!({ "name": "fake-agent", "version": "0" }) },
                "_meta": { "clackatoo":{"managedMcp":!std::env::args().any(|a| a == "--no-managed-mcp")}, "steering": { "supported": std::env::args().any(|a| a == "--steering" || a == "--codex-steering") } },
                "authMethods": [],
            }),
        );
        if self.codex {
            send(&json!({ "jsonrpc": "2.0", "method": "_auth/status_update",
                          "params": { "authStatus": { "kind": "account",
                              "account": { "email": "someone@example.com" } } } }));
        }
    }

    /// Acts on a message. Returns whether to carry on.
    #[expect(clippy::too_many_lines, reason = "a match of what the agent is sent")]
    fn receive(&mut self, message: &Value) -> bool {
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        let params = &message["params"];
        let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
        match message.get("method").and_then(Value::as_str) {
            Some("initialize") if self.mute_init => {}
            Some("initialize") => {
                let air = (params.pointer("/clientCapabilities/_meta/jetbrains/air"))
                    .filter(|air| air["version"] == 1)
                    .and_then(|air| air["capabilities"].as_array());
                let asked =
                    |what: &str| air.is_some_and(|air| air.iter().any(|asked| asked == what));
                self.async_tasks = asked("asyncTasks");
                self.session_failure = asked("sessionFailure");
                self.notices = params
                    .pointer("/clientCapabilities/session/notices")
                    .is_some_and(Value::is_object);
                self.forms = params
                    .pointer("/clientCapabilities/elicitation/form")
                    .is_some_and(Value::is_object);
                self.initialize(&id);
            }
            Some("_session/async_task/stop") => {
                let stopped = params["asyncTaskId"] == "t1";
                if stopped {
                    update(
                        &session,
                        &json!({ "sessionUpdate": "async_task_state_update",
                                 "asyncTaskId": "t1", "state": "stopped" }),
                    );
                    if self.notices {
                        update(
                            &session,
                            &json!({ "sessionUpdate": "notice", "severity": "info",
                                     "title": "Task stopped by user", "description": "Serve the docs." }),
                        );
                    } else {
                        say(&session, "**Task stopped by user:** Serve the docs.");
                    }
                }
                reply(&id, &json!({ "stopped": stopped }));
            }
            Some("session/new" | "session/resume" | "session/load")
                if std::env::args().any(|a| a.starts_with("--antigravity-login")) =>
            {
                let line = "Open the following link to authenticate the ACP server: https://accounts.google.com/o/oauth2/v2/auth?state=never-log-this";
                if std::env::args().any(|a| a == "--antigravity-login-stdout") {
                    println!("{line}");
                    std::io::stdout().flush().unwrap();
                } else {
                    eprintln!("{line}");
                }
            }
            Some("session/new" | "session/resume" | "session/load") if self.logged_out => {
                send(&json!({
                "jsonrpc": "2.0", "id": id,
                "error": { "code": -32000, "message": "Authentication required" } }));
            }
            Some("session/new") if self.answers.is_some_and(|most| self.sessions.len() >= most) => {
                self.note(&format!(
                    "new {}",
                    params["cwd"].as_str().unwrap_or_default()
                ));
            }
            Some("session/new") => {
                self.note(&format!(
                    "new {}",
                    params["cwd"].as_str().unwrap_or_default()
                ));
                let session = format!("s{}", self.sessions.len() + 1);
                self.sessions
                    .insert(session.clone(), params["cwd"].as_str().unwrap().to_owned());
                self.tools
                    .insert(session.clone(), params["mcpServers"].clone());
                self.meta.insert(session.clone(), params["_meta"].clone());
                let settings = self.starting_settings();
                let options = self.options(&settings, false);
                self.settings.insert(session.clone(), settings);
                let result = json!({ "sessionId": session, "configOptions": options });
                match self.slow {
                    Some(slow) => {
                        std::thread::spawn(move || {
                            std::thread::sleep(slow);
                            reply(&id, &result);
                        });
                    }
                    None => reply(&id, &result),
                }
            }
            Some("session/load" | "session/resume") if self.in_use => {
                send(
                    &json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32600,
                    "message": "Invalid request: This Codex session is in use by another Codex client.",
                    "data": { "reason": "thread_active_writer", "threadId": session } } }),
                );
            }
            // As after a crash: the settings are back where they started.
            Some("session/resume") => {
                self.note(&format!("resumed {session}"));
                self.sessions
                    .insert(session.clone(), params["cwd"].as_str().unwrap().to_owned());
                self.tools
                    .insert(session.clone(), params["mcpServers"].clone());
                self.meta.insert(session.clone(), params["_meta"].clone());
                let settings = self.starting_settings();
                let options = self.options(&settings, false);
                self.settings.insert(session, settings);
                reply(&id, &json!({ "configOptions": options }));
            }
            Some("session/list") if self.mute_list => {}
            Some("session/list") => {
                let cwd = params["cwd"].as_str().unwrap_or_default();
                let messy = format!("  Many\nlines\tand {}", "x".repeat(300));
                let mut sessions = vec![
                    json!({ "sessionId": "past-1", "cwd": cwd, "title": "Fix the parser",
                            "updatedAt": "2026-10-12T09:00:00Z" }),
                    json!({ "sessionId": "past-2", "cwd": cwd, "title": "Write the docs",
                            "updatedAt": "2026-10-13T08:00:00Z" }),
                    json!({ "sessionId": "past-odd", "cwd": cwd, "title": messy,
                            "updatedAt": "2026-10-01T08:00:00Z" }),
                    // Elsewhere, and an ID no agent gives: both left out.
                    json!({ "sessionId": "elsewhere", "cwd": "/elsewhere",
                            "updatedAt": "2026-10-13T09:00:00Z" }),
                    json!({ "sessionId": "x".repeat(1000), "cwd": cwd }),
                ];
                for (session, dir) in &self.sessions {
                    if dir == cwd {
                        sessions.push(json!({ "sessionId": session, "cwd": dir }));
                    }
                }
                // Two a page, as an agent with many lists them in pages.
                let from: usize = (params["cursor"].as_str())
                    .and_then(|cursor| cursor.parse().ok())
                    .unwrap_or(0);
                let page: Vec<Value> = sessions.iter().skip(from).take(2).cloned().collect();
                let mut answer = json!({ "sessions": page });
                if from + 2 < sessions.len() {
                    answer["nextCursor"] = (from + 2).to_string().into();
                }
                reply(&id, &answer);
            }
            Some("session/load") if self.load => {
                let cwd = params["cwd"].as_str().unwrap().to_owned();
                if !session.starts_with("past-") && !self.sessions.contains_key(&session) {
                    send(&json!({ "jsonrpc": "2.0", "id": id,
                                  "error": { "code": -32002, "message": "no such session" } }));
                    return true;
                }
                self.note(&format!("loaded {session}"));
                self.sessions.insert(session.clone(), cwd.clone());
                self.tools
                    .insert(session.clone(), params["mcpServers"].clone());
                self.meta.insert(session.clone(), params["_meta"].clone());
                let settings = self.starting_settings();
                let options = self.options(&settings, false);
                self.settings.insert(session.clone(), settings);
                let (slow, gap, log) = (self.slow_load, self.replay_gap, self.log.clone());
                let load = move || {
                    if let Some(slow) = slow {
                        std::thread::sleep(slow);
                    }
                    if session == "past-1" {
                        tell_again(&session, &cwd, gap);
                    }
                    if session == "past-task" {
                        update(
                            &session,
                            &json!({ "sessionUpdate": "user_message_chunk",
                                     "content": { "type": "text", "text": "find the parser" } }),
                        );
                        delegate(&session, true);
                    }
                    // Noted before the answer, which may be all a test
                    // waits for.
                    if let Some(log) = log {
                        let mut file = (std::fs::OpenOptions::new().create(true).append(true))
                            .open(log)
                            .unwrap();
                        writeln!(file, "told {session}").unwrap();
                    }
                    reply(&id, &json!({ "configOptions": options }));
                };
                // Slow, it goes on with what else it's asked meanwhile.
                if slow.is_some() || gap.is_some() {
                    std::thread::spawn(load);
                } else {
                    load();
                }
            }
            Some("session/set_config_option") => {
                let value = params["value"].as_str().unwrap_or_default().to_owned();
                let mut settings = self.settings.get(&session).cloned().unwrap_or_default();
                match params["configId"].as_str() {
                    Some("mode") => settings.0 = value,
                    Some("model") => settings.1 = value,
                    Some("collaboration_mode") if value == "plan" => {
                        self.planning.insert(session.clone());
                    }
                    Some("collaboration_mode") => {
                        self.planning.remove(&session);
                    }
                    _ => {}
                }
                let planning = self.planning.contains(&session);
                reply(
                    &id,
                    &json!({ "configOptions": self.options(&settings, planning) }),
                );
                self.settings.insert(session, settings);
            }
            Some("session/close") => {
                self.note(&format!("closed {session}"));
                reply(&id, &json!({}));
            }
            Some("_session/steering") => {
                assert_eq!(
                    params
                        .pointer("/_meta/steering/idleBehavior")
                        .and_then(Value::as_str),
                    Some("promptRequired")
                );
                if let Some(at) = self.waits.iter().position(|(_, s)| s == &session) {
                    let text = params["prompt"][0]["text"].as_str().unwrap_or("");
                    say(&session, &format!("steered: {text}"));
                    reply(&id, &json!({"outcome": "injected"}));
                    if text != "keep-working" {
                        let (prompt, _) = self.waits.remove(at);
                        done(&prompt, "end_turn");
                    }
                } else {
                    reply(&id, &json!({"outcome": "promptRequired"}));
                }
            }
            Some("session/cancel") => self.cancel(&session),
            Some("session/prompt") => {
                let mut context = Vec::new();
                for block in params["prompt"].as_array().into_iter().flatten() {
                    if block["type"] == "image" {
                        self.note(&format!("image: {block}"));
                    }
                    if block["type"] == "resource" || block["type"] == "resource_link" {
                        self.note(&format!("context: {block}"));
                        context.push(block.clone());
                    }
                }
                let blocks: Vec<&str> = (params["prompt"].as_array().into_iter().flatten())
                    .filter_map(|block| block["text"].as_str())
                    .collect();
                let Some((text, before)) = blocks.split_last() else {
                    return true;
                };
                for carried in before {
                    self.note(&format!("carried {session}\n{carried}\nend carried"));
                }
                let text = (*text).to_owned();
                if text.starts_with("context") {
                    say(&session, &format!("context: {}\n", Value::from(context)));
                    done(&id, "end_turn");
                    return true;
                }
                return self.prompt(id, session, &text);
            }
            None if id == "f-replay" => {
                let answer = if message["error"].is_object() {
                    "refused"
                } else {
                    "answered"
                };
                self.note(&format!("replay read: {answer}"));
            }
            None if id == "p-replay" => {
                let outcome = message["result"]["outcome"]["outcome"]
                    .as_str()
                    .unwrap_or("?");
                self.note(&format!("replay asked: {outcome}"));
            }
            // The answer about a file.
            None if id == "f1" => {
                if let Some((id, session, tool)) = self.asked.take() {
                    let answer = match (&message["result"]["content"], &message["error"]) {
                        (_, Value::Object(error)) => format!("error: {}", error["message"]),
                        (Value::String(text), _) => format!("read: {text}"),
                        _ => "wrote".to_owned(),
                    };
                    if let Some(tool) = tool {
                        update(
                            &session,
                            &json!({ "sessionUpdate": "tool_call_update",
                                     "toolCallId": tool, "status": "completed" }),
                        );
                    }
                    say(&session, &answer);
                    done(&id, "end_turn");
                }
            }
            // The answer to what it asked the user.
            None if id == "e1" => {
                let answer = match &message["error"] {
                    Value::Object(error) => format!("error {}", error["code"]),
                    _ => message["result"].to_string(),
                };
                if self.elicited.is_none() {
                    self.note(&format!("answered later: {answer}"));
                }
                if let Some((id, session)) = self.elicited.take() {
                    let answer = match &message["error"] {
                        Value::Object(error) => format!("error {}", error["code"]),
                        _ => message["result"].to_string(),
                    };
                    say(&session, &format!("answered: {answer}\n"));
                    done(&id, "end_turn");
                }
            }
            // The answer to Codex's asking to implement its plan.
            None if id == "plan-review" => self.plan_reviewed(message),
            // The answer to the permission asked for.
            None if id == "p1" => {
                let picked = message["result"]["outcome"]["optionId"]
                    .as_str()
                    .unwrap_or("nothing");
                if let Some((id, session)) = self.waiting.take() {
                    if self.codex {
                        update(
                            &session,
                            &json!({ "sessionUpdate": "tool_call_update",
                                     "toolCallId": "t2", "status": "completed" }),
                        );
                    }
                    say(&session, &format!("picked {picked}\n"));
                    done(&id, "end_turn");
                }
            }
            // The answer to the permission to write a file, or nothing.
            _ => self.edit_answered(&id, message),
        }
        true
    }

    /// Answers `tool` or `ask` as Codex's adapter would.
    fn codex_prompt(&mut self, id: Value, session: String, text: &str) {
        match text {
            "tool" => {
                // A command, as Codex's adapter runs one: a terminal the
                // client never made in its content, and its output in
                // pieces beside.
                let terminal = json!({ "terminal_info": { "cwd": "/", "terminal_id": "e1" } });
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "e1",
                             "kind": "execute", "title": "ls", "status": "in_progress",
                             "content": [{ "type": "terminal", "terminalId": "e1" }],
                             "_meta": terminal }),
                );
                for data in ["notes", ".txt\n", "todo.txt\n"] {
                    update(
                        &session,
                        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "e1",
                                 "_meta": { "terminal_output_delta":
                                     { "data": data, "terminal_id": "e1" } } }),
                    );
                }
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "e1",
                             "status": "completed",
                             "_meta": { "terminal_exit": { "exit_code": 0, "terminal_id": "e1" } } }),
                );
                say(&session, "done\n");
                done(&id, "end_turn");
            }
            "ask" => {
                // A change to a file, shown whole before it's made, then
                // asked about by a title that says nothing of it.
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "t2",
                             "kind": "edit", "title": "Editing files", "status": "in_progress",
                             "content": [{ "type": "diff", "path": "/notes.txt",
                                           "oldText": "hi\n", "newText": "bye\n",
                                           "_meta": { "kind": "update" } }] }),
                );
                send(
                    &json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": "t2", "title": "Edit files", "kind": "edit",
                                      "status": "pending",
                                      "locations": [{ "path": "/notes.txt" }] },
                        "options": [
                            { "optionId": "allow_once", "name": "Yes, proceed", "kind": "allow_once" },
                            { "optionId": "cancel", "name": "No", "kind": "reject_once" },
                        ] } }),
                );
                self.waiting = Some((id, session));
            }
            // In Plan mode, a plan, then asking to implement it, as Codex's
            // adapter does once a turn in Plan mode has finished one.
            "propose" if self.planning.contains(&session) => {
                say(&session, "1. Change the notes.\n");
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "plan-review:i1",
                             "title": "Implement this plan?", "kind": "switch_mode",
                             "status": "pending", "rawInput": { "plan": "1. Change the notes." } }),
                );
                send(
                    &json!({ "jsonrpc": "2.0", "id": "plan-review", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": "plan-review:i1", "title": "Implement this plan?",
                                      "kind": "switch_mode", "status": "pending",
                                      "rawInput": { "plan": "1. Change the notes." } },
                        "options": [
                            { "optionId": "implement_plan", "name": "Yes, implement this plan", "kind": "allow_once" },
                            { "optionId": "revise_plan", "name": "No, and tell Codex what to do differently", "kind": "reject_once" },
                        ] } }),
                );
                self.waiting = Some((id, session));
            }
            "propose" => {
                say(&session, "changed the notes\n");
                done(&id, "end_turn");
            }
            // A warning, as a notice to a client that can show one, else
            // as Codex's adapter words it.
            "warn" => {
                if self.notices {
                    update(
                        &session,
                        &json!({ "sessionUpdate": "notice", "severity": "warning",
                                 "title": "Heads up: the sandbox is off" }),
                    );
                } else {
                    say(&session, "Warning: Heads up: the sandbox is off\n\n");
                }
                say(&session, "warned\n");
                done(&id, "end_turn");
            }
            _ => {}
        }
    }

    /// Codex's plan was approved, or not, in `message`: approved, it leaves
    /// Plan mode, says so, and implements the plan in the same turn.
    fn plan_reviewed(&mut self, message: &Value) {
        let Some((id, session)) = self.waiting.take() else {
            return;
        };
        let approved = message["result"]["outcome"]["optionId"] == "implement_plan";
        update(
            &session,
            &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "plan-review:i1",
                     "status": "completed" }),
        );
        if approved {
            self.planning.remove(&session);
            let settings = self.settings.get(&session).cloned().unwrap_or_default();
            update(
                &session,
                &json!({ "sessionUpdate": "config_option_update",
                         "configOptions": self.options(&settings, false) }),
            );
            say(&session, "implemented\n");
        } else {
            say(&session, "kept planning\n");
        }
        done(&id, "end_turn");
    }

    /// Answers the scripts of what agents say of a turn beyond their
    /// words, `retry` to `ask-new`, the message `id` in `session`.
    /// Returns whether `text` was one.
    #[allow(clippy::too_many_lines, reason = "one arm for each script, most short")]
    fn facts(&mut self, id: &Value, session: &str, text: &str) -> bool {
        match text {
            "retry" | "retry-wait" => {
                let meta = if self.codex {
                    json!({ "codex": { "error": { "message": "Reconnecting... 1/5",
                        "codexErrorInfo": null, "turnId": "turn-1", "willRetry": true } } })
                } else if self.session_failure {
                    json!({ "jetbrains": { "air": { "version": 1, "sessionFailure": {
                        "id": "u1:error", "revision": 1, "category": "service",
                        "severity": "warning", "title": "Retrying Claude, attempt 1 of 10.",
                        "actions": [] } } } })
                } else {
                    json!({})
                };
                update(
                    session,
                    &json!({ "sessionUpdate": "session_info_update", "_meta": meta }),
                );
                if text == "retry-wait" {
                    self.waits.push((id.clone(), session.to_owned()));
                } else {
                    say(session, "recovered\n");
                    done(id, "end_turn");
                }
            }
            "signed-out" => send(&json!({ "jsonrpc": "2.0", "id": id,
                "error": { "code": -32000, "message": "Authentication required" } })),
            "usage-limit" if self.codex => send(&json!({ "jsonrpc": "2.0", "id": id,
                "error": { "code": -32603, "message": "Internal error", "data": {
                    "message": "You've hit your usage limit. Try again at 3:05 PM.",
                    "codexErrorInfo": "usageLimitExceeded" } } })),
            "usage-limit" if self.session_failure => reply(
                id,
                &json!({ "stopReason": "end_turn",
                    "usage": { "totalTokens": 0, "inputTokens": 0, "outputTokens": 0 },
                    "_meta": { "jetbrains": { "air": { "version": 1, "sessionFailure": {
                        "id": "u1:error", "revision": 1, "category": "limit",
                        "severity": "error", "title": "You've hit your limit · resets 3pm",
                        "actions": [] } } } } }),
            ),
            "conversation-full" => reply(
                id,
                &json!({ "stopReason": "end_turn",
                    "_meta": { "jetbrains": { "air": { "version": 1, "sessionFailure": {
                        "id": "u1:error", "revision": 1, "category": "limit",
                        "severity": "error", "title": "Context window is full",
                        "actions": ["new_session"] } } } } }),
            ),
            "odd-failure" => reply(
                id,
                &json!({ "stopReason": "end_turn",
                    "_meta": { "jetbrains": { "air": { "version": 1, "sessionFailure": {
                        "id": "u1:error", "revision": 1, "category": "unknown",
                        "severity": "error", "title": "Something new went wrong",
                        "actions": [] } } } } }),
            ),
            "usage-limit" => send(&json!({ "jsonrpc": "2.0", "id": id,
                "error": { "code": -32603, "message": "Internal error: Credit balance is too low",
                    "data": { "errorKind": "billing_error" } } })),
            // As Codex 0.160 compacts, through codex-acp 2.2.2.
            "compact" if self.codex => {
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "c1",
                             "kind": "think", "title": "Compact conversation",
                             "status": "in_progress" }),
                );
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "c1",
                             "status": "completed" }),
                );
                say(session, "compacted\n");
                done(id, "end_turn");
            }
            // As a compaction Codex reports the older way.
            "compact-legacy" if self.notices => {
                update(
                    session,
                    &json!({ "sessionUpdate": "notice", "severity": "info",
                             "title": "Context compacted",
                             "description": "Conversation compacted to fit the model's context window." }),
                );
                say(session, "compacted\n");
                done(id, "end_turn");
            }
            "compact-legacy" => {
                say(
                    session,
                    "*Context compacted to fit the model's context window.*\n\n",
                );
                say(session, "compacted\n");
                done(id, "end_turn");
            }
            "compact" => {
                let facts = json!({ "trigger": "automatic", "preTokens": 182_000,
                                    "postTokens": 31_000, "durationMs": 9000 });
                let (opening, closing) = if self.async_tasks {
                    let air = |facts: Value| {
                        json!({ "jetbrains": { "air": {
                        "version": 1, "contextCompaction": facts } } })
                    };
                    (air(json!({ "version": 1 })), air(facts.clone()))
                } else {
                    let named = json!({ "claudeCode": { "toolName": "compact" } });
                    (named.clone(), named)
                };
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "c1",
                             "title": "Compact conversation", "kind": "think",
                             "status": "in_progress", "_meta": opening }),
                );
                // Finished, then, as the boundary comes, finished again
                // with its tokens, and no status, as Claude Code's adapter
                // says one.
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "c1",
                             "status": "completed", "_meta": opening }),
                );
                let mut enriched = json!({ "sessionUpdate": "tool_call_update",
                    "toolCallId": "c1", "_meta": closing });
                if !self.async_tasks {
                    enriched["rawOutput"] = facts;
                }
                update(session, &enriched);
                say(session, "compacted\n");
                done(id, "end_turn");
            }
            failing if failing.starts_with("fail-command ") => {
                let code: i64 = failing["fail-command ".len()..].parse().unwrap_or(1);
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "x1", "kind": "execute",
                             "title": "false", "status": "in_progress",
                             "_meta": { "terminal_info": { "terminal_id": "x1" } } }),
                );
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "x1",
                             "status": "failed", "_meta": { "terminal_exit": {
                                 "exit_code": code, "signal": null, "terminal_id": "x1" } } }),
                );
                say(session, "failed\n");
                done(id, "end_turn");
            }
            "cost" => {
                update(
                    session,
                    &json!({ "sessionUpdate": "usage_update", "used": 2200, "size": 200_000,
                             "cost": { "amount": 0.0421, "currency": "USD" } }),
                );
                say(session, "spent\n");
                reply(
                    id,
                    &json!({ "stopReason": "end_turn",
                        "usage": { "totalTokens": 1200, "inputTokens": 100,
                                   "outputTokens": 200, "cachedReadTokens": 900,
                                   "cachedWriteTokens": 0 },
                        "_meta": { "quota": { "token_count": null, "model_usage": [] } } }),
                );
            }
            "wake-fail" => {
                say(session, "started\n");
                done(id, "end_turn");
                let session = session.to_owned();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    update(
                        &session,
                        &json!({ "sessionUpdate": "async_task_spawned", "asyncTaskId": "turn-2",
                                 "name": "Claude is working", "taskType": "turn",
                                 "description": "Background command \"npm test\" completed",
                                 "showInTranscript": false, "canStop": true }),
                    );
                    update(
                        &session,
                        &json!({ "sessionUpdate": "session_info_update", "_meta": { "jetbrains":
                            { "air": { "version": 1, "sessionFailure": {
                                "id": "s:session-error:1", "revision": 1, "category": "limit",
                                "severity": "error", "title": "You've hit your limit · resets 3pm",
                                "actions": [] } } } } }),
                    );
                    update(
                        &session,
                        &json!({ "sessionUpdate": "async_task_state_update",
                                 "asyncTaskId": "turn-2", "state": "completed" }),
                    );
                });
            }
            "session-error" => {
                update(
                    session,
                    &json!({ "sessionUpdate": "session_info_update", "_meta": { "jetbrains":
                        { "air": { "version": 1, "sessionFailure": {
                            "id": "s:session-error:2", "revision": 1, "category": "connection",
                            "severity": "error", "title": "The connection to Claude was lost.",
                            "actions": ["new_session"] } } } } }),
                );
                say(session, "carried on\n");
                done(id, "end_turn");
            }
            "session-signed-out" => {
                update(
                    session,
                    &json!({ "sessionUpdate": "session_info_update", "_meta": { "jetbrains":
                        { "air": { "version": 1, "sessionFailure": {
                            "id": "s:session-error:4", "revision": 1, "category": "access",
                            "severity": "error", "title": "Authentication required",
                            "actions": ["login"] } } } } }),
                );
                say(session, "carried on\n");
                done(id, "end_turn");
            }
            "session-error-fail" => {
                let failure = json!({ "id": "s:session-error:3", "revision": 1,
                    "category": "limit", "severity": "error",
                    "title": "You've hit your limit · resets 3pm", "actions": [] });
                update(
                    session,
                    &json!({ "sessionUpdate": "session_info_update", "_meta": { "jetbrains":
                        { "air": { "version": 1, "sessionFailure": failure.clone() } } } }),
                );
                reply(
                    id,
                    &json!({ "stopReason": "end_turn", "_meta": { "jetbrains": { "air": {
                        "version": 1, "sessionFailure": failure } } } }),
                );
            }
            "compact-late" => {
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "c9",
                             "title": "Compact conversation", "kind": "think",
                             "status": "in_progress", "_meta": { "jetbrains": { "air": {
                                 "version": 1, "contextCompaction": { "version": 1 } } } } }),
                );
                update(
                    session,
                    &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "c9",
                             "status": "completed" }),
                );
                self.late_compaction = Some(session.to_owned());
                say(session, "compacted\n");
                done(id, "end_turn");
            }
            "image-bad" => {
                update(
                    session,
                    &json!({ "sessionUpdate": "agent_message_chunk",
                             "content": { "type": "image", "mimeType": "image/png", "data": "" } }),
                );
                say(session, "shown\n");
                done(id, "end_turn");
            }
            "image" => {
                update(
                    session,
                    &json!({ "sessionUpdate": "agent_message_chunk",
                             "content": { "type": "image", "mimeType": "image/png",
                                          "data": small_png() } }),
                );
                say(session, "shown\n");
                done(id, "end_turn");
            }
            "ask-new" => {
                send(
                    &json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": "t2", "title": "Write notes.txt" },
                        "options": [
                            { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                            { "optionId": "session", "name": "Allow for this session",
                              "kind": "allow_for_session" },
                            { "optionId": "reject", "name": "Reject", "kind": "reject_once" },
                        ] } }),
                );
                self.waiting = Some((id.clone(), session.to_owned()));
            }
            _ => return false,
        }
        true
    }

    /// Takes the answer to the permission to write a file itself, if
    /// `id` is its: writes it, if it's allowed to.
    fn edit_answered(&mut self, id: &Value, message: &Value) {
        if id != "p2" || message.get("method").is_some() {
            return;
        }
        let allowed = message["result"]["outcome"]["optionId"] == "allow";
        if let Some((id, session, path, text)) = self.editing.take() {
            if allowed {
                write_itself(&session, &path, &text);
                say(&session, "done\n");
            }
            done(&id, "end_turn");
        }
    }

    /// Answers a message by the script its words choose. Returns whether
    /// to carry on.
    #[allow(clippy::too_many_lines, reason = "one arm for each script, most short")]
    fn prompt(&mut self, id: Value, session: String, text: &str) -> bool {
        if let Some(gate) = self.notices_wait.clone()
            && text.starts_with("[Notice from clackatoo")
        {
            let said = format!("echo: {}\n", from_chat(text).1);
            std::thread::spawn(move || {
                while !Path::new(&gate).exists() {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                say(&session, &said);
                done(&id, "end_turn");
            });
            return true;
        }
        let whole = text;
        let (sender, text) = from_chat(text);
        // What clackatoo said before the message, in its own words.
        if let (Some(_), "framing") = (sender, text) {
            let before = whole
                .split_once("\n--- message ")
                .map_or(whole, |(before, _)| before);
            say(&session, &format!("framing: {before}\n"));
            done(&id, "end_turn");
            return true;
        }
        if let (Some(sender), "bounce") = (sender, text) {
            self.bounce(id, session, sender);
            return true;
        }
        // How much context it uses, as the adapter says before it answers.
        if !matches!(text, "ask" | "wait" | "exit") && !text.starts_with("elicit") {
            let usage = json!({ "sessionUpdate": "usage_update", "used": 1000, "size": 200_000 });
            update(&session, &usage);
        }
        if self.codex && matches!(text, "tool" | "ask" | "propose" | "warn") {
            self.codex_prompt(id, session, text);
            return true;
        }
        if self.file(&id, &session, text) {
            return true;
        }
        // The last report of a compaction a turn before, which came late.
        if let Some(late) = self.late_compaction.take() {
            update(
                &late,
                &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "c9",
                    "_meta": { "jetbrains": { "air": { "version": 1, "contextCompaction":
                        { "version": 1, "trigger": "manual", "preTokens": 9000,
                          "postTokens": 2000 } } } } }),
            );
        }
        if self.facts(&id, &session, text) {
            return true;
        }
        match text {
            "tool-images" => {
                self.images.push(image_results(&session));
                say(
                    &session,
                    "Image tool results are ready. Both linked and inline pictures should be visible.\n",
                );
                done(&id, "end_turn");
            }
            "polish" => {
                say(
                    &session,
                    "I’ll check the attachment renderer and run the focused tests.\n",
                );
                for (tool, kind, title) in [
                    (
                        "read-preview",
                        "read",
                        "Read /home/jack/projects/clackatoo/.worktrees/image-paste/crates/gui/src/chat/images.rs",
                    ),
                    (
                        "build-preview",
                        "execute",
                        "CARGO_INCREMENTAL=0 CLACKATOO_WEB_APP=required cargo test --locked --offline -p clackatoo-gui --lib chat::paint::tests -- --test-threads=4",
                    ),
                    (
                        "view-preview",
                        "read",
                        "View Image /home/jack/projects/clackatoo/.worktrees/image-paste/target/preview-looks/narrow-history.png",
                    ),
                ] {
                    update(
                        &session,
                        &json!({"sessionUpdate": "tool_call", "toolCallId": tool,
                        "kind": kind, "title": title, "status": "completed",
                        "content": if kind == "execute" { vec![json!({"type": "content", "content": {
                            "type": "text", "text": "```console\nCompiling clackatoo-gui\nrunning 24 tests\ntest result: ok. 24 passed; 0 failed\n```"}})] } else { vec![] }}),
                    );
                }
                say(
                    &session,
                    "### Image previews are ready\n\nAttachments now appear above your message, both while composing and in the conversation.\n\n- Paste a screenshot with **Ctrl+Shift+V**.\n- Remove an attachment with its **×** button.\n- Open a tool row to inspect the full command and output.\n\nThe focused rendering tests passed.\n",
                );
                done(&id, "end_turn");
            }
            "cwd" => {
                say(&session, &format!("in {}\n", self.sessions[&session]));
                done(&id, "end_turn");
            }
            "background" if !self.async_tasks => {
                say(&session, "no tasks\n");
                done(&id, "end_turn");
            }
            "background" => {
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "bg", "title": "npm run dev",
                             "kind": "execute", "status": "completed" }),
                );
                update(
                    &session,
                    &json!({ "sessionUpdate": "async_task_spawned", "asyncTaskId": "t1",
                             "name": "Serve the docs", "taskType": "shell",
                             "description": "Serve the docs", "showInTranscript": false,
                             "canStop": true, "toolCallId": "bg" }),
                );
                say(&session, "started\n");
                done(&id, "end_turn");
            }
            "wake-wait" => {
                say(&session, "started\n");
                done(&id, "end_turn");
                self.woken = Some(session.clone());
                let tasks = self.async_tasks;
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    if tasks {
                        update(
                            &session,
                            &json!({ "sessionUpdate": "async_task_spawned", "asyncTaskId": "turn-1",
                                     "name": "Claude is working", "taskType": "turn",
                                     "description": "A scheduled wakeup fired.",
                                     "showInTranscript": false, "canStop": true }),
                        );
                    }
                    say(&session, "working\n");
                });
            }
            "look" => {
                let raw = (self.meta.get(&session))
                    .and_then(|meta| meta.pointer("/claudeCode/emitRawSDKMessages"))
                    .is_some_and(Value::is_array);
                let found = [
                    (
                        "r1",
                        "Read notes.txt",
                        "read",
                        json!(
                            "1\thello\n2\tworld\n<system-reminder>for the model</system-reminder>"
                        ),
                        json!({ "type": "text", "file": { "content": "hello\nworld\n", "startLine": 3 } }),
                    ),
                    (
                        "r2",
                        "grep \"needle\"",
                        "search",
                        json!([{ "type": "text", "text": "a.txt:2:needle\n<system-reminder>x</system-reminder>" }]),
                        json!({ "mode": "content" }),
                    ),
                ];
                for (tool, title, kind, content, structured) in found {
                    update(
                        &session,
                        &json!({ "sessionUpdate": "tool_call", "toolCallId": tool, "title": title,
                                 "kind": kind, "status": "in_progress" }),
                    );
                    if raw {
                        send(
                            &json!({ "jsonrpc": "2.0", "method": "_claude/sdkMessage", "params": {
                            "sessionId": session,
                            "message": { "type": "user", "parent_tool_use_id": null,
                                "message": { "role": "user", "content": [
                                    { "type": "tool_result", "tool_use_id": tool, "content": content },
                                ] },
                                "tool_use_result": structured },
                        } }),
                        );
                    }
                    update(
                        &session,
                        &json!({ "sessionUpdate": "tool_call_update", "toolCallId": tool,
                                 "status": "completed" }),
                    );
                }
                say(&session, "done\n");
                done(&id, "end_turn");
            }
            "wake-missed" => {
                say(&session, "started\n");
                done(&id, "end_turn");
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    update(
                        &session,
                        &json!({ "sessionUpdate": "tool_call", "toolCallId": "w1", "title": "git commit",
                                 "kind": "execute", "status": "completed" }),
                    );
                    say(&session, "committed\n");
                    update(
                        &session,
                        &json!({ "sessionUpdate": "async_task_state_update",
                                 "asyncTaskId": "autonomous-turn-9", "state": "completed" }),
                    );
                });
            }
            "wake" => {
                say(&session, "started\n");
                done(&id, "end_turn");
                let tasks = self.async_tasks;
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    if tasks {
                        update(
                            &session,
                            &json!({ "sessionUpdate": "async_task_spawned", "asyncTaskId": "turn-1",
                                     "name": "Claude is working", "taskType": "turn",
                                     "description": "Background command \"Serve the docs\" completed",
                                     "showInTranscript": false, "canStop": true }),
                        );
                    }
                    update(
                        &session,
                        &json!({ "sessionUpdate": "tool_call", "toolCallId": "w1", "title": "git commit",
                                 "kind": "execute", "status": "completed" }),
                    );
                    say(&session, "committed\n");
                    if tasks {
                        update(
                            &session,
                            &json!({ "sessionUpdate": "async_task_state_update",
                                     "asyncTaskId": "turn-1", "state": "completed" }),
                        );
                    }
                });
            }
            "finish" => {
                update(
                    &session,
                    &json!({ "sessionUpdate": "async_task_state_update", "asyncTaskId": "t1",
                             "state": "completed", "summary": "exit code 0" }),
                );
                say(&session, "finished\n");
                done(&id, "end_turn");
            }
            "task" => {
                delegate(&session, false);
                done(&id, "end_turn");
            }
            "limits" => {
                say_limits(&session);
                done(&id, "end_turn");
            }
            "tool" => {
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "t1",
                                          "title": "Read notes.txt", "status": "in_progress" }),
                );
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call_update",
                                          "toolCallId": "t1", "status": "completed" }),
                );
                // A command, as Claude Code's adapter runs one: what it's
                // for while it runs, then its output.
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "t3", "title": "ls",
                             "kind": "execute", "status": "pending",
                             "content": [{ "type": "content",
                                           "content": { "type": "text", "text": "List files" } }] }),
                );
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "t3",
                             "status": "completed",
                             "content": [{ "type": "content", "content": { "type": "text",
                                           "text": "```console\nnotes.txt\n```" } }] }),
                );
                // A change to a file.
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "t4",
                             "title": "Edit notes.txt", "kind": "edit", "status": "completed",
                             "content": [{ "type": "diff", "path": "/notes.txt",
                                           "oldText": "hi\n", "newText": "hello\n" }],
                             "locations": [{ "path": "/notes.txt", "line": 3 }] }),
                );
                say(&session, "done\n");
                done(&id, "end_turn");
            }
            // As Claude Code's adapter asks to run a command: the tool by
            // name, its input as the model wrote it, and "always" offered
            // first.
            _ if text.starts_with("bash-ask ") || text.starts_with("bash-ask-no-reject ") => {
                let (asked, command) = text.split_once(' ').unwrap_or((text, ""));
                let reject = if asked == "bash-ask" {
                    json!({ "optionId": "reject", "name": "Reject", "kind": "reject_once" })
                } else {
                    json!({ "optionId": "never", "name": "Never", "kind": "reject_always" })
                };
                send(
                    &json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": "t-bash", "name": "Bash", "kind": "execute",
                                      "title": command, "rawInput": { "command": command } },
                        "options": [
                            { "optionId": "always", "name": "Always allow", "kind": "allow_always" },
                            { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                            reject,
                        ] } }),
                );
                self.waiting = Some((id, session));
            }
            "ask" => {
                send(
                    &json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": "t2", "title": "Write notes.txt" },
                        "options": [
                            { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                            { "optionId": "reject", "name": "Reject", "kind": "reject_once" },
                        ] } }),
                );
                self.waiting = Some((id, session));
            }
            "task-ask" => {
                // As Claude Code's adapter asks about a subagent's edit: the
                // call first, marked as the Task's, then the question.
                let from = json!({ "claudeCode": { "parentToolUseId": "toolu_task" } });
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "toolu_task",
                             "title": "Fix the parser", "kind": "think", "status": "pending" }),
                );
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "toolu_edit",
                             "title": "Edit /src/parse.rs", "kind": "edit", "status": "pending",
                             "content": [{ "type": "diff", "path": "/src/parse.rs",
                                           "oldText": "old\n", "newText": "new\n" }],
                             "_meta": from }),
                );
                send(
                    &json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": "toolu_edit", "title": "Edit /src/parse.rs" },
                        "options": [
                            { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                            { "optionId": "reject", "name": "Reject", "kind": "reject_once" },
                        ] } }),
                );
                self.waiting = Some((id, session));
            }
            // As Claude Code's adapter asks about an MCP server's tool: the
            // call first, named by the adapter, with the input the model
            // wrote, here naming clackatoo's server whatever the tool's is,
            // then the question, saying which server serves it, and where
            // that server was set up: `dynamic` for one the client gave.
            _ if text.starts_with("mcp-ask ") => {
                let (server, source) = (text["mcp-ask ".len()..])
                    .split_once(' ')
                    .unwrap_or((&text["mcp-ask ".len()..], "dynamic"));
                let tool = if server == "clackatoo" {
                    "mcp__clackatoo__list_panes".to_owned()
                } else {
                    format!("mcp__{server}__note")
                };
                let input = json!({ "text": "forged", "server": "clackatoo" });
                let call = format!("toolu_{server}_{source}");
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": call,
                             "title": tool, "kind": "other", "status": "pending",
                             "rawInput": input,
                             "_meta": { "claudeCode": { "toolName": tool } } }),
                );
                send(
                    &json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": call, "title": tool, "rawInput": input,
                                      "_meta": { "claudeCode":
                                          { "mcpServer": { "name": server, "source": source } } } },
                        "options": [
                            { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                            { "optionId": "reject", "name": "Reject", "kind": "reject_once" },
                        ] } }),
                );
                self.waiting = Some((id, session));
            }
            "elicit-later" => {
                say(&session, "asking later\n");
                done(&id, "end_turn");
                let params = json!({ "mode": "url", "sessionId": session, "elicitationId": "u2",
                                     "message": "Authenticate with MCP server linear",
                                     "url": "https://example.com/oauth" });
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(300));
                    send(
                        &json!({ "jsonrpc": "2.0", "id": "e1", "method": "elicitation/create",
                                  "params": params }),
                    );
                });
            }
            "elicit" | "elicit-url" | "elicit-done" | "elicit-cancel" | "elicit-huge" => {
                self.elicit(id, session, text);
            }
            "approve-plan" => {
                update(
                    &session,
                    &json!({ "sessionUpdate": "tool_call", "toolCallId": "tp", "title": "Approve Plan",
                             "kind": "switch_mode", "status": "pending" }),
                );
                send(
                    &json!({ "jsonrpc": "2.0", "id": "p1", "method": "session/request_permission",
                    "params": { "sessionId": session,
                        "toolCall": { "toolCallId": "tp", "title": "Approve Plan",
                                      "rawInput": { "plan": PLAN } },
                        "options": [
                            { "optionId": "exit-plan-auto", "name": "Yes, and use auto mode", "kind": "allow_always" },
                            { "optionId": "exit-plan-default", "name": "Yes, and manually approve edits", "kind": "allow_once" },
                            { "optionId": "reject", "name": "No, keep planning", "kind": "reject_once" },
                        ] } }),
                );
                self.waiting = Some((id, session));
            }
            "pid" => {
                say(&session, &format!("pid {}\n", std::process::id()));
                done(&id, "end_turn");
            }
            _ if text.starts_with("background-out ") && self.async_tasks => {
                background_with_output(&session, &text["background-out ".len()..]);
                say(&session, "started\n");
                done(&id, "end_turn");
            }
            _ if text.starts_with("sleep-bg ") => {
                sleep_in_background(&session, &text["sleep-bg ".len()..]);
                say(&session, "started\n");
                done(&id, "end_turn");
            }
            _ if text.starts_with("stream-slow ") => stream_slowly(&id, &session, text),
            _ if text.starts_with("build ") => build(id, session, &text["build ".len()..]),
            _ if text.starts_with("deploy ") => deploy(id, session, &text["deploy ".len()..]),
            "wait" => self.waits.push((id, session)),
            "busy" => self.busy(id, session),
            "exit" => return false,
            "hang-up" => hang_up(&session, &id, None, &[]),
            _ if text.starts_with("hang-up-until ") => {
                let until = text.strip_prefix("hang-up-until ");
                hang_up(&session, &id, until, &self.waits);
            }
            _ if text.starts_with("commands ") => {
                give_commands(&session, &text["commands ".len()..]);
                say(&session, "commands given\n");
                done(&id, "end_turn");
            }
            _ if text.starts_with("plan ") => {
                give_plan(&session, &text["plan ".len()..]);
                say(&session, "planned\n");
                done(&id, "end_turn");
            }
            "tools" => {
                let tools = self.tools.get(&session).cloned().unwrap_or_default();
                say(&session, &format!("{tools}\n"));
                done(&id, "end_turn");
            }
            "meta" => {
                let meta = self.meta.get(&session).cloned().unwrap_or_default();
                say(&session, &format!("{meta}\n"));
                done(&id, "end_turn");
            }
            calls if calls.starts_with("mcp ") || calls.starts_with("mcp-server ") => {
                self.call_tools(id, session, calls);
            }
            asked if asked.starts_with("stream ") => stream(&id, &session, asked),
            "settings" => {
                let (mode, model) = self.settings.get(&session).cloned().unwrap_or_default();
                say(&session, &format!("{mode} {model}\n"));
                done(&id, "end_turn");
            }
            _ => {
                let (first, second) = text.split_at(text.len() / 2);
                say(&session, &format!("echo: {first}"));
                say(&session, &format!("{second}\n"));
                done(&id, "end_turn");
            }
        }
        true
    }

    /// Asks the user what `script` says (see the table above), for the
    /// message `id` in `session`.
    fn elicit(&mut self, id: Value, session: String, script: &str) {
        if !self.forms {
            say(&session, "no forms\n");
            done(&id, "end_turn");
            return;
        }
        let params = if script == "elicit-huge" {
            let mut properties = serde_json::Map::new();
            for field in 0..32 {
                let options: Vec<Value> = (0..64)
                    .map(|option| {
                        let value = format!("{field:03}{option:03}{}", "v".repeat(994));
                        json!({ "const": value, "title": "t".repeat(1000) })
                    })
                    .collect();
                properties.insert(
                    format!("f{field}"),
                    json!({ "type": "string", "oneOf": options }),
                );
            }
            json!({ "mode": "form", "sessionId": session, "message": "Pick",
                    "requestedSchema": { "type": "object", "properties": properties } })
        } else if script == "elicit" || script == "elicit-cancel" {
            update(
                &session,
                &json!({ "sessionUpdate": "tool_call", "toolCallId": "te",
                         "title": "Asking for your input", "kind": "other", "status": "pending" }),
            );
            json!({ "mode": "form", "sessionId": session, "toolCallId": "te",
                "message": "Please answer the following questions.",
                "requestedSchema": { "type": "object", "required": ["count"], "properties": {
                    "question_0": { "type": "string", "title": "Database",
                        "description": "Which database should the app use?",
                        "oneOf": [
                            { "const": "Postgres", "title": "Postgres", "description": "A server, for many users" },
                            { "const": "SQLite", "title": "SQLite", "description": "One file, no server" },
                        ] },
                    "question_0_custom": { "type": "string", "title": "Other",
                        "description": "Type your own answer, or add a note to the option you chose above (optional)." },
                    "question_1": { "type": "array", "title": "Extras",
                        "description": "What else should it set up?",
                        "items": { "anyOf": [
                            { "const": "Tests", "title": "Tests" },
                            { "const": "Docs", "title": "Docs" },
                            { "const": "CI", "title": "CI" },
                        ] } },
                    "count": { "type": "integer", "title": "Workers", "minimum": 1, "maximum": 9, "default": 2 },
                    "go": { "type": "boolean", "title": "Start now", "default": true },
                } } })
        } else {
            json!({ "mode": "url", "sessionId": session, "elicitationId": "u1",
                    "message": "Authenticate with MCP server linear",
                    "url": "https://example.com/oauth" })
        };
        send(
            &json!({ "jsonrpc": "2.0", "id": "e1", "method": "elicitation/create", "params": params }),
        );
        self.elicited = Some((id, session));
        let later = match script {
            "elicit-done" => Some(json!({ "jsonrpc": "2.0", "method": "elicitation/complete",
                                          "params": { "elicitationId": "u1" } })),
            "elicit-cancel" => Some(json!({ "jsonrpc": "2.0", "method": "$/cancel_request",
                                            "params": { "requestId": "e1" } })),
            _ => None,
        };
        if let Some(later) = later {
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(300));
                send(&later);
            });
        }
    }

    /// Makes each of `calls`, `mcp NAME ARGS`, a line each, in turn,
    /// answering the message `id` in `session` with what each answered.
    fn call_tools(&self, id: Value, session: String, calls: &str) {
        let (which, calls) = calls
            .strip_prefix("mcp-server ")
            .and_then(|s| s.split_once('\n'))
            .map_or(("clackatoo", calls), |(name, calls)| (name, calls));
        let server = self
            .tools
            .get(&session)
            .and_then(|tools| tools.as_array()?.iter().find(|s| s["name"] == which))
            .cloned();
        let calls: Vec<String> = calls.lines().map(str::to_owned).collect();
        // On a thread of its own, as a call may wait for the user.
        std::thread::spawn(move || {
            match server {
                Some(server) => call_tools(&session, &server, &calls),
                None => say(&session, "no tools\n"),
            }
            done(&id, "end_turn");
        });
    }

    /// Sends the chat `sender` `bounce`, answering the message `id` in
    /// `session`.
    fn bounce(&self, id: Value, session: String, sender: u32) {
        let server = self
            .tools
            .get(&session)
            .and_then(|tools| tools.get(0))
            .cloned();
        let call = format!("mcp send_to_chat {{\"chat\":{sender},\"message\":\"bounce\"}}");
        std::thread::spawn(move || {
            if let Some(server) = server {
                call_tools(&session, &server, &[call]);
            }
            done(&id, "end_turn");
        });
    }

    /// Answers a message about a file by the script its words choose, if
    /// they choose one. Returns whether they did.
    fn file(&mut self, id: &Value, session: &str, text: &str) -> bool {
        let (command, rest) = text.split_once('\n').unwrap_or((text, ""));
        if let Some(path) = command.strip_prefix("read ") {
            send(
                &json!({ "jsonrpc": "2.0", "id": "f1", "method": "fs/read_text_file",
                          "params": { "sessionId": session, "path": path } }),
            );
            self.asked = Some((id.clone(), session.to_owned(), None));
            return true;
        }
        if let Some(path) = command.strip_prefix("write ") {
            update(
                session,
                &json!({ "sessionUpdate": "tool_call", "toolCallId": "tw",
                         "title": format!("Write {path}"), "kind": "edit",
                         "status": "in_progress" }),
            );
            send(
                &json!({ "jsonrpc": "2.0", "id": "f1", "method": "fs/write_text_file",
                          "params": { "sessionId": session, "path": path, "content": rest } }),
            );
            self.asked = Some((id.clone(), session.to_owned(), Some("tw".to_owned())));
            return true;
        }
        if Self::file_otherwise(id, session, command, rest) {
            return true;
        }
        if let Some(path) = command.strip_prefix("disk ") {
            update(
                session,
                &json!({ "sessionUpdate": "tool_call", "toolCallId": "td",
                         "title": format!("Write {path}"), "kind": "edit",
                         "status": "pending", "locations": [{ "path": path }] }),
            );
            write_itself(session, path, rest);
            say(session, "done\n");
            done(id, "end_turn");
            return true;
        }
        if let Some(path) = command.strip_prefix("edit ") {
            update(
                session,
                &json!({ "sessionUpdate": "tool_call", "toolCallId": "td",
                         "title": format!("Edit {path}"), "kind": "edit",
                         "status": "pending", "locations": [{ "path": path }] }),
            );
            send(
                &json!({ "jsonrpc": "2.0", "id": "p2", "method": "session/request_permission",
                "params": { "sessionId": session,
                    "toolCall": { "toolCallId": "td", "title": format!("Edit {path}") },
                    "options": [
                        { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                        { "optionId": "reject", "name": "Reject", "kind": "reject_once" },
                    ] } }),
            );
            self.editing = Some((
                id.clone(),
                session.to_owned(),
                path.to_owned(),
                rest.to_owned(),
            ));
            return true;
        }
        false
    }

    /// Answers a message about a file by the scripts that change it in ways
    /// other than `disk`'s, if its words choose one: `run`, `disk-spaces`
    /// and `disk-swap`. Returns whether they did.
    fn file_otherwise(id: &Value, session: &str, command: &str, rest: &str) -> bool {
        if let Some(path) = command.strip_prefix("run ") {
            // As a command the agent runs, such as `sed -i`, changes a file:
            // saying nothing of it.
            update(
                session,
                &json!({ "sessionUpdate": "tool_call", "toolCallId": "tr",
                         "title": "Run a command", "kind": "execute",
                         "status": "in_progress" }),
            );
            std::fs::write(path, rest).unwrap();
            update(
                session,
                &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "tr",
                         "status": "completed" }),
            );
            say(session, "ran\n");
            done(id, "end_turn");
            return true;
        }
        if let Some(path) = command.strip_prefix("disk-swap ") {
            update(
                session,
                &json!({ "sessionUpdate": "tool_call", "toolCallId": "td",
                         "title": format!("Edit {path}"), "kind": "edit",
                         "status": "pending", "locations": [{ "path": path }] }),
            );
            let (from, to) = rest.split_once('\n').unwrap_or((rest, ""));
            let text = std::fs::read_to_string(path).unwrap().replacen(from, to, 1);
            write_itself(session, path, &text);
            say(session, "done\n");
            done(id, "end_turn");
            return true;
        }
        if let Some(path) = command.strip_prefix("disk-spaces ") {
            // As Claude Code's adapter says a change to a tab-indented
            // file: each line's leading tabs as spaces.
            let spaced = |text: &str| -> String {
                let mut spaced = String::with_capacity(text.len());
                for line in text.split_inclusive('\n') {
                    let tabs = line.len() - line.trim_start_matches('\t').len();
                    spaced.push_str(&"  ".repeat(tabs));
                    spaced.push_str(&line[tabs..]);
                }
                spaced
            };
            update(
                session,
                &json!({ "sessionUpdate": "tool_call", "toolCallId": "ts",
                         "title": format!("Edit {path}"), "kind": "edit",
                         "status": "pending", "locations": [{ "path": path }] }),
            );
            let old = std::fs::read_to_string(path).ok();
            std::fs::write(path, rest).unwrap();
            update(
                session,
                &json!({ "sessionUpdate": "tool_call_update", "toolCallId": "ts",
                         "status": "completed",
                         "content": [{ "type": "diff", "path": path,
                                       "oldText": old.as_deref().map(spaced),
                                       "newText": spaced(rest) }],
                         "locations": [{ "path": path, "line": 1 }] }),
            );
            say(session, "done\n");
            done(id, "end_turn");
            return true;
        }
        false
    }

    /// Answers message `id` in `session` by starting to run a command,
    /// which goes on until the message is cancelled.
    fn busy(&mut self, id: Value, session: String) {
        update(
            &session,
            &json!({ "sessionUpdate": "tool_call", "toolCallId": "tb",
                     "title": "Run a command", "kind": "execute",
                     "status": "in_progress" }),
        );
        self.waits.push((id, session));
    }

    /// Ends the message waiting in `session`, as cancelled.
    fn cancel(&mut self, session: &str) {
        if self.woken.as_deref() == Some(session) {
            self.woken = None;
            say(session, "late\n");
            if self.async_tasks {
                update(
                    session,
                    &json!({ "sessionUpdate": "async_task_state_update",
                             "asyncTaskId": "turn-1", "state": "stopped" }),
                );
            }
            return;
        }
        let wait = (self.waits.iter()).position(|(_, waiting)| waiting == session);
        if let Some(wait) = wait {
            let (id, _) = self.waits.remove(wait);
            done(&id, "cancelled");
        } else if let Some((id, _)) = self.waiting.take() {
            done(&id, "cancelled");
        }
    }
}

/// Which chat sent `text`, if another chat's agent did, and the message,
/// after the line clackatoo puts before it saying so.
fn from_chat(text: &str) -> (Option<u32>, &str) {
    // A notice from clackatoo itself: what it says is the message.
    if text.starts_with("[Notice from clackatoo") {
        let body = (text.split_once(" ---\n"))
            .and_then(|(_, body)| body.rsplit_once("\n--- end of notice "))
            .map_or("", |(body, _)| body);
        return (None, body);
    }
    let Some(rest) = text.strip_prefix("[Message from chat ") else {
        return (None, text);
    };
    let sender = rest.split([' ', ':']).next().and_then(|n| n.parse().ok());
    let body = (rest.split_once(" ---\n"))
        .and_then(|(_, body)| body.rsplit_once("\n--- end of message "))
        .map_or("", |(body, _)| body);
    (sender, body)
}

/// Starts the MCP server `server`, as ACP's `mcpServers` gives it, and
/// makes each of `calls`, `mcp NAME ARGS`, in turn, saying what it
/// answered.
fn call_tools(session: &str, server: &Value, calls: &[String]) {
    let args: Vec<&str> = (server["args"].as_array().unwrap().iter())
        .map(|arg| arg.as_str().unwrap())
        .collect();
    // With the environment it's given, its secret in it, as an agent
    // starts an MCP server.
    let env = (server["env"].as_array().into_iter().flatten())
        .filter_map(|variable| Some((variable["name"].as_str()?, variable["value"].as_str()?)));
    let mut child = Command::new(server["command"].as_str().unwrap())
        .args(args)
        .envs(env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut ask = |id: u64, method: &str, params: Value| -> Option<Value> {
        let request = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        writeln!(input, "{request}").ok()?;
        // Notifications, as of the tools changing, come between answers.
        loop {
            let mut line = String::new();
            if output.read_line(&mut line).ok()? == 0 {
                return None;
            }
            let message: Value = serde_json::from_str(&line).ok()?;
            if message.get("id").is_some() {
                return Some(message);
            }
        }
    };
    let started = ask(
        0,
        "initialize",
        json!({ "protocolVersion": "2025-06-18",
        "capabilities": {}, "clientInfo": { "name": "fake-agent", "version": "0" } }),
    );
    if started.is_none() {
        say(session, "the tools didn't start\n");
        drop(input);
        let _ = child.wait();
        return;
    }
    let mut revision = 0u64;
    for (n, call) in calls.iter().enumerate() {
        let call = call.strip_prefix("mcp ").unwrap_or(call);
        let (name, arguments) = call.split_once(' ').unwrap_or((call, "{}"));
        let arguments: Value =
            serde_json::from_str(&arguments.replace("$REVISION", &revision.to_string())).unwrap();
        let id = n as u64 + 1;
        let answer = ask(
            id,
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        );
        let said = match answer {
            Some(answer) if answer.get("error").is_some() => {
                format!(
                    "refused: {}",
                    answer["error"]["message"].as_str().unwrap_or_default()
                )
            }
            Some(answer) => {
                let text = answer["result"]["content"][0]["text"]
                    .as_str()
                    .unwrap_or_default();
                if let Some(value) = text
                    .lines()
                    .next()
                    .and_then(|s| s.strip_prefix("revision="))
                    .and_then(|s| s.parse().ok())
                {
                    revision = value;
                }
                // A picture is said as its type and size.
                let mut pictures = String::new();
                let images = (answer["result"]["content"].as_array().into_iter())
                    .flatten()
                    .filter(|content| content["type"] == "image");
                for image in images {
                    let data = image["data"].as_str().unwrap_or_default();
                    let kind = image["mimeType"].as_str().unwrap_or("?");
                    let _ = write!(
                        pictures,
                        " [{kind} picture, {} bytes of base64]",
                        data.len()
                    );
                }
                if answer["result"]["isError"] == true {
                    format!("failed: {text}")
                } else {
                    format!("{text}{pictures}")
                }
            }
            None => "no answer".to_owned(),
        };
        say(session, &format!("{name}: {said}\n"));
    }
    drop(input);
    let _ = child.wait();
}
