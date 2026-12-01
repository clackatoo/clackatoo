# Codex adapter patch

The dependency is the locked upstream `@agentclientprotocol/codex-acp@2.12.1`,
which bundles Codex 0.172.0. Upstream now has the host-owned idle steering
contract (`_meta.steering.idleBehavior: "promptRequired"`,
[PR #593](https://github.com/agentclientprotocol/codex-acp/pull/593)) that
clackatoo backported to 2.2.2, so nothing of steering is patched any more.

What's left is managed MCP. Unless a chat may use the provider's own MCP
servers (`_meta.clackatoo.nativeMcp` on its session request, or
`CLACKATOO_NATIVE_MCP` for the process), `src/agents/codex_patch.rs` edits
upstream's own `createSessionConfig` so a session's config disables every MCP
server Codex's config layers define, and its app connectors, and enables only
the servers clackatoo hands it. Each of the four places calling it passes the
chat's choice through, and the version the adapter reports becomes
`2.12.1+clackatoo.1`, which the daemon checks before trusting it to keep the
provider's servers out, to steer, and to fork at a message.

`codex_patch.rs` checks the exact upstream bundle's SHA-256, leaves it intact,
and atomically installs a neighbouring `clackatoo.js` entry point; each edit
must match exactly as often as expected, or nothing is published. Installation
work happens on the existing installer worker.

`session-config.js` is upstream's `createSessionConfig`, verbatim (Apache-2.0).
The Rust test `managed_mcp_patch_contract` makes the same edits to it and runs
`node managed-mcp-test.mjs` on the result, against fakes of what it calls,
without calling a model. The ignored `prepare_the_pinned_adapter` test
verifies and prepares an installed bundle named by
`CLACKATOO_CODEX_BACKPORT_DIR`.

When bumping the pin: fetch the new bundle, check each edit still matches and
still means the same, refresh `session-config.js`, the SHA-256 and the
lockfile, and re-verify steering, forking at a message, and the mode ids the
daemon compares (`chat/modes.rs`). Do not loosen the hash check to accommodate
a different bundle.
