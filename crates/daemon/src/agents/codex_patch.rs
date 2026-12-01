//! What clackatoo changes in the Codex adapter it pins, codex-acp 2.12.1.
//!
//! Upstream does all clackatoo needs of steering itself (codex-acp#593's
//! `promptRequired`, which 2.2.2 lacked and was patched for). What's left
//! is the managed MCP servers: unless the chat may use the provider's own
//! (`_meta.clackatoo.nativeMcp`, or `CLACKATOO_NATIVE_MCP` for the process),
//! a session's config disables every MCP server Codex's config layers
//! define, and its app connectors, and enables only those clackatoo hands
//! it. The edits are made inside upstream's own `createSessionConfig`, and
//! each place calling it passes the chat's choice through; the version the
//! adapter reports says it's patched, which the daemon checks.
//!
//! The bundle npm installed is kept intact, checked against its SHA-256,
//! and the patched one written beside it, atomically; each edit must match
//! exactly as often as expected, or nothing is published. This runs on the
//! install worker, never the daemon's event loop.

use std::fmt::Write as _;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub(super) const VERSION: &str = "2.12.1+clackatoo.1";
const ORIGINAL_SHA256: &str = "df41d2b8fc9d1247c035adcaf73d639c610b579ed84dbe5e6e98f51cc2940827";
const DIST: &str = "codex-acp/node_modules/@agentclientprotocol/codex-acp/dist";

/// Where a chat's choice of the provider's own MCP servers is passed.
const NATIVE_MCP: &str = "request._meta?.clackatoo?.nativeMcp";

pub(super) fn program(dir: &Path) -> PathBuf {
    dir.join(DIST).join("clackatoo.js")
}

/// The bundle npm installed, which the patched one is made from.
pub(super) fn original(dir: &Path) -> PathBuf {
    dir.join(DIST).join("index.js")
}

/// What [`install`] writes: the prepared program, and where it's staged.
pub(super) fn outputs(dir: &Path) -> [PathBuf; 2] {
    let program = program(dir);
    let staged = program.with_extension("js.new");
    [program, staged]
}

