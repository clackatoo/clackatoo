# Changelog

## 2026.12.1 (2026-12-03)

### Fixes

- **agents:** take a Codex mode changed mid-turn at once (57eec86c)
- **agents:** install a newly pinned adapter in place of one installed before (1469fb98)
- **agents:** leave tools to the agent and settle steering as a mode switch stops a turn (732f2567)

## 2026.12.0 (2026-12-02)

Nothing to note: tests, chores and tidying.

## 2026.11.51 (2026-11-21)

### Features

- **priority:** give each program an agent's process starts a cgroup of its own (33c1d838)

### Fixes

- **chat:** open a session again whose own process stopped, going on with its turn (8d60f5f8)

## 2026.11.50 (2026-11-21)

### Features

- **chat:** go on with a turn once after the agent's process stops by itself (52ec2206)
- **talk:** let agents reach chats in other workspaces, asking for another project (1bbc2a61)

### Fixes

- **talk:** let an agent close a chat it started that the user sent back (7537e04f)

## 2026.11.49 (2026-11-18)

### Fixes

- **activities:** drop a waiting notice the agent has read the result of (523e5b24)

## 2026.11.48 (2026-11-18)

### Fixes

- **chat:** gx and Ctrl+click open a Markdown link's target (6bcd8c15)

## 2026.11.47 (2026-11-18)

### Features

- **talk:** ask the user before a message to a chat that may do more (8612ac5e)

### Fixes

- **talk:** compare chats' modes by what they let agents do, across agents (4efd6811)
- **talk:** hold a message to a chat that may do more to what the user was shown (44c87a0f)

## 2026.11.46 (2026-11-17)

### Fixes

- **tools:** a command the shell never runs ends its activity and its wait (875cd100)

## 2026.11.45 (2026-11-17)

### Features

- **mcp:** give tool calls their own timeout and scope unreadable files (8d678a7e)
- **term:** text without secret lines, hinted-line counts, last blocks (8203e76d)
- **protocol:** one label for context sources, kinds and modes (75c28ed8)

### Fixes

- **chats:** send a chat too big to catch up from its latest turns (efedda20)
- **handover:** keep messages' context in types of the handover's own (38a6cd87)
- **protocol:** say when the kinds of context and of MCP state arrived (d5481171)
- **permissions:** a Stop is of the turn it stopped (3f527033)
- **permissions:** make rules match what they say, and cancel nothing they can't decide (ba746b6e)
- **mcp:** keep a managed server's proxy alive and its approvals waiting (c261e973)
- **permissions:** ask once about a managed MCP server's call (27718615)
- **skills:** read only what the user trusts, and announce far less (f305ede4)
- **work:** keep request plumbing out of the work list (e649bd9e)
- **syntax:** a C struct or enum named where it's used isn't a definition (58812dfa)
- **context:** capture, keep and index without holding the loop or the message (70625090)
- **side:** stop asking for an idle side conversation (c17204ea)
- **context:** name attachments in words, not debug output (6fb85983)
- **permissions:** a chat keeps who answers its approval requests through a cold start (d4234717)
- **settings:** rebuild the MCP, specialist and permission pages as lists and forms (f1e67900)
- **permissions:** a Stop is still of its turn after a daemon upgrade (4045bc88)
- **permissions:** close the gaps a review of the rules found (b9b7e572)
- **specialists:** hold turn and cost budgets only for adapters clackatoo starts itself (0cea6d0e)
- **skills:** hold a project's specialists by the folder that defines them (5d1ec771)
- **mcp:** let nothing a proxy handles vanish, and notice a stuck daemon (66130101)
- **mcp:** ask once, by whoever decides, and allow a server for what it is (657dfe5b)
- **work:** jobs of no project don't hold each other back (179e885d)
- **outline,context:** what a second review found (7a30251f)
- **side:** keep following an answer after a refusal (5df1bdae)
- **permissions:** say who answers agents' requests in plain words (ec3d5c95)
- **settings:** match the daemon as merged, and what the review found (2edcbfe4)
- **permissions:** a turn the agent took after a Stop isn't stopped after an upgrade (a9ac3fde)
- **permissions:** where a chat starts unguards nothing, and a search answers for what lies beneath it (69fcdbae)
- **mcp:** proxy details from the second review (cd102b83)
- **context:** store jobs take turns, wait for a busy store, and keep layout 1 (45753cd2)
- **mcp:** one answer for a server's waiting calls, and no second ask after a restart (09716977)
- **outline:** a folder renamed doesn't force a walk of the whole project (832501a9)
- **side:** an error to the asking itself stops the sheet asking (7eb54fcd)
- **mcp:** an unreviewed project server doesn't take the place of the user's own (10d22ffa)
- **skills:** never answer a tool call from skills just taken away (15601617)
- **permissions:** name the two permission options in Advanced as the menus do (e4d1628c)
- **settings:** show a project's unreviewed server beside yours of its name (7f08e92f)
- **permissions:** guard stores where they really are, and never skip a rule that restricts (a4436dc0)
- **settings:** nothing typed is lost to a late reply, and no page says what isn't so (d2be48f1)

## 2026.11.44 (2026-11-15)

### Fixes

- **gui:** scroll agent tables with horizontal gestures (c4d16b5c)

## 2026.11.43 (2026-11-12)

### Features

- **permissions:** add configurable approval rules (58beede2)

## 2026.11.42 (2026-11-12)

### Features

- **mcp:** sign in to managed servers from their list and from chats (6810759a)
- **settings:** scroll Settings smoothly through the panes' motion (e8252f78)

### Fixes

- **settings:** draw a list where it was drawn until a frame moves it (8ee7c759)

## 2026.11.41 (2026-11-12)

### Fixes

- **agents:** bring Codex's adapter up a patch level, and offer installs over MCP failures (9938c970)

## 2026.11.40 (2026-11-11)

### Features

- **mcp:** share managed servers while preserving live agent upgrades (1bd060c7)

## 2026.11.39 (2026-11-11)

Publication canceled before downloads were released: CI found an agent
upgrade regression. The corrected MCP feature ships in 2026.11.40.

### Features

- **mcp:** manage shared servers, credentials and provider isolation (1e3b31b5)

## 2026.11.38 (2026-11-11)

### Features

- **term:** secret regions move to OSC 46373, off systemd's 3008 (CLACKA-242) (71c8cfc2)
- a line shown as it is shows its pictures too (CLACKA-242) (19fae974)
- **daemon:** a daemon relaying masks another machine's lines for each of its own clients (CLACKA-242) (0e8d9862)
- masks over :connect, documented; protocol 153 RELAY_HINTS (CLACKA-242) (bd7ac811)
- add shared skills, specialists, code outlines, context and side questions (72fd8ca8)

### Fixes

- **daemon:** phones get HIDE only through a relay too; Relay is the user's to say; Masked refuses anything but lines; a relay forgets what it showed as the terminal there renumbers (CLACKA-242) (59ce6c5e)
- **daemon:** restore host skill catalogues when upgrades stop agents (ee2e03f2)

## 2026.11.37 (2026-11-10)

### Features

- **settings:** the daemon's settings in :Settings, saved through the daemon, and its config run again as its files change (CLACKA-237) (1e770d74)
- **gui:** the window's config runs again as its files change, so :reload needn't be (CLACKA-237) (86af7f7c)
- **settings:** the daemon's restart-only options marked in the menu, its long names their own column, and look's daemon-config (CLACKA-237) (06d99b2c)
- **settings:** changes made outside clackatoo to agents and limits wait for the user's OK, and a config run again by itself takes only its plain options (CLACKA-237) (16d9ccce)

### Fixes

- **settings:** a rerun that changes nothing is told no one, startup.toml's saves say they're for windows opened after too, and the relay test counts the two new requests (CLACKA-237) (ee8d1dc5)
- **settings:** what runs programs changes only as the user starts a chat, a config run again by itself starts nothing, and the review's other findings (CLACKA-237) (def5222a)
- **settings:** staging fails closed, stages the web app and its password, and an agent's input changes nothing that runs programs (CLACKA-237) (3b1e3c2b)
- **settings:** nothing is ever approved but by the user (CLACKA-237) (918cfe41)
- **settings:** protocol 152 after CLACKA-242, its hints staged as they loosen, and the relay counts its requests too (CLACKA-237) (49b13555)

## 2026.11.36 (2026-11-10)

### Features

- secret regions, OSC 3008: hide, nosave and noagent hints, masked in every view (CLACKA-242) (4a0c6d8a)

### Fixes

- secret regions meet terminal images: pictures on masked lines are never sent (CLACKA-242) (f6f62803)
- secret regions meet terminal images: virtual placements, the alternate screen, the cap (CLACKA-242) (a3ec7550)

## 2026.11.35 (2026-11-10)

### Features

- **images:** images in terminals: kitty graphics, Unicode placeholders, sixel and iTerm2 (CLACKA-239 part 2) (9d07cbfc)

### Fixes

- **images:** readers given up on free their places, sixel images no bigger than the default limit allows, sweeps paid for by lines scrolled or a full table, iTerm2 images given up on and counted, and protocol 150 (CLACKA-239 review) (827aec0f)

## 2026.11.34 (2026-11-10)

### Features

- **relay:** federation follow-ups: phone rings, direct connect, lent panes, forwards (CLACKA-118) (0a2083ec)

## 2026.11.33 (2026-11-09)

### Features

- **relay:** a pane on a machine kept with --no-share says it isn't shared (CLACKA-118) (89bf6d79)

## 2026.11.32 (2026-11-09)

Nothing to note: tests, chores and tidying.

## 2026.11.31 (2026-11-09)

### Fixes

- **relay:** --no-share keeps a machine and its subtree from relaying daemons both ways (CLACKA-118) (dd57d4a0)

## 2026.11.30 (2026-11-09)

### Fixes

- **daemon:** each turn's in-place rewrite of a big file is undone on its own (CLACKA-235) (3c8efe98)
- **daemon:** a split settlement shares its turns' texts, and each lost turn is noted (CLACKA-235) (c214f878)
- **term:** what wraps to a left margin never joins the cell past it (CLACKA-247) (9c3591ee)

## 2026.11.29 (2026-11-09)

### Features

- **daemon:** the daemon's config moves to Luau, daemon/settings.lua then init.lua, moved once from agents.toml, machine.toml and web.toml (f6968b9c)
- **settings:** CLACKA-238's terminal settings join the daemon's config, as daemon.terminals.vs16 and notify_after, moved from machine.toml's [terminals] (397fccb7)
- **settings:** Easy mode, pages of the usual settings with real controls, beside Advanced (a0051ebe)
- **settings:** a cog at the top bar's right opens the settings menu, and closes it (b050b64d)

### Fixes

- **settings:** the move from TOML can't inject code, keeps the web app off when any of it can't move, and goes in order (726fd194)
- **gui:** the window's config and its modules load as text only, never Luau bytecode (19dbf7c0)
- **gui:** require takes only a module's name, never a path, and reads it as the daemon reads config, capped and never from a FIFO (0ce06782)
- **settings:** a password that isn't a string keeps the web app off, everything left out is said, a field Luau can't hold drops only itself, and the state folder is the user's alone (d485cd17)
- **gui:** the window's config has no loadstring, getfenv or setfenv, and its files are read as the daemon reads its own (3a0eee79)
- **settings:** Easy's review: typing guards, shared undo, one write per control, a click off closes, laid out once (43ac30eb)

## 2026.11.28 (2026-11-09)

### Features