pub(super) fn install(dir: &Path) -> io::Result<()> {
    let original = fs::read_to_string(original(dir))?;
    let digest = ring::digest::digest(&ring::digest::SHA256, original.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest.as_ref() {
        write!(hex, "{byte:02x}").expect("writing to a String");
    }
    if hex != ORIGINAL_SHA256 {
        return Err(io::Error::other(
            "Codex adapter bundle differs from the one clackatoo's patch was made for",
        ));
    }
    let prepared = patch(&original)?;
    let [destination, staged] = outputs(dir);
    fs::write(&staged, prepared)?;
    fs::set_permissions(&staged, fs::Permissions::from_mode(0o755))?;
    fs::rename(staged, destination)
}

/// Makes each of `edits`, `(from, to, times)`, in `source`, where `from`
/// is found exactly `times` times; or fails, saying `what` changed.
fn edit(source: &str, edits: &[(&str, String, usize)], what: &str) -> io::Result<String> {
    let mut source = source.to_owned();
    for (from, to, times) in edits {
        if source.matches(from).count() != *times {
            return Err(io::Error::other(format!("Codex adapter's {what} changed")));
        }
        source = source.replace(from, to);
    }
    Ok(source)
}

/// The edits to `createSessionConfig` itself, in `source`, which may be
/// the bundle or the method alone (see `managed-mcp-test.mjs`).
fn patch_session_config(source: &str) -> io::Result<String> {
    let edits = [
        (
            "  async createSessionConfig(projectPath, additionalDirectories, mcpServers) {",
            "  async createSessionConfig(projectPath, additionalDirectories, mcpServers, \
             allowNativeMcp = process.env[\"CLACKATOO_NATIVE_MCP\"] !== \"off\") {"
                .to_owned(),
            1,
        ),
        (
            "    const { effectiveConfig, permissionProfileMetadata } = await this.readWorkspaceConfig(projectPath, additionalDirectories);\n",
            "    const { effectiveConfig, permissionProfileMetadata } = await this.readWorkspaceConfig(projectPath, additionalDirectories);\n\
             \x20   // clackatoo: without the provider's own MCP servers, every one its\n\
             \x20   // config defines is disabled, and its app connectors, so only the\n\
             \x20   // host's run.\n\
             \x20   const managedOnly = allowNativeMcp === false;\n\
             \x20   const disabled = managedOnly ? Object.fromEntries([...this.getConfigMcpServerNames(effectiveConfig, overrides[\"mcp_servers\"])].map((name) => [name, { enabled: false }])) : {};\n\
             \x20   if (managedOnly) {\n\
             \x20     const own = configWithWorkspaceRoots[\"mcp_servers\"];\n\
             \x20     configWithWorkspaceRoots[\"mcp_servers\"] = { ...isJsonObject4(own) ? own : {}, ...disabled };\n\
             \x20     const features = configWithWorkspaceRoots[\"features\"];\n\
             \x20     if (isJsonObject4(features)) configWithWorkspaceRoots[\"features\"] = { ...features, apps: false };\n\
             \x20     else configWithWorkspaceRoots[\"features.apps\"] = false;\n\
             \x20   }\n"
                .to_owned(),
            1,
        ),
        (
            "    if (shouldDeduplicateMcpConflicts()) {",
            "    if (!managedOnly && shouldDeduplicateMcpConflicts()) {".to_owned(),
            1,
        ),
        (
            "          ...Object.fromEntries(configured.map(({ name, config: config2 }) => [name, config2]))",
            "          ...disabled,\n\
             \x20         ...Object.fromEntries(configured.map(({ name, config: config2 }) => [name, managedOnly ? { ...config2, enabled: true } : config2]))"
                .to_owned(),
            1,
        ),
    ];
    edit(source, &edits, "session configuration")
}

fn patch(source: &str) -> io::Result<String> {
    let source = patch_session_config(source)?;
    let calls = [
        (
            "this.createSessionConfig(request.cwd, additionalDirectories, request.mcpServers ?? [])",
            format!(
                "this.createSessionConfig(request.cwd, additionalDirectories, request.mcpServers ?? [], {NATIVE_MCP})"
            ),
            3,
        ),
        (
            "this.createSessionConfig(cwd, directories, mcpServers)",
            format!("this.createSessionConfig(cwd, directories, mcpServers, {NATIVE_MCP})"),
            1,
        ),
    ];
    let source = edit(&source, &calls, "MCP session configuration call sites")?;
    let identity = [(
        "title: \"Codex\",\n        version: package_default.version",
        format!("title: \"Codex\",\n        version: \"{VERSION}\""),
        2,
    )];
    edit(&source, &identity, "identity")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unexpected_bundles_never_publish_a_prepared_adapter() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join(DIST)).unwrap();
        fs::write(dir.path().join(DIST).join("index.js"), "changed").unwrap();
        assert!(install(dir.path()).is_err());
        assert!(!program(dir.path()).exists());
        assert!(patch("changed").is_err());
        let twice = "    if (shouldDeduplicateMcpConflicts()) {".repeat(2);
        assert!(edit(&twice, &[(&twice[..10], String::new(), 1)], "x").is_err());
    }

    /// The edits, made to upstream's own `createSessionConfig`, do what
    /// they're for: run under Node against fakes of what it calls.
    #[test]
    fn managed_mcp_patch_contract() {
        let agents = Path::new(env!("CARGO_MANIFEST_DIR")).join("agents/codex");
        let upstream = fs::read_to_string(agents.join("session-config.js")).unwrap();
        let patched = patch_session_config(&upstream).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let method = dir.path().join("session-config.js");
        fs::write(&method, patched).unwrap();
        let output = std::process::Command::new("node")
            .arg(agents.join("managed-mcp-test.mjs"))
            .arg(&method)
            .output()
            .expect("node for the managed MCP patch's tests");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    #[ignore = "checks the pinned installed npm bundle; set CLACKATOO_CODEX_BACKPORT_DIR"]
    fn prepare_the_pinned_adapter() {
        let dir =
            std::env::var_os("CLACKATOO_CODEX_BACKPORT_DIR").expect("adapter install directory");
        install(Path::new(&dir)).unwrap();
    }
}