- **term:** show the notifications programs ask for, and mark a pane's for the phone (CLACKA-238) (fb9e481a)
- **daemon:** a long command ending is told in a notification when no one looks (CLACKA-238) (97efa151)
- **term:** variation selector 16 widens an emoji to two columns, by default (CLACKA-238) (5a542aa9)
- **term:** mode 2027 prints a grapheme cluster to a cell (CLACKA-238) (bc59b2e5)
- **term:** tell programs that ask of each resize in-band, with pixels (mode 2048) (CLACKA-238) (32e0511c)
- **term:** mouse reports in pixels for programs that ask (mode 1016) (CLACKA-238) (315b4c8e)
- **gui:** key repeats and releases for programs that ask, and Super as a modifier (CLACKA-238) (6aab7b52)
- **term:** left and right margins (DECLRMM, DECSLRM) (CLACKA-238) (c55f032c)
- **term:** overlines (SGR 53 and 55), drawn by the window and the phone (CLACKA-238) (6859ffdc)
- **term:** mouse pointer shapes programs ask for (kitty's OSC 22) (CLACKA-238) (d4cf872d)

### Fixes

- **daemon:** a long command's end is told though the next prompt comes in the same read (CLACKA-238) (858f1749)
- **daemon:** relayed notifications are bounded too, and ten a minute in all (CLACKA-238) (3a73412f)
- **daemon:** a newer daemon's lines are laid out again for a window from before the width rules (CLACKA-238) (6ff1bb0a)
- **term:** by clusters, a spacing mark or skin tone after ASCII joins it on the fast path too (CLACKA-238) (40f567b5)
- **term:** margins are put back two columns apart, and a character wider than them is dropped (CLACKA-238) (9451c416)
- **daemon:** notifications from another machine's terminals are taken in to pass on (CLACKA-238) (22678b87)
- **daemon:** a lent terminal's notifications go only where it's borrowed (CLACKA-238) (3f10aa44)
- **notices:** a program's notification is titled by what its terminal is called first (CLACKA-238) (967cb3e5)
- **gui:** a macro's keys aren't held, and a key held repeats only where it went down (CLACKA-238) (7f6f394d)

## 2026.11.27 (2026-11-09)

### Features

- **config:** one Lua for the process of windows, options every window shares, and handlers run a slice at a time (92f0597c)
- **settings:** the :Settings menu for window options and keys, and :mappersist (9f28f1eb)
- **settings:** the menu's docs, NEWS, a :Tutor step and a look script; tidier layout (21520af5)
- **settings:** the font picker lists monospace families, found off the window's thread, and Tab lists them all (75f99cfa)

### Fixes

- **config:** a window's command-line font is how it started, and keys follow bindings another window made in the same batch (42eea58f)
- **config:** a handler that has had its time isn't resumed, and a stop asked too late stops nothing after (1b8b9429)
- **config:** what a guarded window's event sets off is refused in every window, and isn't kept for windows opened later (683eda71)
- **config:** Lua's requests are numbered across the process, so a reloaded config never takes the old one's answers (aad3d7cb)
- **config:** a chat's turn ending is told once by the chat's own machine, and waits for the window's daemon to say which it's on (9c61a882)
- **config:** a window that closes takes its handlers' waiting and background work with it (3ccd4504)
- **config:** client.opt in a handler of a chat's turn ending is every window's, leaving each window's own as it is (dba681f4)
- **config:** background work is bounded: a propagate binding pressed again runs once, and at most 64 handlers wait (f8aa7a64)
- **settings:** keys taken out go back to the window's own, and the keys' help over the menu has no side (6bdf76e6)
- **settings:** keys are saved and taken out mode by mode, and a row is one binding, bound by one thing (d1c598a4)
- **settings:** undoing keys recorded over saved ones binds those again (d0347ae5)
- **settings:** an option read as a window opens shows and steps from what's saved (ec24acb2)
- **settings:** keys an agent's input can't save leave nothing to undo (0739b07f)
- **settings:** undoing keys the user's config binds now is refused, and kept (63ea5d80)
- **settings:** taking out keys and a row's tag go by what bound them in every mode (4eb32492)
- **settings:** the config's line opens only on this machine's daemon, or the bar says why not (0d5b55d0)

## 2026.11.26 (2026-11-09)

### Features

- **daemon:** terminals' scrollback survives restarts and reboots (c233a40e)

### Fixes

- **daemon:** history files are read only up to what's written: 16 MiB, 24 MiB inflated (49cde976)
- **daemon:** history is read only from the user's own folder, theirs alone, and their own files (58b327e9)
- **daemon:** one history job waits for each terminal at most, a newer one in its place (47065531)
- **daemon:** forgetting a terminal's history is said done only once it's on its way, and logind waits for all of it (30fc4c0c)
- **daemon:** every start sweeps away history files of terminals it doesn't have, and half-written ones (99a779ef)
- **daemon:** only an agent's own terminals go unkept, and one that becomes one loses its history file (87140ada)
- **daemon:** :forget behind a full-screen program forgets the whole main screen (9d7b4111)
- **daemon:** kept blocks ride on their rows, and forgotten lines stay forgotten when lines are numbered again (37e17649)

## 2026.11.25 (2026-11-09)

### Features

- **images:** one image layer for every pane (CLACKA-239 part 1) (c5c39f03)

### Fixes

- **images:** a copy that can't be made or kept is made once, never in a loop (f246a0f4)
- **images:** pin a picture only while it's shown, and keep the limits hard (530279ef)
- **images:** a file that hangs holds nothing up (2d887a92)
- **images:** Markdown's images are read only within its project, never through a link (e0f4c616)
- **images:** Markdown asks for at most 64 images, near the view, each once (c18d0414)
- **images:** a daemon passing a chat on gets its thumbnails' pixels (f3bb1af5)
- **images:** what's lent to another machine's daemon is its alone, images too (ab20dadd)
- **images:** a client's thumbnail is its pixels, never which image it is (266ade47)
- **images:** a daemon starting afresh takes away images a handover left (20a9f00e)
- **images:** a chat's original is written in base64 on the images' thread (952bc0df)
- **images:** a JPEG too big to decode within the limit isn't decoded (e2ecab8a)
- **images:** an image whose decoding panics fails, and nothing waits on it (8f2c9492)
- **images:** a window's images are its daemon's, and checked against their IDs (4dc77699)
- **images:** only so many chats' originals are written in base64 at once (bdf32a61)

## 2026.11.24 (2026-11-09)

### Features

- **layout:** zoom a pane, and reopen what was closed (63348c38)
- **gui:** hints mode labels what's worth picking in any pane (c034b8a1)

### Fixes

- **layout:** arriving at a zoomed tab keeps it zoomed, and hints go with their pane (5305a3f5)
- **layout:** a phone's switch relayed to another machine leaves its tab zoomed (447566d3)
- **daemon:** a session waits for what was left of its stopped agent to go (f28f8efb)
- **daemon:** a review opened again is of its chat (d7f77f87)
- **gui:** what hints copied is said as links are shown, cut short (59fd6c60)
- **daemon:** a subagent closed with its parent's tab is kept, and comes back under it (721437d3)
- **daemon:** programs a shutdown ends come back in their folders after an upgrade, or as the daemon stops (83bb73af)
- **agents:** notices keep their subagents' cards through an upgrade (0ab3a450)
- **agents:** a notice handed over without its cards reads them from its text (baff1bfc)
- **chat:** a finished chat's line says no agent when none is known (8264a8e4)
- **bench:** the keystroke gate is built whole, never incrementally, as its baseline was (0734a03a)

## 2026.11.23 (2026-11-09)

### Fixes

- **tutor:** a lesson's files are made where its panes are (protocol 143) (0deb508c)
- **tutor:** a daemon relaying makes no lesson's files (f653eb13)
- **tutor:** only the window that made a lesson's folder changes it (df72d8ee)
- **tutor:** writing a lesson's text again makes no other file (49420acd)
- **tutor:** lessons' folders are removed through the folder they're in (f4e69ac5)
- **tutor:** lessons' folders are removed off the loop, never a connected window's (cb3a6d7b)

## 2026.11.22 (2026-11-09)

### Features

- **config:** one option schema, provenance, settings.lua and :setpersist (6a7fc01f)
- **tutor:** teach :setpersist and :verbose set in the wrap lesson (cbf56590)

### Fixes

- **config:** clackatoo config font names the system's font as its default (2dac977f)
- **config:** saving checks every value, and settings.lua escapes control characters (500d564b)
- **config:** saving keeps settings.lua's comments, blank lines and order, block comments included (f9bbf928)
- **config:** saved settings are synced to disk, keep their file's mode and leave nothing half written (cfa4c5eb)
- **config:** saving through a link changes the file it links to and keeps the link (e7dfe420)
- **config:** clackatoo config takes the lock :setpersist takes (c6fd2833)
- **config:** settings.lua refuses names Luau keeps for itself, naming the line (7b892734)
- **config:** a config that waits as it loads is loading until it ends (0fd0ceff)
- **config:** a config file that can't be read is said in the bar, and startup.toml's reader never panics (db1c9362)
- **tutor:** the wrap lesson teaches :verbose set and :set nu& and never saves to your config (11134d1e)

## 2026.11.21 (2026-11-09)

### Fixes

- **daemon:** a shutdown no longer closes the panes of the shells it ends (aa2d6186)
- **daemon:** logind started again is heard under its new name (45c96f82)
- **daemon:** logind's lock is asked for again, and held workspaces let go (060e8a42)
- **daemon:** logind's new names are heard from before its name is asked (e4acf62d)
- **daemon:** only logind's own answer is taken for its lock (7d5b87f8)
- **daemon:** panes kept for a killed program close as the daemon upgrades (24f36235)
- **daemon:** only the user's terminals a signal ended keep their panes (670e5a84)
- **web:** a Home Screen page takes the large viewport with the keyboard closed (acb89b3b)

## 2026.11.20 (2026-11-09)

### Fixes

- **agents:** a big change worked out into the next turn isn't settled as that turn's end (a7b6ed3a)

## 2026.11.19 (2026-11-09)

### Features

- **explorer:** say in an explorer's bar when inotify has run out (9a8d252f)
- **term:** answer DECRQM, DA2, XTGETTCAP, DECRQSS and XTWINOPS, and keep mode 2026 (42343715)
- **term:** keep the kitty keyboard protocol's flags (45d115f7)
- **term:** keep how far a program says its task has got (OSC 9;4) (0877a6b5)
- **protocol:** protocol 139 TERMINAL_STANDARDS: keyboard flags and progress in GridState (97b34a31)
- **gui:** send keys in the kitty keyboard protocol, and show progress on tabs (1a3da7f2)
- **daemon:** hold a terminal's views while its program draws a frame (mode 2026) (ec069229)
- **daemon:** handover v46 carries what programs asked of terminals (add27718)
- **term:** answer programs' colour questions (OSC 10/11/12, OSC 4) with the window's colours (e29981dd)
- **remote:** :Agent@desk's start page asks desk what a chat there could be (63e5cc00)
- **agents:** Sign in and New chat on a failed turn; names keep emoji joiners (f13f1002)
- **daemon:** run ahead of the user's builds, and keep what it starts apart (CLACKA-231) (8adef551)
- **daemon:** say how its priority went, and when lingering would help (CLACKA-231) (87ef1cb8)

### Fixes

- **daemon:** one inotify instance per daemon, shared by every watch (66509d0e)
- **daemon:** an open file grown big is checked off the loop (f8bcdb8c)
- **daemon:** two paths to one git directory share its index watch (ecbe651f)
- **daemon:** read a flood of inotify events a little each turn (73c43675)
- **daemon:** back off from making the inotify instance on every path (30af4052)
- **daemon:** signs' and the display's watches take no explorer room (6b27a22a)
- **daemon:** blame inotify only for buffers it couldn't watch (452da721)
- **term-standards:** build fixes after the rebase, and the v46 fixture (9ca29827)
- **gui:** F3 under disambiguate is CSI 13 ~, not Enter (68806d58)
- **protocol:** the marks test sets aside the terminal-standards fields too (49ae81c1)
- **term:** never say back what a program asked, and drop key flags a program left (4262ffd0)
- **protocol:** TERMINAL_STANDARDS is 139, after the .19 batch's FILES_NOTICE (7d124a93)
- **agents:** the user's Stop holds a chat until they write there again (0ca0a08e)
- **agents:** a chat can't message one with the browser or a window it lacks (3b7e3c08)
- **browser:** a page can't fill the daemon with dialogs or long addresses (4e991262)
- **browser:** Off, Stop and closing stop what the agent asked the browser to do (56593609)
- **browser:** a long-named container can't make an outline slow, nor hold up a stop (c03b9a16)
- **agents:** finished activities are let go, so the caps never fill for good (7aefddea)
- **agents:** a tool's long list is refused before its items are read (057ea28f)
- **agents:** explore shows the chat's own explorer again, not a new pane each time (3c388e75)
- **agents:** a tool naming thousands of files names 256, each once (20d8200c)
- **agents:** a big file a tool changed is read off the loop (453a63f3)
- **agents:** read what tools change through one regular open, bounded, never a stat first (75c5ba70)
- **agents:** a chat stopped and at rest may be rewound, copied and switched (8a11fb6c)
- **agents:** only the user's Stop again, with no turn since, drops what waits (193daeed)
- **agents:** an activity's notice to a stopped chat waits for the user (4942968d)
- **agents:** a stopped chat hears what an upgrade stopped, once the user writes (338ee338)
- **agents:** a chat and one it started message each other whatever browser or window they hold (1f27df39)
- **agents:** small things of Stop holding and the browser's dropped acts (fa6ad295)
- **agents:** never let go of an activity whose outcome isn't seen (6de68fbe)
- **agents:** an activity let go leaves its id, which never starts a job again (9e412537)
- **agents:** a big file a tool changed is read from the handle opened on the loop (a4aa9550)
- **remote:** a chat in a borrowed pane counts in the workspace that borrowed it (227b1024)
- **remote:** a window typing puts back a phone's fit of another machine's terminal (bb4e2d1e)
- **gui:** :Board@desk with no name lists and opens desk's boards (8e65e52f)
- **remote:** another machine's terminal tabs are named from its own home (cf3b68f4)
- **remote:** only a client following a relayed terminal fits it, and a fitter gone is forgotten (2c1f8f3d)
- **remote:** where a connection not passed on keeps its files is told to no one (bba505c9)
- **remote:** a daemon is taken at its word only about where its own files are (7c9319db)
- **gui:** :Agent@desk from another machine's pane asks a daemon that can say (9570b084)
- **remote:** a window here is still told where an unshared connection keeps its files (06c02d90)
- **release:** the fuzz targets' lock file follows each release's version (f90f1851)
- **daemon:** priority's leaves after upgrades, the lock, and quick spawns (CLACKA-231) (a44bb8b7)
- **daemon:** pasted images' clipboard helper goes in the terminals' leaf (CLACKA-231) (3ea6aeb6)
- **release:** only a tree with fuzz targets updates their lock file (62cdf40a)

### Speed

- **daemon:** check agents' big edits to open files off the loop (4caed0e3)
- **daemon:** move programs into their leaves off the loop (CLACKA-231) (edbef497)
- **daemon:** terminals and the browser are moved off the loop too, with what they've started (CLACKA-231) (f3bbb49e)

## 2026.11.18 (2026-11-09)

### Features

- **web:** every window is told when a device pairs (f91b204d)
- **web:** windows are told of each device paired until one has shown it (protocol 134) (3db89569)
- **agents:** Codex's background commands on the shelf, branches of closed chats off the start page (protocol 135, CLACKA-232) (6b42090b)
- **agents:** a command's output in a terminal pane below its chat (CLACKA-24) (05101714)
- **cli:** clackatoo files opens a folder in an explorer, in a new tab (c6fa30a3)
- **explorer:** send what git says of an explorer's files as what changed (f9c72788)

### Fixes

- **web:** a device can't list devices or unpair another (bfd8b320)
- **web:** no notifications for devices that aren't let in (a72dfc58)
- **web:** count connections by /64, and make room by closing the oldest idle (f1df3437)
- **web:** limit how fast connections open and how many handshakes a turn does (99cf655e)
- **web:** say refused connections in the log once a minute, take 64 a turn (b95ce5a8)
- **web:** Ctrl+Enter steers while the agent is starting, as the buttons do (9c8e86a6)
- **web:** a daemon started afresh never gets drafts or keys meant for its old chats (569c84b0)
- **web:** a reload shows its kept draft before connecting, and drops it for a new run (9a2945f2)
- **web:** act on nothing by number until the workspaces confirm the run (1f78dac1)
- **web:** the connection limits can't be used to keep a device out (bb7071da)
- **web:** a device paired while no window is open is told to the next (48a55f6e)
- **web:** say nothing to the daemon until the run is confirmed the same (01b87719)
- **web:** a connection that shows a device's token outranks any that doesn't (55f552ac)
- **agents:** clippy's doc and deref, and a live check of a command Codex leaves running (CLACKA-232) (24a24d04)
- **agents:** background commands survive a live upgrade, never stray once let go, and branches keep their agent (CLACKA-232) (eba8ca0f)
- **agents:** a command's streamed output is kept under its tool's own id (9729c4e4)
- **explorer:** rooting an explorer where it's rooted answers the asker (758fdfd7)
- **explorer:** name the loop's handler of merged marks marks_merged (88bd7ad5)
- **explorer:** a rerooted explorer keeps no marks of where it was, and the first comes at once (49719e24)

### Speed

- **explorer:** merge and diff what git says on the thread for git (f8bb260c)

## 2026.11.17 (2026-11-09)

### Features

- **terminal:** paste the clipboard's image into a terminal on any machine (CLACKA-227) (41d382c6)
- **editor:** r and Enter breaks the line in place of the characters, as Vim's (8dae733d)
- **vim:** Y yanks to the line's end, as Neovim's, in every pane (b49e9b88)
- **explorer:** a drop on .., out of the explorer's root, asks first (f3b47821)

### Fixes

- **terminal:** name the image's type for wl-copy, and refuse a phone's clipboard paste where it connects (CLACKA-227) (5c6b1c5c)
- **terminal:** keys typed after a pasted image wait for it, and the review fixes (CLACKA-227) (244c8aab)
- **chat:** a sign-in an agent says ran out by itself names the login command (5e64de21)
- **activities:** a result keeps the end of the output, with how the command ended (2d0dfc63)
- **subagents:** a subagent the user sent back doesn't close with the chat that started it (c861a7d0)
- **options:** carryover goes no higher than the daemon takes, 50000 (94b5bde1)
- **mentions:** only a command the agent runs goes without its mentions, not any message starting with a slash (cc410fdb)
- **options:** chatbrowser's short name is cbr, as cb is clipboard's (6fdd8ba9)
- **web:** web.toml's lock_after is read, in range, and unknown keys are logged (c8756219)
- **chat:** the slash menu leaves out the window's command the agent offers in any case (931d1072)
- **chat:** an agent's image keeps to the pixels a pasted one may have, one cap for both (f9f52c13)
- **agents:** one agent wrong in agents.toml is left out alone, not every agent (77d66a54)
- **editor:** r with a count past the line's end fails, stopping a macro, as Vim's (d31f6544)
- **vim:** Del while a count is typed takes its last digit off, as Vim's (e589b15d)
- **editor:** visual D, X, C, S and R take the lines selected, as Vim's (62596565)
- **editor:** visual A types after the selection's end, as Vim's, not at the line's end (0d344721)
- **explorer:** only a key pressed now answers a drop's question, as a link's (12572fb6)
- **explorer:** a drop's need for a key pressed now goes with its question, never to the next (f1538bca)
- **term:** end a compacted history line as a raw one ends (7e3e28a6)
- **web:** follow keyboard transitions frame by frame, and show the phone's measurements (CLACKA-159) (f0caf9bb)
- **web:** the measurements check taps its button however hover is emulated (CLACKA-159) (2ff5f31f)
- **web:** the list's expected taps include Screen measurements, and clippy's line limits hold (CLACKA-159) (efe8af81)
- **web:** tapping the terminal's rows applies its typing layout though its focusin goes unheard (CLACKA-159) (6b69ef54)

## 2026.11.16 (2026-11-09)

### Features

- **window:** one process for every window, so new windows open at once (81663f6c)
- **daemon:** start the daemon and ssh as a client's origin would (fc71f67e)
- **daemon:** fork a process apart from this one, and test origins (89eab24e)
- **window:** clackatoo open hands its window to the process of windows (0093cd1b)

### Fixes

- **window:** hang up a closed window's connection while its process lives on (cdfbeced)
- **window:** reopen a window after :update with its own arguments (ef6bf329)
- **window:** a process of windows of its own, apart from any terminal (31aebbd2)
- **window:** each window's own font, tutor directory and Lua output (f2865afb)
- **window:** fork the process of windows, and hand it the window directly (e0376a60)
- **daemon:** a forked child that can't be set apart ends at once (f0b35fa9)
- **window:** group the odd windows, take windows while starting, count GPU losses once (4c57ef27)

## 2026.11.15 (2026-11-09)

### Features

- **desktop:** open folders and files from file managers (6c65147c)
- **editor:** ask once per folder before its language servers run its code (8567207d)
- **chat:** subagents finishing show as a card, other agents' messages as quotes (9a0ff2f0)
- **chat:** gx on a finished subagent's line opens it; clippy's lints (17d87c4d)
- **gui:** show an agent's window access as a badge in the top bar, not the title (CLACKA-225) (71e8bb1b)

### Fixes

- **open:** reveal panes only in windows that say so, asked on this machine (d86c8beb)
- **desktop:** keep Thunar's own actions, and never claim folders in the entry (e53fc1ac)
- **editor:** trust what ran only after an upgrade from a build that never asked (50218d76)
- **editor:** ask about a folder a file is moved or named into, by its machine (ad9326b1)
- **chat:** every card of a notice's chats is boxed, with an answer or not (a8cf70b1)
- **tools:** agents are told how many more subagents they may start (841abcb6)
- **tools:** start_chats starts as many as the Subagents setting offers (fda5cf79)

## 2026.11.14 (2026-11-09)

### Fixes

- **agents:** know clackatoo's own tools only by what the adapter says (65d35ac0)
- **agents:** show what could hide in an agent's question (98ad2c44)
- **agents:** Always allow commands only where Tools says so (0ade9bbf)
- **window:** native Control can't run commands or finish macros later (b58a62da)
- **agents:** Plan and Read-only modes hold for clackatoo's command tools (fc3a2977)
- **agents:** a tool question goes once Tools are off or the mode rules it out (1a636b93)
- **agents:** cap the agent's questions and their answers (1a34eabc)
- **agents:** quote a chat's words when another agent reads them (8d4e80d9)
- **agents:** show where a command would run as code, and check it's there (19b9c958)
- **agents:** make fence tags random, not the clock's (a10d788a)
- **agents:** say an answer was cut off in a finished notice again (4420ce5e)
- **agents:** a server named clackatoo is ours only if clackatoo serves it (f8004ed9)
- **window:** Control says it acts as you, and refuses more of what's yours (c125177a)
- **agents:** tighten questions and quoted answers after review (3e0fcb64)
- **window:** refuse :update from automation, and Lua's queue under Control (899f509e)
- **agents:** a chat's MCP server shows a secret per session (7459b121)
- **agents:** joiners stay only between what shows, three at most (7a216749)
- **agents:** sign MCP secrets with the machine's key, so upgrades keep them (3fe9c923)
- **agents:** MCP secrets end with the daemon's run, and keep their sessions (090d8737)

## 2026.11.13 (2026-11-09)

### Fixes

- **daemon:** read ignore files bounded, never through links, pipes or devices (a06526d7)
- **daemon:** make a save's new file exclusively, at a name no one can guess (d67f3725)
- **daemon:** open a buffer's file without waiting, and only if it's regular (cbc05be0)
- **daemon:** find and run language servers only through PATH's absolute directories (29537c3c)
- **gui:** count Markdown nesting without overflowing (a63a7872)
- **gui:** ask before opening a link that isn't a plain web link (4a8affce)
- **daemon:** read ignore files as git does, bounded, from where a walk really is (bcb4cb79)
- **daemon:** look at a file before opening it, and read a said-empty file only so far (eae12108)
- **daemon:** keep a save's new file's name within NAME_MAX (daa1e47a)
- **daemon:** never give a child an empty PATH, and say so for agents (f9299f89)
- **daemon:** an agent's write can't follow a link out of its project into a new folder (236c9cc9)
- **gui:** show a link's hidden characters by the daemon's own list, and ask for mailto with % (0e4b308d)
- **gui:** a link's question shows its target whole, and only a key pressed for it answers (8022bf50)
- **daemon:** bound the ignore files a walk reads, and keep what's compiled for the next (d214e715)
- **daemon:** reach agents' files from the project's root without links, and open only what was looked at (ba534874)
- **gui:** show a link's target in ASCII alone, and open it only once it was drawn whole (f50cf945)
- **daemon:** ask language servers to stop before waiting on the disk (94c2adf7)
- **daemon:** write the known machines as the daemon stops only if they changed (cc4a1722)
- **links:** say why the daemon there stopped, not the reset after it (76b399e8)
- **daemon:** give the boards and recovery files their time before the disk waits (58a9296a)
- **links:** write the keys learned once the connections' threads have ended (86ad376f)
- **links:** only a machine's own key puts a connection in its place (795622b9)
- **window:** hide what's typed for every ssh question but ssh's own about a new host (722cea84)
- **known:** know so many machines' keys, and never set the file aside for its size (96b72696)
- **relay:** look at another daemon's listening ports only so far (f2e540e7)
- **links:** a connection keeps its machine, and proves a machine passed on by its vouched key (6b4884ad)
- **known:** never replace a key known, and never turn a met key away for room (b631dfd1)
- **links:** unproved claims stay unproved through upgrades, and give way only to the user's own (14c5ee94)

## 2026.11.12 (2026-11-08)

### Fixes

- **term:** drop whole replies to queries once 64 KiB wait (c2b40664)
- **term:** cap a mark's command and the shell's directory, and share it (8f7211f1)
- **client:** refuse a daemon socket another user listens on (1ff7e217)
- **term:** a signed C mark never rewrites a command already signed (17453ce7)
- **remote:** the bridge's ssh forwards no agent or X display (0248fd49)
- **shell:** tracing at startup never prints the secret (021ff2d2)
- **term:** unbracketed pastes lose control characters too (f7125e74)
- **gui:** filter the window's title as tab names are, and cut it (1c34ac14)
- **tools:** an end a command's output marks isn't taken while it runs (4ad01a4e)
- **tools:** what's seen of a shell being back follows each command (67fed582)
- **shell:** bash that can't sign its commands keeps no secret (3de6e6a5)
- **term:** clipboard answers share the replies' limit (2d0c91b8)
- **gui:** one list of characters that hide text, and the title set apart (0bbd9e09)
- **tools:** a reset doesn't end a wait, and a real end is seen promptly (997d15a5)
- **shell:** bash that stops signing at a later prompt drops the secret (93473114)

## 2026.11.11 (2026-11-08)

### Features

- **explorer:** send a folder listed again as what changed in it (a4e0bc05)
- **explorer:** drag files with the mouse onto a folder, an editor or a terminal (70deea36)

### Fixes

- **explorer:** a drop is typed safely, where it was dropped, and asked where it lands (6b8c06d0)
- **explorer:** ask for changes again when the last window that didn't leaves (3bb76144)

## 2026.11.10 (2026-11-08)

### Features

- **agents:** per-chat Subagents setting and configurable subagent limits (ccb1cc9a)

### Fixes

- **agents:** hold every chat's Subagents setting to what it may have (911242b6)
- **agents:** wake orphaned subagents by their family's budget (2376593d)

## 2026.11.9 (2026-11-04)

### Fixes

- **remote:** preserve federated panes and edit receipts across upgrades (8a510d0b)

## 2026.11.8 (2026-11-04)

### Features

- **vim:** share macros, marks and jump history across panes (e45e9f43)

## 2026.11.7 (2026-11-04)

### Features

- **chat:** share Vim motions and restore visual selections (910f98b2)

## 2026.11.6 (2026-11-04)

### Fixes

- **gui:** route pointer input consistently across panes (448e2d25)

## 2026.11.5 (2026-11-04)

Nothing to note: tests, chores and tidying.

## 2026.11.4 (2026-11-04)

### Fixes

- **gui:** share pane status and focus handling (e39b89c8)

## 2026.11.3 (2026-11-03)

### Features

- **agents:** count down automatic terminal closure (CLACKA-207) (03a9be7d)

## 2026.11.2 (2026-11-03)

### Fixes

- **gui:** align terminal and subagent headers (CLACKA-207) (4775f503)

## 2026.11.1 (2026-11-03)

### Features

- **agents:** label spawned terminals and close completed terminals never selected (CLACKA-207) (42cd658c)

## 2026.11.0 (2026-11-02)

### Fixes

- **chat:** keep running subagents visible after later messages (CLACKA-206) (81626cd7)

## 2026.10.112 (2026-10-29)

### Fixes

- **daemon:** a handed-over queue stays paused; a message sent to an empty one unpauses it (CLACKA-185) (f38a4747)

## 2026.10.111 (2026-10-29)

### Fixes

- **daemon:** an empty queue comes back from an upgrade unpaused (CLACKA-185) (12826090)
- **daemon:** known machines wait for every writer thread before writing the last time (CLACKA-204) (582b290e)

## 2026.10.110 (2026-10-29)

### Features

- **gui:** rewind a chat with dG, edit a message with cc, and switch its branches (CLACKA-198) (2a8956be)
- **daemon:** copy a chat's turns into a new chat with ChatAction::Fork, protocol 122 (CLACKA-198) (a7db038c)
- **gui:** :fork and :|fork copy a chat into a new chat, and /fork and /branch do too (CLACKA-198) (83d5445a)

### Fixes

- **daemon:** a cut or a switch sends the chat whole to viewers that had everything (CLACKA-198) (22beac90)
- **gui:** a rewind names its turn and asks, a switch asks about files, and paging keeps the question's turn (CLACKA-198) (aed8a363)
- **daemon:** a closed copy gives its turns' undo back, a copy not shown is undone, and grants aren't copied (CLACKA-198) (b0b46f81)

## 2026.10.109 (2026-10-29)

### Features

- **daemon:** note where a chat's session can be forked, and ask agents to fork (CLACKA-198) (3856877d)
- **daemon:** rewind a chat's conversation and switch between its branches, protocol 121 (CLACKA-198) (8cc828a1)
- **daemon:** hold a subagent's finish notice while the branch that started it isn't shown (CLACKA-198) (89a3e166)
- **daemon:** a rewind or a switch undoes and redoes the files of the turns it takes out (CLACKA-198) (8061ee1a)
- **daemon:** keep branches past the bounds as stubs, and in the saved workspaces (CLACKA-198) (078f0a46)

### Fixes

- **daemon:** fork a branch only at a point, keep the branch just left, and hold what's sent while one is pending (CLACKA-198) (f8d5fc40)
- **protocol:** leave turns on another branch out for peers before protocol 121 (CLACKA-198) (4e446382)
- **protocol:** show older peers a turn on another branch as an index no conversation reaches (CLACKA-198) (e88f8663)
- **daemon:** redo only what leaving undid, and match a stub's turns only on exact evidence (CLACKA-198) (ac3a5f44)
- **daemon:** a branch shown again leaves its files to the user, and stubs match every turn (CLACKA-198) (890d82bf)

## 2026.10.108 (2026-10-29)

### Features

- a subagent in a pane keeps its parent, profile and limits through a cold restart (CLACKA-184) (cd98538c)

### Fixes

- a restored subagent's mode is never above its parent's, and its parent is in its workspace (CLACKA-184) (bfc034aa)

## 2026.10.107 (2026-10-29)

### Features

- **gui:** Codex's Plan mode is in the permissions menu beside its mode (CLACKA-197) (3dd17659)
- **daemon:** ask every agent for ACP notices, and keep Codex's Plan mode as it leaves it (CLACKA-197) (83e4c786)

### Fixes

- **daemon:** Codex's compaction is the turn's line, not a tool row (CLACKA-197) (724c5616)
- **daemon:** an answer to a change asked for is followed too, and nothing a session tells again is (CLACKA-197) (8db1c33e)
- **daemon:** an agent can't keep a mode it raises itself, and the phone shows Codex's Plan mode (CLACKA-197) (a843f609)
- **daemon:** rank known agents' modes from a table, put a raise back at once, and leave Plan only as the user said (CLACKA-197) (c7d0355d)

## 2026.10.106 (2026-10-29)

### Features

- **daemon:** say where a background task's output goes, protocol 120 (CLACKA-199) (c2f8f042)
- **gui:** follow a background task's output from the task shelf (CLACKA-199) (4150628f)

### Fixes

- a task's output is followed by chat and task, from Claude Code's temp area only, with tail by its path (CLACKA-199) (0998c122)

## 2026.10.105 (2026-10-29)

### Features

- **protocol:** read the files a chat message mentions, @path, one way everywhere (CLACKA-193) (dd91a601)
- **daemon:** send the files a message mentions to the agent as links or their text (CLACKA-193) (aad9c012)
- **gui:** complete @path from the chat's project files, show mentions as chips that open, and :Ask (CLACKA-193) (007b28dc)
- **web:** show the files a message mentions as chips (CLACKA-193) (4de4a9a4)
- **protocol:** protocol 119, CHAT_PATHS: where a chat works, made absolute; may_mention_files (CLACKA-193) (27a11467)
- **gui:** :Ask writes paths from where the chat works; Stop & send for a message mentioning files (CLACKA-193) (f29fafe3)
- **web:** Stop & send on the composer's steer button too (CLACKA-193) (0f0b2081)

### Fixes

- **gui:** Up keeps walking through messages sent that mention files, and one settle_image after the rebase (CLACKA-193) (99a9813c)
- **daemon:** mentions read on a thread each with a 2 s deadline, lexical check first, one safe handle; Stop never waits; steering stops only for files (CLACKA-193) (478c4d07)
- **daemon:** resume leaves out only the file text a message's own mentions account for (CLACKA-193) (b745fd31)
- **gui:** a mention opens from where the chat works, in the tab's editor; the look asks with <Space>a before gf (CLACKA-193) (36a3b783)
- **daemon:** what was read goes only with its own message; one steering read a message; the project canonicalized for mentions (CLACKA-193) (fdf69b48)
- **daemon:** a background tab is renamed when its command runs between two looks, and keeps its start name at its first prompt (CLACKA-203) (cdf02889)

## 2026.10.104 (2026-10-29)

### Fixes

- **daemon:** don't look again at a file whose merged change was refused (CLACKA-201) (9eb58795)
- **daemon:** a command's change during a pending merge is the agent's, after it (CLACKA-201) (3e3b9c94)
- **daemon:** another writer during a pending merge isn't the agent's (CLACKA-201) (2d17bcc7)
- **daemon:** the same write heard again during a pending merge isn't another (CLACKA-201) (fa5293cb)

### Speed

- **daemon:** merge agents' big changes to open files off the loop (CLACKA-201) (02b26112)

## 2026.10.103 (2026-10-29)

### Features

- **daemon:** keep each chat's draft and the user's messages for the prompt box (CLACKA-192) (61366721)
- **gui:** Up recalls the messages sent in a chat, Ctrl+R finds one, drafts stay, and queued messages come back to edit (CLACKA-192) (8955a84a)
- **daemon:** a draft sent from any client is no one's draft any more (CLACKA-192) (044d5fd8)
- **web:** the phone's box starts with what's typed elsewhere and says what it leaves typed (CLACKA-192) (9a915f7d)

### Fixes

- **gui:** a queued message being taken back as the daemon goes out of reach goes in the box, not nowhere (CLACKA-192) (fd654b27)
- **daemon:** drafts are numbered, say who set them, come back to their setter, and queued messages are taken back into the draft (CLACKA-192) (2b19e693)
- **gui:** a box takes a draft only if it hasn't changed since the last it took or told, never its own (CLACKA-192) (ed4cd0d4)
- **web:** the phone takes drafts by the window's rule and tells its own as typing pauses (CLACKA-192) (3a5575fa)
- **daemon:** a draft not known is None, and taking back answers with the message alone (CLACKA-192) (92931a9d)
- take-back puts the message before the box's own text, an emptied box tells the empty draft, and an unknown draft is left alone (CLACKA-192) (50d7c94c)

## 2026.10.102 (2026-10-29)

### Features

- nest Claude Code's Task subagent work under its tool call (CLACKA-195) (c471a989)

### Fixes

- nothing that must be seen folds away under a Task's card (CLACKA-195) (990db449)
- cards open over a tool asked about whenever it nests, and a Task's line counts every tool that may change something; protocol 117, handover v39 (CLACKA-195) (ce3e998c)

## 2026.10.101 (2026-10-29)

### Features

- **gui:** desktop notifications for chats you can't see (CLACKA-194) (2949e62d)
- **protocol:** the list of chats says whether a chat's last turn failed (protocol 118, CLACKA-194) (56ff7e49)

### Fixes

- **gui:** ask for notification signals only once the bus has said hello (CLACKA-194) (a5056308)
- **gui:** notifications from review: only the server's signals, its restarts, late answers (CLACKA-194) (e835b3f4)

## 2026.10.100 (2026-10-29)

### Features

- **daemon:** agents' processes go on through upgrades (CLACKA-188) (b25f6363)

## 2026.10.99 (2026-10-29)

### Features

- what agents say of a turn beyond its words, in the daemon (CLACKA-196) (46bbb8fc)
- **gui:** retries, compaction lines, exit codes, cost and resend in the chat (CLACKA-196) (b86ef1ae)

### Fixes

- **daemon:** a compaction said finished twice stays one line, and an unknown failure on an answer fails the turn (CLACKA-196) (7ba1e1d4)
- **protocol:** what a turn spent leaves out a cost of nothing (CLACKA-196) (1c88df25)
- **protocol:** an older window shown only unknown answers can still say no (CLACKA-196) (96034e30)
- **daemon:** review of failures, resending, compaction and agent images (CLACKA-196) (5244d148)
- **gui:** resending asks first after commands ran, and a failure quotes the agent as code (CLACKA-196) (c9d15c67)
- **daemon:** a failure said by itself and on the answer shows once, and a role goes again only if never heard (CLACKA-196) (f29754c3)
- **gui:** resending asks first after any tool that may have done something, for that turn alone (CLACKA-196) (e3588157)

## 2026.10.98 (2026-10-29)

### Features

- **daemon:** keep the agent's slash commands in the chat's view, and send a command alone (CLACKA-189) (43b364cb)
- **gui:** a / menu of the agent's commands in the chat's box, and its own done natively (CLACKA-189) (83dbc00c)
- **web:** list the agent's slash commands as / is typed on the phone (CLACKA-189) (1e332a21)

### Fixes

- slash commands from review: words after a name go as words, and only real commands hold the role back (CLACKA-189) (0af71bbd)

## 2026.10.97 (2026-10-28)

### Features

- let agents ask the user questions and open links (ACP elicitation) (CLACKA-191) (12e120ef)
- **gui:** fill in an agent's form, open its link and approve its plan in the chat (CLACKA-191) (75b12971)
- **web:** answer an agent's form, open its link and see its plan on the phone (CLACKA-191) (6a5e1e60)

### Fixes

- **web:** what's filled in one form never lands in the next or another chat's (CLACKA-191) (e2cd808c)
- **daemon:** a form waiting when a chat moves to another agent is cancelled at the one it left (CLACKA-191) (6e0ec931)
- **daemon:** bound what an agent's form may hold, and show nothing hidden in it (CLACKA-191) (663743cf)
- **gui:** open only a plain web link a form gives, show where it goes, and scroll a long message (CLACKA-191) (0b7ae45c)
- **web:** open only a plain web link a form gives, show where it goes, and wait a moment before a form's buttons answer (CLACKA-191) (81f6e02f)
- a link's host can't be faked or hidden, and a form is read no further than it keeps (CLACKA-191) (fb557d95)
- **protocol:** a link's host may hold no `%` nor an address browsers read otherwise (CLACKA-191) (265dcfcd)

## 2026.10.96 (2026-10-28)

### Fixes

- **daemon:** an upgrade keeps where chats stand, and tells agents what it stopped (CLACKA-187) (329e1164)
- **daemon:** cut-off waits hear their chat settle, and upgrade notices are bounded (CLACKA-187) (325bb4fe)

## 2026.10.95 (2026-10-28)

### Features

- **daemon:** trace agents' ACP traffic with CLACKATOO_ACP_TRACE (CLACKA-200) (ecef770d)

### Fixes

- **daemon:** a turn Claude Code kept as stopped is told again as stopped (CLACKA-200) (d9197270)
- **daemon:** work out agents' changes to big files off the loop (CLACKA-200) (fce139f0)
- **daemon:** stop what a dead agent started at once (CLACKA-200) (3b5314fd)
- **daemon:** queue a message sent while the agent answers (CLACKA-200) (228395cd)
- **daemon:** keep agents' big-file changes in order per file, not per chat (CLACKA-200) (dceb4b0d)
- **daemon:** take secrets out of assignments and URL queries in traces (CLACKA-200) (c312069c)
- **daemon:** make agent trace files new, in a directory that's safe (CLACKA-200) (11d6228e)
- **daemon:** bound the wait for big-file changes, and fail a gone worker's at once (CLACKA-200) (90a0b623)
- **daemon:** tell secret names by their words, and catch headers and more key prefixes in traces (CLACKA-200) (533b5b0b)

## 2026.10.94 (2026-10-28)

### Fixes

- **daemon:** subagents stay open, agents message freely, and parents hear (CLACKA-186) (43d92273)
- **daemon:** quote messages by characters and retell a subagent that ended mid-turn (CLACKA-186) (3e8d4200)
- **daemon:** notices say what's unheard as they begin, and are bounded (CLACKA-186) (c12682c4)
- **daemon:** a held notice stays held and holds nothing else up (CLACKA-186) (a91046c2)
- **daemon:** a chat with the user's message pending hasn't settled for waits (CLACKA-186) (6e868f1b)

## 2026.10.93 (2026-10-28)

### Features

- send the agent's plan to windows in the chat's view (CLACKA-190) (02698967)
- show the agent's plan above the chat's box, and on the phone (CLACKA-190) (321747e9)

### Fixes

- review of the agent's plan (CLACKA-190) (b38420fe)

## 2026.10.92 (2026-10-28)

### Features

- show what Claude Code runs in the background, and stop it (CLACKA-177) (31a630fc)
- **daemon:** `tasks` in agents.toml says whether to ask an agent what it runs in the background (CLACKA-177) (9ed23863)

### Fixes

- **daemon:** pin Claude Code's adapter at 0.98.0, which finishes advisor calls (CLACKA-176) (d1d95a2b)
- show turns an agent takes by itself, rather than dropping them (CLACKA-180) (4d8add2a)
- review of agent-started turns and background tasks (CLACKA-177, CLACKA-180) (445c3416)
- second review of agent-started turns and background tasks (CLACKA-177, CLACKA-180) (94bbd3a7)
- **daemon:** Claude Code's Read, Grep and Glob rows show what they found again (CLACKA-183) (5d0f84df)
- final review of agent-started turns and tool results (CLACKA-180, CLACKA-183) (39169515)

## 2026.10.91 (2026-10-28)

### Features

- **daemon:** agents start and message chats without asking (CLACKA-178) (501ad15a)

### Fixes

- **daemon:** refuse what the chat asks used to guard (CLACKA-178) (8921a28e)
- **daemon:** close the re-review's gaps in chats messaging chats (CLACKA-178) (467077cc)
- **daemon:** show tag characters agents send each other but in a flag (CLACKA-178) (a46719f8)
- **daemon:** hand over why a waiting message was dropped (CLACKA-178) (17e16115)

### Speed

- **daemon:** work out each chat's project once, as it's added (CLACKA-178) (ed403df5)

## 2026.10.90 (2026-10-28)

### Features

- **daemon:** closing a subagent's pane sends it back to its card (CLACKA-179) (4dc8a151)
- **gui:** subagents' panes say whose they are, :q sends them back, :bd closes them (CLACKA-179) (3b863f37)

### Fixes

- subagent panes' review fixes: older clients still close, kept chats stay, the bar waits (CLACKA-179) (fa2558a2)

## 2026.10.89 (2026-10-28)

### Features

- **gui:** one shared search, lists first: incsearch, hlsearch, counts and the full bar (CLACKA-171) (d73c1c19)
- **protocol:** a terminal's counted search answered in one round trip (CLACKA-171) (400abb43)

### Fixes

- **gui:** a terminal's count asked a match at a time ends once history is numbered afresh (CLACKA-171) (cecc61f1)
- **gui:** lists' kept rows follow their names, and lighting is bounded (CLACKA-171) (1c7ee7fb)
- **gui:** a terminal's count asked a match at a time is bounded, and ends once its first match is gone (CLACKA-171) (913f840a)
- **gui:** lists light a match the top edge cuts, and the found item's first wherever it's drawn from (CLACKA-171) (8c8c662f)
- **gui:** a review's comment is found again by its file and line, not only what it says (CLACKA-171) (c0f076d6)
- **daemon:** the relay passes a counted search's answer on (CLACKA-171) (4e14ec51)

## 2026.10.88 (2026-10-28)

### Fixes

- **gui:** pickers' review fixes: Caps Lock, start page Esc, one key loop (CLACKA-172) (c819a27)

## 2026.10.87 (2026-10-27)

### Features

- **gui:** incsearch shows where / and ? go and lights it as they're typed (CLACKA-170) (c953d07)

### Fixes

- **gui:** a terminal's failed motion, search or refused command stops a macro (CLACKA-169) (8abac6a)
- **gui:** Esc lets a terminal's search land, slow answers release keys, fewer false failures (CLACKA-169) (abca482)
- **gui:** incsearch keeps its start through snapshots, its last match till the next, and shows nothing when unsure (CLACKA-170) (8f65376)
- **gui:** Esc waits for a terminal's search, given-up keys keep their order, yh and yb fail as Vim's (CLACKA-169) (16231f7)
- **gui:** incsearch previews long lines safely, puts the view back after a replace, dims a stale match (CLACKA-170) (2c72c83)

## 2026.10.86 (2026-10-27)

### Features

- **gui:** hlsearch lights every match in view in editors and terminals (CLACKA-167) (2d6bab7)

### Fixes

- **gui:** a chat's failed plain motion stops a macro (CLACKA-168) (42cda7d)
- **gui:** a chat's +, 2$ and a b running out fail as Vim's do (CLACKA-168) (ea5fb73)
- **gui:** hlsearch lights what n finds, :s and :g too, at bounded cost (CLACKA-167) (c98cc6c)
- **gui:** a chat's first motion, 2$ and b fail exactly as Vim's (CLACKA-168) (56d8d59)
- **gui:** hlsearch's found match survives older turns and shorter text (CLACKA-167) (f032815)

## 2026.10.85 (2026-10-27)

### Features

- **gui:** y is Vim's yank operator in a chat, into the registers (CLACKA-165) (c2c27f2)
- **gui:** / ? n N search a chat's text (CLACKA-165) (dd98df0)
- **gui:** a chat's code block is ix and ax, as ic stays a class (CLACKA-165) (0cfac5a)
- **gui:** a chat's search lights up every match in view, until Esc or :noh (CLACKA-165) (891fe88)

### Fixes

- **gui:** a chat's yG leaves the view be, and yw takes its last word (CLACKA-165) (95ed8aa)
- **gui:** keys after a chat's search or yank wait for it to settle (CLACKA-165) (154619f)
- **gui:** under y, a chat's motions go by its lines, not its rows (CLACKA-165) (fc5af7c)
- **gui:** a chat's yy takes an empty line, yim goes to its start, ib is i( (CLACKA-165) (c749cbc)
- **gui:** a mouse selection shows as VISUAL while y would yank it (CLACKA-165) (28e94ae)
- **gui:** a chat's search opens and lays out only what may hold the match (CLACKA-165) (d5318e5)
- **gui:** keys typed into a chat's search never answer its question (CLACKA-165) (a4e1956)
- **gui:** keys waiting for a chat behind a paste no longer hang the window (CLACKA-165) (cfedc6c)
- **gui:** a chat's search lays out a turn too big for its bounds, as it shows (CLACKA-165) (a6933e4)
- **gui:** a chat's y3$ stops at the last line, which a last line break doesn't add to (CLACKA-165) (4eb0dc1)
- **gui:** a chat's failed search or yank stops a macro or binding (CLACKA-165) (06bac2c)
- **gui:** giving up a chat's wait drops its yank or search, and lets Esc through (CLACKA-165) (d40a513)
- **gui:** keys waiting for a chat give up on time, with no key pressed (CLACKA-165) (4f46935)
- **gui:** a chat lights up the matches in view, not a long block's first (CLACKA-165) (ee8706a)
- **gui:** what a chat lit up is looked for again when a block wraps differently (CLACKA-165) (23240ed)
- **gui:** a chat's refused keys stop a macro, and two stale names (CLACKA-165) (8be1db6)

### Speed

- **gui:** a chat keeps the matches it lit up while what's drawn doesn't change (CLACKA-165) (7320b80)

## 2026.10.84 (2026-10-26)

### Features

- **gui:** one last f, t, F or T for the whole window (CLACKA-166) (6a04d59)
- **gui:** a terminal's yanks go into the registers (CLACKA-166) (596b9dc)
- **term:** a paste not bracketed drops the newline that ends it (CLACKA-166) (1bec2fe)

### Fixes

- **gui:** Ctrl+Shift+C copies a terminal's text as shown, by characters (CLACKA-166) (a42c940)
- **gui:** a terminal's yank into "_, or of nothing, is neither lit up nor said (CLACKA-166) (d14d08f)
- **gui:** a register or count waits with a mouse selection for y (CLACKA-166) (5992488)
- **term:** a paste not bracketed drops every line break that ends it (CLACKA-166) (624df06)
- **web:** count only the pasted lines that run, before the last (CLACKA-166) (d74bfad)
- **gui:** a search being typed keeps its keys from a mouse selection (CLACKA-166) (5c04671)
- **gui:** a paste that types nothing sends nothing; a mouse yank clears the bar (CLACKA-166) (79d6dd1)
- **daemon:** a command an agent types as a paste can't end the paste early (CLACKA-166) (eb2f765)

## 2026.10.83 (2026-10-26)

### Fixes

- **gui:** Ctrl+B Ctrl+B in a chat says it's for a terminal (CLACKA-164) (c29ec30)
- **gui:** a terminal whose screen has come is never taken over by a chat (CLACKA-164) (052d03b)

## 2026.10.82 (2026-10-26)

### Features

- **daemon:** show another machine's background tabs through :connect (CLACKA-122) (4edeb7e)
- **daemon:** route background tabs, ports and :keep to another machine (CLACKA-122) (82eab36)
- **web:** list background tabs on the phone, bring them back and dismiss them (CLACKA-122) (ac19aeb)
- list another machine's agent sessions on the start page (CLACKA-163) (1c90930)
- run :bg CMD beside a borrowed pane on its machine, in a background tab here (CLACKA-122) (c5c421c)

### Fixes

- **gui:** forward another machine's background tab ports from that machine (CLACKA-122) (0f1a706)
- **daemon:** ask another daemon for ports once, never back for ever (CLACKA-122) (67fcfbb)
- **daemon:** count the background tabs taken against the panes shown (CLACKA-122) (c1b5ea5)
- **web:** redraw a background tab's dismiss button as its second tap's time runs out (CLACKA-122) (b146f45)
- **daemon:** ask for ports again, and answer listings, when another daemon never will (CLACKA-122) (c33cd48)
- forward a lent background shell's ports from its machine, and harden link tests (CLACKA-122) (dfd9459)
- **daemon:** lend a background shell only to type its command at, and say what a command may be (CLACKA-122) (cb65b41)
- **daemon:** dismiss a lent background shell while its machine can't be reached (CLACKA-122) (549d307)
- **daemon:** bring a lent background shell back there once it's reached, if telling it was lost (CLACKA-122) (b9b34e7)

## 2026.10.81 (2026-10-26)

### Features

- **text:** weigh edits and coarsen one of too many pieces (CLACKA-129) (8e0cb76)
- **text:** undo steps keep what their author said and can change nothing (CLACKA-130) (44279f8)
- **protocol:** undo steps that keep the cursor and selection (CLACKA-130) (93aeb30)
- **daemon:** keep and give back what undo steps keep (CLACKA-130) (b887f4b)
- **gui:** undo puts back Vim's cursor and selection, and steps that change nothing (CLACKA-130) (7ee5212)

### Fixes

- **text:** bound history's work and how far it reaches (CLACKA-129) (d248873)
- **gui:** send an edit of too many pieces coarsened (CLACKA-129) (04c0af8)
- **daemon:** bound edits' rebase and trim buffer history (CLACKA-129) (338ce7a)
- **text:** lower the edit and work limits to a few milliseconds (CLACKA-129) (2833c74)
- **text:** bound catching up, keep no steps for some authors, check before coarsening (CLACKA-130) (635d315)
- **protocol:** send undo steps to an older daemon as it takes them (CLACKA-130) (39902cc)
- **text:** an author keeps as few undo steps as it's told (CLACKA-130) (0000a46)
- **daemon:** check late edits, take long ones, and let relays reattach (CLACKA-130) (4de1101)
- **daemon:** relays have the window attach again, and trims keep fewer texts (CLACKA-130) (fd28e7e)
- **text:** count the text an edit copies at each step it goes past (CLACKA-130) (5f1fd86)
- **daemon:** take long edits from older windows past others' edits (CLACKA-130) (d7d664b)
- **daemon:** don't tell a relaying daemon before 106 to reattach (CLACKA-130) (0f2af8d)
- **text:** cap the work of an edit of any length's own pieces (CLACKA-130) (ca10883)
- **text:** count an edit's own pieces when its rebase runs out of work (CLACKA-130) (5dbe287)

## 2026.10.80 (2026-10-26)

### Features

- add permissioned native access and durable agent activities (35167d4)
- **web:** attach photos and screenshots to agent messages (3d01828)
- **web:** combine composer settings in the model selector (3020530)
- **web:** simplify terminal controls and improve phone readability (43c081d)
- **gui:** let a pane add keys after z to the grammar (CLACKA-127) (ca6c2ac)
- **gui:** put reviews and boards on the shared Vim grammar (CLACKA-127) (6662a79)
- **gui:** put the explorer on the shared Vim grammar (CLACKA-127) (757d030)
- **gui:** sentences, tag blocks and visual Y, as Vim's (CLACKA-127) (d6593f3)
- **gui:** read a chat's keys with the shared Vim grammar (CLACKA-127) (32605d6)

### Fixes

- **web:** keep the composer within the iPhone keyboard viewport (c2abe5b)
- **web:** reduce the composer gap above the home indicator (8a53fdb)
- **web:** distinguish Home Screen insets from keyboard height (19bd3d7)
- **web:** keep the composer inside the drawable iOS viewport (26b2f91)
- **gui:** keep list cursors in bounds, type into a review's search, share ListKeys (CLACKA-127) (5e6f94f)
- **gui:** IME text and pastes reach a list pane's bar (CLACKA-127) (a4fa8cc)
- **gui:** bound all of it/at to one budget; a line read once by sentences (CLACKA-127) (17fcfe5)
- **gui:** a key that does nothing in a list still clears its message (CLACKA-127) (b932061)
- **gui:** Ctrl+Shift with a letter is Ctrl's in a chat again (CLACKA-127) (88f4903)
- **gui:** a chat's count reaches Lua bindings and G; tidy (CLACKA-127) (48dad16)
- **gui:** it/at find nothing when the budget runs out; tags with no end cost once (CLACKA-127) (95d1a70)
- **gui:** a paste in a folder shown as text is the text's; \r in a list's bar (CLACKA-127) (8a912b4)

## 2026.10.79 (2026-10-25)

### Features

- **agents:** continue active turns after daemon upgrades (47423b3)
- **web:** refine mobile agent control with compact sessions and settings (e36643a)
- **chat:** load history incrementally in native and web clients (dfc6313)
- **gui:** suggest command completions as you type (785f6e7)
- **gui:** describe command autocomplete suggestions (7611dd7)
- **gui:** navigate command completions with Ctrl-N and Ctrl-P (b42f11f)
- **gui:** make command names case-insensitive with semantic casing (6e05f99)
- **gui:** show contextual shortcut help with Ctrl+? (855271e)

### Fixes

- **agents:** steer Codex without cancelling active work (dc58159)
- **web:** let large chat snapshots drain before disconnecting (e669f20)

## 2026.10.78 (2026-10-25)

### Fixes

- **agents:** keep browser tools discoverable across permission changes (e9ef2d1)

## 2026.10.77 (2026-10-25)

### Features

- **agents:** integrate Antigravity with native tools and cached quotas (efa2e51)

## 2026.10.76 (2026-10-25)

### Features

- **agents:** refresh cached usage limits between messages (87d1f60)

## 2026.10.75 (2026-10-25)

### Fixes

- **chat:** keep replayed image data out of message bubbles (5a1830e)

## 2026.10.74 (2026-10-25)

This release brings image attachments and full-resolution image viewing to agent
chats, a redesigned composer and searchable model picker with favourites, queued
messages and steering, and a provider usage dashboard. Provider switches remain
pending until the next message is sent.

The interface also gains smooth scrolling across native panes, grouped file-change
and undo controls, compact queue and steering controls, and a larger usage modal
with percentage remaining, provider-coloured allowance bars and reset countdowns.

### Features

- **agents:** paste clipboard images into chat messages (CLACKA-132) (7f9904d)
- **agents:** render retained image thumbnails in chats (CLACKA-132) (cce902e)
- **agents:** refine chat layout and tool summaries (CLACKA-133) (c9821b9)
- **gui:** polish composer icons and inline context gauge (8a2521b)
- **gui:** refine model navigation and expose fast mode (1f7d697)
- **agents:** show image tool results in chat history (CLACKA-137) (8c5f4d6)
- **gui:** share an image modal across chat previews (CLACKA-138) (08a00ed)
- **gui:** load original chat images on demand (CLACKA-139) (1856765)
- **chat:** stage provider handoffs until send (CLACKA-140) (6979eb8)
- **chat:** add queued prompts and steering (e04b28b)
- **chat:** show provider usage limits from the context gauge (9feab77)

## 2026.10.73 (2026-10-23)

### Features

- **gui:** a terminal takes f, t, F and T, and ; and , (CLACKA-127) (10b2495)
- **gui:** + - _ g_ | ge gE, and Enter, Space and Backspace as Vim's (CLACKA-127) (4a5bfb1)
- **gui:** ip and ap take a paragraph as whole lines (CLACKA-127) (33e6a0b)
- **gui:** aw and iw as Vim's current_word takes them, with counts and in visual mode (CLACKA-127) (2c2e1ca)
- **gui:** a count before % goes to the line that far through, as Vim's (CLACKA-127) (79a7bc2)
- **gui:** ; and , after an operator find again, as Vim's (CLACKA-127) (87c8c3b)

### Fixes

- **gui:** zt, zz and zb place the view as Vim's do (CLACKA-127) (02559e4)
- **gui:** zt with a count keeps the column it's in and is a jump (CLACKA-127) (bd4f42f)
- **gui:** pages keep scrolloff in whole lines, and Ctrl+F reaches the last line (CLACKA-127) (1eb5350)
- **gui:** M halves the rows of the lines shown whole (CLACKA-127) (c6562a6)
- **gui:** a counted f or t finds that many, and ; after t goes on (CLACKA-127) (87031ed)
- **gui:** a terminal's counted zt keeps off a wide character's right half (CLACKA-127) (3c34cec)
- **gui:** the view a page or zt placed stays until the cursor leaves its line (CLACKA-127) (674775f)
- **gui:** one way of stepping a character at a time, tabs and all (CLACKA-127) (8ca292d)
- **gui:** the editor's cursor goes onto blanks at a line's end, as Vim's (CLACKA-127) (9acfc34)
- **gui:** ip and ap end at lines of blanks and take a selection on (CLACKA-127) (def3944)
- **gui:** dt) with ) right after the cursor takes the character it's on (CLACKA-127) (8edbf1c)
- **gui:** a terminal's +, -, _, g_ and | wait for history's lines (CLACKA-127) (386fa8a)
- **gui:** d over lines takes them whole as Vim's does, and w stops at empty lines (CLACKA-127) (353236d)
- **gui:** the visual cursor goes past a line's end, and operators leave it where Vim's do (CLACKA-127) (f7caddd)
- **gui:** vip moves the selection's other end only to another line (CLACKA-127) (06c5b33)
- **gui:** w taken by an operator stops at its line's end in the motion (CLACKA-127) (69bf182)
- **gui:** d leaves the cursor at the first non-blank when a motion by characters takes whole lines (CLACKA-127) (9477187)
- **gui:** a line's end is past its last character, however many cells it takes (CLACKA-127) (29b02bf)
- **gui:** on a tab, up and down aim for its last cell, as Vim's cursor does (CLACKA-127) (b44850f)
- **gui:** . after a selection taken to a line's end with $ takes its line break from any column (CLACKA-127) (2619d19)
- **gui:** brackets as Vim's current_block finds them, with counts and the next pair (CLACKA-127) (5174b1b)
- **gui:** copying an object after the cursor leaves it at the object's start (CLACKA-127) (e3232f8)
- **gui:** b and B stop at empty lines, as w does (CLACKA-127) (1ba747c)
- **gui:** w at the text's end goes to its last character, blank or not (CLACKA-127) (4a98020)
- **gui:** past a line's end in every kind of selection, by any motion aiming there, and back with gv (CLACKA-127) (48887b4)
- **gui:** d takes a text object over lines as whole lines where Vim's does (CLACKA-127) (a776a64)
- **gui:** a line of blanks' first non-blank is its last blank, as Vim's beginline goes (CLACKA-127) (7cf28ce)
- **gui:** I on a line of blanks types after them, and selected, at a line's start (CLACKA-127) (e1fab79)
- **gui:** dl short of its count at a line's end takes the last character (CLACKA-127) (8e7a1a2)
- **gui:** a count takes $ to a line further down, and D is d$ (CLACKA-127) (dbdcb3c)
- **gui:** j on the last line and k on the first go nowhere, not even along the line (CLACKA-127) (fac055c)
- **gui:** an object that fails in visual mode aims for where the cursor is (CLACKA-127) (7415ac0)
- **gui:** an object failing on a tab aims for the column Vim's worked out there (CLACKA-127) (24e3a9e)
- **gui:** more paragraphs selected than there are fail, as far as they go (CLACKA-127) (48908fd)
- **gui:** a count of paragraphs short of them goes nowhere, as Vim's (CLACKA-127) (79a862a)
- **gui:** a motion that fails keeps the column wanted where Vim's does (CLACKA-127) (3ed5efb)
- **gui:** an operator with N% onto the cursor's own line takes it (CLACKA-127) (98ba939)
- **gui:** the column the cursor sits in is kept as Vim's w_virtcol is, until it moves (CLACKA-127) (a07db4f)
- **gui:** case changed by lines leaves the cursor at the start of what it took (CLACKA-127) (0a2fe18)
- **gui:** an object up to a line's start is taken as an exclusive motion is (CLACKA-127) (61c3f5d)
- **gui:** d over lines onto an empty line takes that line too (CLACKA-127) (302f8ed)
- **gui:** gv puts an end past a line's end only if it was there (CLACKA-127) (1e246f0)
- **gui:** brackets and quotes selected grow as Vim's current_block and current_quote do (CLACKA-127) (fb69838)
- **gui:** gv puts an end past a line's end where Vim's column is beyond it (CLACKA-127) (debc76c)
- **gui:** d in an empty text deletes nothing and keeps the register (CLACKA-127) (990270f)
- **gui:** a count of words back that starts one at the text's start fails (CLACKA-127) (d8894b9)
- **gui:** e at the text's end goes over its blanks, as w does (CLACKA-127) (b75f8af)
- **gui:** C is c$, and a count of it past the last line fails as D does (CLACKA-127) (c8a8454)
- **gui:** c over nothing types there, as Vim's does without cpo-E (CLACKA-127) (c3ceeaf)
- **gui:** Esc out of visual mode aims for where the cursor is (CLACKA-127) (a7b5d14)
- **gui:** putting characters over lines leaves the cursor at their start (CLACKA-127) (2507cbb)
- **gui:** J puts a space where Vim's do_join does (CLACKA-127) (d613d3a)
- **gui:** brackets with nothing inside fail to be selected, as Vim's do (CLACKA-127) (a034340)
- **gui:** words past Latin-1 are sorted as Vim's character classes have them (CLACKA-127) (6f5d3b9)
- **gui:** paragraphs taken on from a selection keep its kind (CLACKA-127) (719343d)
- **gui:** a word on an empty last line takes its ends in order (CLACKA-127) (ad8c5df)
- **gui:** no range a bug makes panics a slice of the text (CLACKA-127) (87c8727)
- **gui:** gv keeps an end's column as Vim's marks keep it (CLACKA-127) (8a37a27)
- **gui:** a click aims for the column clicked (CLACKA-127) (63143c0)
- **gui:** an edit from elsewhere keeps the column the cursor aims for (CLACKA-127) (e044ffa)
- **gui:** every operator leaves the cursor aiming where it left it (CLACKA-127) (de85803)
- **gui:** a search aims for where the cursor is, found or not (CLACKA-127) (8ade45d)
- **gui:** Up and Down in insert mode go just past a short line's end (CLACKA-127) (7cf8114)
- **gui:** a count of J on the last line puts the cursor at its start (CLACKA-127) (8897f7d)
- **gui:** Latin-1 makes words as Vim's classes have it, from the one table (CLACKA-127) (a6a81c4)
- **gui:** i( and i{ take what Vim's current_block() leaves inside (CLACKA-127) (1ebdaea)
- **gui:** u and . after a count of J cut short act as Vim's (CLACKA-127) (8f28ed2)
- **gui:** an empty region is acted on as any other, as Vim's (CLACKA-127) (3b5faef)
- **gui:** an undo aims for where it leaves the cursor (CLACKA-127) (aa95f94)
- **gui:** an undo step that changes nothing is a step of its own (CLACKA-127) (2584b17)
- **gui:** the last selection is one model, Vim's '< and '> (CLACKA-127) (9ee7011)
- **gui:** \< and \> find words as Vim's classes sort them (CLACKA-127) (572f246)
- **gui:** a count before n, N, * or # searches that many matches on (CLACKA-127) (39dd7fb)
- **gui:** an object or mark that isn't there still resets the aim (CLACKA-127) (878ac56)
- **gui:** . keeps a count of J cut short when it makes it again (CLACKA-127) (f8b92c6)
- **gui:** text taken away is taken from character starts, in one place (CLACKA-127) (bac637b)
- **gui:** Right at a line's end in insert mode keeps the aim (CLACKA-127) (255c93a)
- **gui:** recasing an object puts the cursor at its start (CLACKA-127) (cf696ae)
- **gui:** > and < go to the column a motion set, as Vim's op_shift() (CLACKA-127) (04cd499)
- **gui:** undo is the daemon's alone; selections follow its edits (CLACKA-127) (584e954)
- **gui:** a count of searches can't freeze the window (CLACKA-127) (7d2e22f)
- **gui:** \< and \> don't give up on long lines where words are plain (CLACKA-127) (a67c543)
- **gui:** gv fails when its anchor's line is gone (CLACKA-127) (8870df0)
- **gui:** a mark not set resets the aim, `<` and `>` are marks to go to, `>g_` (CLACKA-127) (c0ae1f2)
- **gui:** lines put with text, and O with an indent, go in above again (CLACKA-127) (bdb7e14)
- **gui:** a line opened below an empty first line leaves the selection on it (CLACKA-127) (9190a1e)
- **gui:** an undo puts back the selection from before what it undoes (CLACKA-127) (4508893)
- **gui:** an undo puts the cursor where the change started, as Vim's (CLACKA-127) (f200142)
- **gui:** an operator that fails is no change for . to make again (CLACKA-127) (46c5bf6)
- **gui:** I and A on a selection by characters or lines are changes . makes again (CLACKA-127) (6a9a22d)
- **gui:** T with its character just before goes nowhere without failing (CLACKA-127) (645002f)
- **gui:** I on a selection undone goes back to its first line's start (CLACKA-127) (c14fba6)
- **gui:** undo goes to the change's start again, and no text is kept to restore by (CLACKA-127) (ccc202a)
- **gui:** an undo or a redo of empty lines put or opened goes to the line after them (CLACKA-127) (8eb12f2)
- **gui:** whether a file's words are the regex crate's is worked out once for its text (CLACKA-127) (5f376a3)
- **gui:** a count of searches goes a match at a time, with no list of them (CLACKA-127) (6db4960)
- **gui:** a case change's undo goes back to where it acted, as the release's did (CLACKA-127) (1d53ba6)
- **gui:** an undo of a line opened above and typed on goes to the line after (CLACKA-127) (dfb3944)
- **gui:** a case change sends only what it changes again (CLACKA-127) (a0620b8)
- **gui:** empty lines go in as the release put them, plain, and p into an empty text can't panic (CLACKA-127) (5b8c0be)
- **gui:** a count of searches goes where that many n go, found round its loop (CLACKA-127) (c6f44c0)
- **gui:** only the window's own undo of its last edit puts back the selection (CLACKA-127) (fa43a5c)
- **gui:** a skin tone goes with its emoji to the word motions (CLACKA-127) (410705a)
- **gui:** a block changed down to a last line with no line break types on it (CLACKA-127) (aafc317)
- **gui:** a terminal's object past a line's text is found from its last character (CLACKA-127) (2718120)
- **gui:** `*` looks for an emoji with its skin tone, as one word (CLACKA-127) (28795d1)
- **gui:** a skin tone goes on what's before it by one bounded rule (CLACKA-127) (52635a8)

### Speed

- **gui:** a kept selection goes through only the changes that can move it (CLACKA-127) (24da59a)
- **gui:** the view following the cursor counts no more rows than its margin (CLACKA-127) (b97dd60)
- **gui:** a word object steps along a line without looking it up each step (CLACKA-127) (fb85b0a)
- **gui:** whether a count of words back runs out is asked only at the text's start (CLACKA-127) (4308acb)
- **gui:** a motion steps along a line without looking its row up each step (CLACKA-127) (de0af48)
- **gui:** a pattern with word edges is compiled for fancy-regex only when a text needs it (CLACKA-127) (97c1780)

## 2026.10.72 (2026-10-23)

### Fixes

- **daemon:** offers to run a command again still open outlast an upgrade (CLACKA-131) (812b8cb)
- **daemon:** another machine's offers to run a command again show through :connect (CLACKA-131) (a33720a)

## 2026.10.71 (2026-10-22)

### Features

- **gui:** one page amount for every pane, as Vim's: half the view, a count setting it, and pages that keep the cursor in view (CLACKA-127) (443328d)
- **gui:** the editor takes H, M and L, as moves and as what an operator takes (CLACKA-127) (03a992a)
- **gui:** the editor takes Ctrl+E and Ctrl+Y, with counts (CLACKA-127) (e50e570)
- **gui:** startofline reaches the paging keys and whole-line deletes, shifts and indents (CLACKA-127) (d3349c5)
- **gui:** a terminal takes zt, zz and zb (CLACKA-127) (030be64)
- **gui:** a terminal's zt, zz and zb take a count (CLACKA-127) (36a4208)
- **gui:** the editor's zt, zz and zb take a count too (CLACKA-127) (adb7890)

### Fixes

- **gui:** a page puts the cursor at the view's top or bottom line (CLACKA-127) (2c4bbe6)
- **gui:** H counts from the first line shown whole (CLACKA-127) (efef5d4)
- **gui:** :d goes to the first non-blank whatever startofline says (CLACKA-127) (6166f20)
- **gui:** a count before Ctrl+D goes a whole view at most (CLACKA-127) (60cf426)
- **gui:** Ctrl+D's count is forgotten when the view's height changes (CLACKA-127) (04bcce4)
- **gui:** H, M and L meet where Vim's do with a big scrolloff (CLACKA-127) (857b09b)
- **gui:** d99L and d99H take as far as the text goes (CLACKA-127) (bf5a20e)
- **gui:** the editor's half pages stop at the text's end and a line's start (CLACKA-127) (dc7d9a7)
- **gui:** y'a leaves the cursor at the mark's line's first non-blank (CLACKA-127) (237b8f0)
- **gui:** the editor's zz puts the line where Vim's does in an even view (CLACKA-127) (01e570c)
- **gui:** a page that can't move leaves a view partway down a line be (CLACKA-127) (4df7111)
- **gui:** the editor's zz puts a wrapped line's middle in the view's (CLACKA-127) (6f00491)

## 2026.10.70 (2026-10-21)

### Features

- **gui:** H, M and L are motions measured against a view the lines report (CLACKA-127) (7d11831)
- **gui:** startofline, off by default as Neovim's, decides where gg, G, H, M and L land (CLACKA-127) (3677e95)
- **gui:** Ctrl and Shift with arrows, Home and End are Vim's keys in editors and terminals (CLACKA-127) (cec8467)

### Fixes

- **gui:** a line of history not fetched yet gets the cursor's column once it comes (CLACKA-127) (65de3cb)
- **gui:** Ctrl+Left and Ctrl+Right are B and W, Ctrl+End the last character, Shift+Up and Down page only in normal mode (CLACKA-127) (4322474)
- **gui:** : and a line number follows startofline, and what startofline covers is said exactly (CLACKA-127) (e980e44)
- **gui:** Esc after a count or a register leaves visual mode, after anything else only forgets the keys (CLACKA-127) (24f417c)
- **gui:** every prompt reads keys one way, Ctrl and Shift with the arrows moving by WORDs (CLACKA-127) (464f186)
- **gui:** a selection's end on a line not fetched yet moves with it, and a reset forgets what waits (CLACKA-127) (8607dcf)
- **gui:** Ctrl+Backspace deletes a word and Alt and a key types it, in every prompt (CLACKA-127) (fcc8f82)
- **gui:** a dead key and Space types what compose makes, and Alt with a named key in a prompt is the key (CLACKA-127) (1f09c2b)
- **gui:** :N keeps the wanted column, each selection end keeps its own waiting place, and Esc after an operator doesn't fail (CLACKA-127) (294edd0)

### Speed

- **gui:** H and L walk no more rows than the view has, whatever the count (CLACKA-127) (64d9103)

## 2026.10.69 (2026-10-21)

### Fixes

- **daemon:** a shell follows the display before each command it runs, not only at its prompt (CLACKA-128) (be3b463)
- **daemon:** bash follows the display at its prompt only, leaving users' DEBUG traps alone (CLACKA-128) (3f88392)

## 2026.10.68 (2026-10-21)

### Fixes

- **gui:** a count before gg, or G as an operator's target, goes to that line (CLACKA-127) (96244b5)

## 2026.10.67 (2026-10-21)

### Fixes

- **daemon:** an editor brought back keeps the directory its file was opened from (CLACKA-126) (b24a7c5)
- **daemon:** a relative kept directory falls back to the file's own, and the docs say so (CLACKA-126) (c140bec)

## 2026.10.66 (2026-10-21)

### Fixes

- **gui:** H, L, Ctrl+D and their kin move a terminal's normal-mode cursor as many lines as they say (CLACKA-125) (f969be0)
- the wheel never types into a program in normal mode, and moves its cursor on the alternate screen (CLACKA-125) (c1314a4)
- the wheel leaves a pane without the focus in its own mode (CLACKA-125) (055b6d9)

## 2026.10.65 (2026-10-21)

### Fixes

- **editor:** :move carries marks with the lines it moves, so gv reselects a moved block (CLACKA-124) (31ce7a0)
- **editor:** only whole lines with text in them are taken for a move, and a move across a selection's end crosses it over (CLACKA-124) (de2bb03)

## 2026.10.64 (2026-10-20)

### Features

- background tabs, kept running out of the tab bar (CLACKA-121) (2b61f17)
- start commands in the background, and see the ports they listen on (CLACKA-121) (a8fbaa2)
- keep a terminal running, by a mark only the user sets (CLACKA-121) (715f4c5)

### Fixes

- **daemon:** the boards' lock waits a moment for a copy a starting process holds, as the workspaces' does (a2c94d5)
- one look for background tabs' ports at a time; the shell's marks and rebinding Ctrl+B b in the docs (6050928)
- kept commands only ever typed into their own shell, and the review's other findings (CLACKA-121) (7bea120)
- **docs:** what keeping a terminal running guards against, and what it doesn't (CLACKA-121) (5ccd770)
- a shell has its terminal to itself before anything's typed, and a pause outlasts an upgrade (CLACKA-121) (660bce8)

## 2026.10.63 (2026-10-20)

### Fixes

- snap found through a link of another name, and the alias test kept from the system's zshrc (bfd6b4f)

## 2026.10.62 (2026-10-20)

### Features

- **daemon:** the display follows the desktop's login (50449cc)

### Fixes

- **daemon:** the display followed is one that's still there, and read more often (3515f4c)

## 2026.10.61 (2026-10-19)

### Features

- **gui:** rendered Markdown in the editor, toggled with its text (9f034ed)

### Fixes

- **gui:** rendered Markdown as a pager, and keys typed into it kept as the editor's (d6376d7)

## 2026.10.60 (2026-10-19)

### Features

- **daemon,protocol,gui:** machines passed on through the daemons connected to them (ad8283b)

## 2026.10.59 (2026-10-19)

### Features

- **daemon,protocol,gui:** a pane of this machine's in a workspace of a machine that can't reach it (9001ed9)

## 2026.10.58 (2026-10-18)

### Features

- **daemon,protocol,gui:** a pane on another machine in your own workspace, and new workspaces there (b92b62c)

## 2026.10.57 (2026-10-18)

### Features

- **daemon,protocol,gui:** everything in another machine's workspaces works through the daemon, editors to port forwards (68e2db4)

## 2026.10.56 (2026-10-18)

### Features

- **daemon,protocol,gui:** :connect brings another machine's workspaces in, its terminals and chats working through the daemon (7411cd0)

## 2026.10.55 (2026-10-18)

### Features

- **daemon,protocol,gui:** daemons know which machine they are, and connect to each other (12f301a)

## 2026.10.54 (2026-10-16)

### Features

- **daemon,term:** offer a restored command only from the shell integration's own mark (39670b1)

## 2026.10.53 (2026-10-16)

### Features

- **daemon,gui:** workspaces, tabs and panes come back after a restart (4b37b19)

## 2026.10.52 (2026-10-16)

### Features

- **daemon,gui:** changes not written outlive a crash or a stop, and :recover shows them (a1bbebd)

## 2026.10.51 (2026-10-15)

### Features

- **gui,daemon:** :e alone opens the explorer beside a blank file, which :w NAME names (c20d5d4)

## 2026.10.50 (2026-10-15)

### Fixes

- **daemon:** gone servers and agents refused at once, and waits that survive clear (1452afe)

## 2026.10.49 (2026-10-15)

### Features

- **gui,web:** counts for config bindings and jumps, desc and groups in the panel of keys, failed marks on the phone (a78a5c5)

## 2026.10.48 (2026-10-15)

### Features

- **gui:** block visual mode, Ctrl+V, in editors and terminals (3e5858a)

## 2026.10.47 (2026-10-15)

### Features

- **gui:** failed commands marked, a scrollback pill, and tabs named after their folders (d10749a)

## 2026.10.46 (2026-10-15)

### Features

- **gui:** completion under the word, coloured previews of unopened files, and a first chat without a pause (df93ef9)

## 2026.10.45 (2026-10-15)

### Features

- **gui:** a panel of the keys a prefix takes, prompts that leave one thing focused, and the :w plan asking in place (f1c804c)

## 2026.10.44 (2026-10-15)

### Features

- **gui:** amber kept for focus and action, a faint end of file, an empty chat that says where, and Copy on hover (2c3506a)

## 2026.10.43 (2026-10-15)

### Features

- **gui:** errors that say "did you mean", and a finder that colours what it shows (f1f049d)

## 2026.10.42 (2026-10-15)

### Features

- **gui:** chat tables, coloured code, one left edge, a solid cursor, and faster typing (e587466)

## 2026.10.41 (2026-10-15)

### Features

- **gui:** lessons that read like the chat, explorer keys, and selections that end at the text (ac43cd8)

## 2026.10.40 (2026-10-15)

### Features

- **gui:** a real command line, counts in terminal normal mode, and a word for Ctrl+V (698d112)

## 2026.10.39 (2026-10-15)

### Fixes

- **gui:** answer a chat's question from normal mode, and polish what's hard to see (72667a1)

## 2026.10.38 (2026-10-15)

### Speed

- **remote:** pace forwarded ports as background traffic, so a download never fills a slow link's queue ahead of keys (f61fe7a)

## 2026.10.37 (2026-10-15)

### Features

- **gui:** crowded bars scroll, and messages keep off the tabs (7d3f0e9)

## 2026.10.36 (2026-10-15)

### Features

- **gui:** look at the real window headlessly, from a script, with screenshots and timings (210d4cf)

### Fixes

- **daemon:** wait for a gone peer's last messages by the parser's progress (7079e56)
- open every tutor lesson, and say a chat waits for you while it asks (0b53366)

## 2026.10.35 (2026-10-15)

### Fixes

- **daemon:** read a language server or agent whose input broke until it exits (b9cdb2d)

## 2026.10.34 (2026-10-15)

### Speed

- **daemon:** let what agents and language servers flood in give way to keys (5d9d7c4)

## 2026.10.33 (2026-10-15)

### Features

- **gui:** take the launcher's startup token, so the window takes focus and the spinner ends (73b945c)

## 2026.10.32 (2026-10-15)

### Speed

- **daemon:** pick the best completion items without reading or sorting them all (b892de8)

## 2026.10.31 (2026-10-15)

### Speed

- **daemon:** parse and free big agent and language-server messages off the event loop (d9edded)

## 2026.10.30 (2026-10-15)

### Features

- **remote:** :PortForward forwards a port from the window's machine to the daemon's, over the window's QUIC connection (c953783)

## 2026.10.29 (2026-10-15)

### Fixes

- **editor:** > and < are refused in a folder's listing, and a double click from visual mode keeps the last selection for gv (5ca4bbe)

## 2026.10.28 (2026-10-14)

### Features

- **editor:** . repeats changes made in visual mode, and gv selects the last selection again (b08a32b)

## 2026.10.27 (2026-10-14)

### Features

- **explorer:** a .. line tops every folder listing, going up on Enter and naming nothing (df3d046)

## 2026.10.26 (2026-10-14)

### Features

- **editor:** drag the mouse to select, by words after a double click and lines after a triple (11261e9)

## 2026.10.25 (2026-10-14)

### Speed

- **daemon:** let a flood give way to keys and echoes in other terminals (d1dc1cf)

## 2026.10.24 (2026-10-14)

### Features

- **explorer:** show a .. line at the top of the tree that goes up to the parent folder (52568ef)

## 2026.10.23 (2026-10-14)

### Features

- **chat:** show how full a chat's context is and its account's limits, and mark chats that are working, asking or unseen across workspaces (a015b33)

## 2026.10.22 (2026-10-14)

### Features

- **editor:** draw language servers' inlay hints between the code, never as part of it (d06a81b)

## 2026.10.21 (2026-10-14)

### Fixes

- **chat:** say what the agent is doing above the box, always in view, with pulsing dots, and mark its tab (88dcb6b)

## 2026.10.20 (2026-10-14)

### Features

- **editor:** light the other uses of the name the cursor rests on, format a selection, and say why a format failed (7838192)

## 2026.10.19 (2026-10-14)

### Features

- **editor:** words as each language reads them, so names such as margin-top complete, move and search as one word (2a4e028)

## 2026.10.18 (2026-10-14)

### Features

- **editor:** list a file's symbols and find the project's in the finder, and check a rename first (68cf823)

## 2026.10.17 (2026-10-14)

### Fixes

- **daemon:** stop gracefully on SIGTERM, SIGINT and SIGHUP, and hold a signal that comes during an upgrade for the next build (ef7d2e3)

## 2026.10.16 (2026-10-14)

### Features

- **editor:** colour the code in K's panel, underline what it's about, and cancel questions asked again (7761e3e)

### Fixes

- **daemon:** run agents, language servers, the browser and git in process groups of their own, so stopping one ends what it started; read agents' stderr a budget at a time (90f917d)

## 2026.10.15 (2026-10-14)

### Features

- **web:** terminals on the phone, at their own size, typed into, and fitted on request (2739121)

## 2026.10.14 (2026-10-14)

### Fixes

- **lsp:** shut servers down before exit, stop them with the daemon, keep their last words, and watch files for them (ec16dbd)

## 2026.10.13 (2026-10-14)

### Features

- **editor:** re-indent a line once else or end is typed first on it, and find a text-object piece once per inside (3d0dd33)

## 2026.10.12 (2026-10-14)

### Features

- **window:** one mode for the whole window, shared by every pane, tab and workspace (bc6ca9d)

## 2026.10.11 (2026-10-14)

### Features

- **protocol:** windows and daemons a release or so apart still talk (084e278)

## 2026.10.10 (2026-10-13)

### Features

- **agents:** :Agent opens a start page to start a chat or go on with one (353cd31)

## 2026.10.9 (2026-10-13)

### Features

- **editor:** editors open folders, as oil.nvim's listings, to browse and edit (c322f23)

### Fixes

- **agents:** say when an agent is slow to open a chat's session, with Retry and Stop (802c6f6)

## 2026.10.8 (2026-10-13)

### Fixes

- **text:** refuse edits whose pieces add up past any text's length (ddf8c8d)
- **protocol:** refuse layouts nested too deeply to read (3bd8de7)
- **daemon:** numbers from a window at the end of their range no longer overflow (9f09174)
- **daemon:** refuse splits deeper than a window can read (fed79a7)
- **remote:** the loss log says packets found lost, and starts again on a new path (c11b852)

## 2026.10.7 (2026-10-13)

### Features

- **review:** a chat's review takes in its subagents' changes, open or closed (c3ebfbe)
- phones control clackatoo through a web app the daemon serves; protocol 69 (7e0efef)

### Fixes

- **review:** which chat holds a closed subagent's card is known again after an upgrade; protocol 68 (0edadfa)
- **web:** a connection can't stall or swell the daemon, and Tailscale is trusted only through a socket of the user's own (acceebe)
- **web:** password tries are limited daemon-wide and lock after fifty wrong, and the socket is made where only the user can reach it (b19bbcd)

## 2026.10.6 (2026-10-13)

### Features

- **editor:** motions and text objects work on lines of any length (7f923ce)
- **agents:** agents drive a browser of clackatoo's, and you watch the page in a pane (1c19807)
- **gui:** the font and its size as options, set in config and live with :set (0cf4523)

### Fixes

- **git:** never run a repository's own filter drivers or hooks (c5db812)
- **git:** never fetch, find a stray git directory, or run git that can't be made safe (08fc21c)
- **explorer:** the check that git honours its environment ignores an inherited GIT_CONFIG, as git() does (a34c492)
- **daemon:** an agent's last change is its own, a folder made again is watched again, and a stopping daemon's QUIC closes reach their clients (d4c5453)
- **daemon:** a stop waits only for closes still to be sent, a path check isn't taken for the close, and a folder gone before it's watched is listed again (8926311)
- **explorer:** a move between file systems deletes its source through the directories it copied, never by path (352130a)
- **daemon:** an upgrade waits for file operations under way, so no copy or move is cut short (1ca8fac)
- **explorer:** a move between file systems never empties a mount point, and tells a file given its old time back (b5dae13)
- **daemon:** a file operation that panics is still answered, and upgrades still go ahead (d7a61df)
- **editor:** a laid out line drops what a cell can't hold, as a terminal's row does (1f00db3)
- **browser:** no files, downloads off in every context, a browser on the wrong profile killed unasked, and no page can take the daemon down (bda42dd)
- **browser:** a snap starts only when $HOME is the home the system gives it, and the tests that start the installed Chromium are opt-in (88cbc32)

### Speed

- **motion:** a walk finds where a line's text ends once, not at every step (63b4dd7)

## 2026.10.5 (2026-10-13)

### Features

- **remote:** a window meeting a newer daemon updates clackatoo with Enter, and opens again connected where it was (6cefcbd)
- **chat:** the time between turns sent far apart, Copy under each answer, and drag-selecting past the edge scrolls (c06d0e7)

### Fixes

- **remote:** updating for a newer daemon reopens only once a build is put in place, ignores held keys, and runs one update at a time (3e8e7f4)
- **remote:** a window whose program an earlier update replaced opens again as it, rather than saying nothing is newer (ea7c529)
- **chat:** losing the focus ends a drag, the files line fits after Copy, the time zone is kept, and no time over a move to another agent (424dac8)

## 2026.10.4 (2026-10-13)

### Features

- subagents for every agent: background chats as a card, fan-out, profiles (19e87b6)
- **explorer:** edit folders as text, oil.nvim's way, and :w to make the changes (6ea0c39)
- **explorer:** linked worktrees' excludes, and git status for repositories inside another (933dcc8)

### Fixes

- **agents:** subagents never do more than the chat that started them, and nothing is closed that anyone still needs (e57a7bf)
- **explorer:** the editable listing's review: planning always ends, steps expect what was listed, git's fsmonitor and diff helpers are off (b5a6d2b)

## 2026.10.3 (2026-10-13)

### Features

- connect to a machine from a picker: the launcher's Connect to…, its recent hosts, and :connect (c4ee555)

### Fixes

- **editor:** a line is plain only if its last character is too, and plain again once it is (b06905c)
- **release:** scripts/deploy builds only the tag it waited for, never a HEAD moved meanwhile (4247fa3)

### Speed

- **editor:** keep laid-out lines across edits, laying out only from the change (1b21c1b)

## 2026.10.2 (2026-10-13)

### Features

- review agents' changes hunk by hunk: gutter colour, review panes, keep and reject, line comments, blame (9b24b75)
- one model menu across agents: a chat moves from Claude Code to Codex and back (4c8732d)

## 2026.10.1 (2026-10-13)

### Features

- agents message, start, read and wait for each other's chats, and share boards (3efd5a7)
- :Tutor lessons that teach clackatoo, and what's new after an upgrade (d1590ca)
- **cli:** desktop install puts clackatoo in the app launcher, and update keeps it current (15b1680)
- predictive local echo in terminals, as mosh does it, over slow links (a652a2c)
- claudetask option takes Claude Code's Task tool away, and agents are told when to use start_chat (040eab2)
- remote diagnostics: timestamped logs with every close's reason, ping --soak, and a network-impairment harness (ccd83ff)
- remote windows reconnect by themselves, keeping their panes (2c8d623)
- **tutor:** the remote lesson and what's new tell of reconnecting, and edits kept across drops (70f4806)

### Fixes

- remote sessions ride out outages, lossy links and ssh dying, and hear when the daemon goes (8921708)
- what an editor types while a remote connection is down is made once it's back (2f18731)
- keys for terminals that can't reach the daemon in time are turned down, not sent late (4541db1)
- a remote connection that drops soon after it's made counts as a failed try (c2417e9)
- the daemon lets go of remote clients that vanish or fall behind, and sends twice only to checked addresses (8f63410)
- a window's log is moved aside as soon as it passes 8 MB, not only at startup (38ca4d4)
- edits kept across a reconnect come back exactly as live, or are kept, never garbled (6c03159)

## 2026.10.0 (2026-10-13)

### Features

- **term:** terminal emulation core with our own grid (6435df7)
- **protocol:** wire messages, screen snapshots and framing (745a05b)
- **daemon:** own terminals on PTYs and serve clients over a Unix socket (2884296)
- **cli:** the clackatoo command (5ea53a2)
- **bench:** emulator throughput and end-to-end benchmarks (70e92f5)
- **term:** our own escape-sequence parser, replacing vte (0be0ef6)
- **bench:** daemon CPU per MiB, and measuring another binary (78ab661)
- **bench:** CPU per MiB of a bare PTY reader, the floor (2b35a19)
- **bench:** scrollback memory for typical lines too (7e8e61f)
- **term:** resize, rewrapping the primary screen (f0b31cb)
- resize terminals over the protocol (a77548e)
- **daemon:** compact scrollback once a terminal's output pauses (892f61d)
- **term:** track which screen lines changed (3b9af58)
- **term:** rebuild rows from text, and record input modes (75632ae)
- push terminal views to attached clients (protocol v3) (56980b7)
- **gui:** a window that mirrors a terminal (de87b25)
- **gui:** the cockatoo icon, and an app ID for desktops to find it by (0b6035e)
- **gui:** type into the window (bc193e0)
- **term:** number history lines, and read any range of them (53414be)
- normal mode, scrollback, paste and drawn box characters (protocol v4) (93d7474)
- a normal-mode cursor with Vim motions, and program cursor shapes (protocol v5) (e75f92e)
- select, copy and search in normal mode (protocol v6) (5ee5b49)
- replace a daemon from an older build, and clackatoo stop (a59fd41)
- use the daemon on another machine through ssh (--remote) (7a3f1b9)
- clackatoo ping, to time requests and key echoes, locally or remotely (e071ae2)
- ask for ssh passwords in the window, and show it while connecting (b82b675)
- client.toml and clackatoo config, with a renderer setting for OpenGL (acfe295)
- workspaces, tabs and split panes, kept by the daemon, with a : command line (87b16dd)
- Ctrl+; switches to normal mode (450de6a)
- Ctrl+hjkl move between panes, :N between tabs, and normal mode carries over (862d228)
- the window draws its own frame: a top bar with the workspaces and window buttons, and a status line with the tabs, mode and command line (b503fb0)
- a modern frame: panes on rounded cards, the desktop's font and buttons, a palette in the middle, and rounded window corners (9e2071c)
- a gradient backdrop, glass names and buttons, and neutral grey cards (a292812)
- a quieter frame, after Tern: near-black navy, soft picked names, bare icons, faint edges and a glow on the focused card (15a3a8f)
- right-click menus to rename and close workspaces and tabs, named tabs, + buttons, and the backdrop bluest at the top right (4d78ad9)
- remote clients talk QUIC, carried inside the ssh connection (aa1d2ea)
- over QUIC, each terminal's view updates come on a stream of their own (1a8ece1)
- remote connections move onto UDP when it gets through, and outlive ssh (202daf7)
- the window says when a remote daemon is out of contact, and UDP is tried with probes instead of sending everything both ways (4072d89)
- **term:** snapshot a terminal's whole state, and restore it (c98d996)
- upgrade the daemon in place, keeping its terminals running (protocol 11) (e79f191)
- **term:** record the mouse reporting and focus modes programs ask for, and how to encode their events (protocol 12) (9d56be6)
- the mouse selects text, and goes to programs that ask for it (0ccff4f)
- resize panes by dragging the gaps between them, or with Alt and hjkl (protocol 13) (a80b5f5)
- **term:** shell blocks from OSC 133 marks, and the working directory from OSC 7 (83a279a)
- ask the daemon for the block at, before or after a line (protocol 14) (3768ed9)
- **gui:** y takes motions and text objects, ib and ab are shell blocks, [[ and ]] jump between them (605c663)
- **daemon:** upgrading in place keeps each terminal's shell blocks (handover version 2) (4a53803)
- **daemon:** bash started as the user's shell marks its commands too (a2e27fb)
- **gui:** text copied to the clipboard is highlighted for a moment (40ede4d)
- **gui:** a flatter look: panes side by side with lines between, the mode named at the bottom left (f1dc4fe)
- **gui:** workspaces named with a number don't show how many tabs they have (34dbe47)
- **gui:** Ctrl+B commands for tabs, panes and workspaces, and jumping back and forth with Ctrl+O and Ctrl+I (800bbda)
- **gui:** joined emoji, keycaps and accents are shaped, so the font's own glyph is drawn (528894a)
- **gui:** typing through an input method, with the text being composed drawn at the cursor (53b7bf7)
- **daemon:** chats with agents such as Claude Code, as terminals the daemon writes, over ACP (e5a0f00)
- **gui:** :Agent and Ctrl+B a open a chat with an agent (6c53a70)
- chats drawn as a conversation, with a box to type in, not written into a terminal (3c2029e)
- a chat's settings in its box, starting in Auto mode (5488b2b)
- **gui:** the pointer is a hand over what a chat's clicks do something on (e165d4c)
- **gui:** models picked by family, with their versions behind a button, and effort on a slider (1da8e5d)
- commands and changes to files on cards in a chat (33a2207)
- line numbers on a chat's change cards (212f6b7)
- the window's config in Luau, with key bindings, keypress handlers and panes (d5d21fe)
- **text:** edits, reconciling concurrent ones, and undo per author (bf32003)
- edit files in the window, with buffers kept by the daemon (b65ddee)
- colour files by tree-sitter grammars loaded as WebAssembly, and install languages (35b885d)
- line numbers in editors, and options set by config or :set (87a90b5)
- editor options for tabs, indenting, the view and search case (41e072a)
- language servers in the daemon, and their diagnostics in editors (bdc0ba4)
- diagnostics written after lines, numbered in colour, and ]d and [d (ef53285)
- :e shows a file in place of the one in the pane, as Vim's does (0723ac7)
- go to definition, declaration, type and implementation (0ec84c0)
- offer to install a file's language and its language server (612d624)
- **term:** resizing rewraps a line that started in scrollback whole (8e0e924)
- a jump list across files: Ctrl+O back from gd, Ctrl+I forward (1c01b77)
- **gui:** flags and skin tones the grid splits across cells are drawn as one emoji (05229c7)
- **gui:** an ime option, keys and commits of one keypress typed once, and composing in the bar (a3f1d7f)
- hover in a panel by the cursor, and rename (08e2030)
- the finder: a project's files, grep, buffers and places (8888298)
- grr lists where what's under the cursor is used (b67e079)
- <Space>ds and :Diagnostics list what's wrong in the file in the finder (52399f5)
- :Format, and formatonsave, formatting a file with its language server (b913047)
- %, { and }, and * and #, in editors and terminals' normal mode (12d6fb6)
- git signs beside an editor's lines, with hunks to go to, show, reset and stage (96abe6c)
- completion in insert mode, and a call's signature over the cursor (3d27c79)
- keys mapped to keys from the config, and a binding's first keys typed when the rest don't come (511a128)
- <Space>ds lists what's wrong in the whole project, files not open too (100925c)
- code actions, with gra, in a menu by the cursor (6cf2540)
- af, if, ac, ic, aa and ia, and ]f, [f, ]C and [C, from the syntax tree (dc74dbd)
- links in terminals, opened with Ctrl+click or gx (c7fff6e)
- Vim registers, macros and marks in editors (a89c48d)
- soft wrap in editors, with linebreak, breakindent and showbreak, and gj and gk by row (f39bfb7)
- macros record and replay through the desk (f798608)
- :s with ranges, flags and a live preview, :g and :v, :m :t :d :y :normal, ~ g~ gu gU g? case changes, and :N to a line (9316dcd)
- indenting by the syntax tree: Enter, o and O, closing brackets, and = (9257001)
- snippets in completion: Tab and Shift+Tab between places, typing over placeholders, mirrors, choices and variables (05c5563)
- OSC 52, so programs in terminals can use the clipboard (cf83385)
- shell integration for zsh (597c535)
- file explorer panes, with git marks, live updates and file operations (8b83bba)
- agent edits land in the daemon's buffers, as the agent's own, never mixed into unsaved edits (83003dd)
- agents by name: Codex and Gemini beside Claude Code, installed by clackatoo (667cb52)
- clackatoo as an MCP server for agents (c3e26e2)
- undo an agent's turn, keeping your edits, and redo it (bf086ba)
- buffers follow their files on disk: agents' changes as the agent's, the rest as Vim's autoread (bbdd9b7)
- chat folds each turn's work under "Worked for", and its text can be selected and copied (eaa80f1)
- versions, signed releases and clackatoo update, with a notice in the window (ea6afbd)
- **update:** builds trust the release key, B60AA3EC05C4D6F1 (8b35fa2)

### Fixes

- keep lazy scrollback under its cap after a resize, and tidy up on close (f9b2a9c)
- survive GPU and daemon trouble when opening a window (d7371e3)
- draw with the GPU that drives the screen, not the fastest one (0f1ef4b)
- draw the window in an 8-bit format, not a floating-point one (e8ce091)
- the OpenGL fallback draws on Wayland, and WGPU_BACKEND chooses the API (59a3c18)
- switching workspace keeps normal mode and each pane's state, with the window's workspace logic in a tested Desk (b495237)
- greet a remote daemon before asking it to carry QUIC, so an older one can still say its version (2bf587d)
- check the next build accepts the daemon's own arguments before upgrading, and restore history without a memory peak (6f24a0c)
- hand back the memory history held once a program clears it (b1bfc13)
- modifier keys on their own don't count as the next key, so Ctrl+Shift+C copies a mouse selection (6b3d1bb)
- **term:** copying keeps blanks that more text on the line follows (884a59a)
- **gui:** the bottom bar's corner follows a rounded window's, and an empty tab counts no panes (63ced21)
- **gui:** Ctrl+; and its kin go to normal mode from anywhere: a visual selection, a search or the command line (264042e)
- **gui:** a click cancels Ctrl+B, taking the pane numbers with it (ce97fff)
- **daemon:** new panes start where the program in front is, as a nested shell, not only the pane's own shell (e9fe4b8)
- **daemon:** a chat says when its agent stops while it's idle (a46c707)
- **gui:** an empty chat's hint is laid out once, not every frame (eea0ef2)
- **gui:** a chat falls back to the terminal's font and emoji for what the interface font hasn't got (7eb45a5)
- **gui:** a menu over a card lights up the choice under the mouse (3190e3d)
- settings in client/startup.toml, and nothing stale after a cancel or reload (5929a2a)
- **gui:** the input method's late text is dropped once it's off, and every keypress sent twice pairs up (048420a)
- **gui:** flags pair from the left whether or not they join, across wrapped rows too (321eb72)
- **syntax:** an inner capture keeps its colour when a highlight's range cuts it and the capture it's in to the same text (195960e)
- files with CRLF line ends are edited without ^M and written with CRLF again (4b2e991)
- **update:** a release's signature must name the release, or it isn't installed (624f755)

### Speed

- **term:** print text in runs, index big palettes, store graphemes inline (32cadff)
- build releases with fat LTO and one codegen unit (e6c02b0)
- **term:** pass ASCII runs as bytes, decode known-valid UTF-8 directly (b2d42f3)
- **term:** parse ordinary CSI sequences in one pass (1354c59)
- **term:** allocate the alternate screen on first use (ecbe4bc)
- **term:** keep grapheme entries plain data (b123ed1)
- **term:** look BMP character widths up in a 16 KiB table (3cfd645)
- **term:** validate UTF-8 text with simdutf8 (619f3df)
- **term:** decode text through str, cover emoji in the width table (45437d6)
- **term:** store scrollback as compact text records (7cbfb4f)
- **term:** compact scrollback lazily, once output pauses (3862180)
- measure the window, and open and draw it faster (5f7f629)
- **term:** screen rows allocate their cells on first write (64e99ce)
