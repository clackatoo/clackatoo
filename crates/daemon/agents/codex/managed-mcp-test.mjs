// Exercise upstream's createSessionConfig as codex_patch.rs edits it:
// `node managed-mcp-test.mjs PATCHED-METHOD.js`.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const method = readFileSync(process.argv[2], 'utf8');
const isJsonObject4 = v => v !== null && typeof v === 'object' && !Array.isArray(v);
const Adapter = new Function(
  'forceGitRootTurnDiffPaths', 'mergeGatewayConfig', 'mergeSandboxWorkspaceWriteRoots',
  'disableUnsupportedSkills', 'expandConfigTables', 'normalizeMcpServers',
  'shouldDeduplicateMcpConflicts', 'prepareMcpServer', 'isJsonObject4',
  'gatewayApiTypeFromConfig', 'STATELESS_MCP_FEATURE', 'logger',
  `return class {${method}}`,
)(
  v => ({...v}), v => v, v => v, v => v, v => v,
  servers => servers.map(server => ({name: server.name, server, type: 'stdio'})),
  () => true,
  async ({name, server}) => ({name, bridged: false, config: {command: server.command}}),
  isJsonObject4, () => 'fixture', 'stateless_mcp', {log() {}},
);

const adapter = new Adapter();
adapter.config = {mcp_servers: {inline: {command: 'inline'}}, features: {web_search: true}};
adapter.gatewayConfig = null;
adapter.getNativeProviderConfig = () => ({});
adapter.getModelProvider = () => 'fixture';
// As upstream's: every server the config layers define, the effective
// config's and the local ones too.
adapter.getConfigMcpServerNames = (response, local) => new Set([
  ...Object.keys(local ?? {}),
  ...Object.keys(response.config.mcp_servers),
  ...response.layers.flatMap(layer => Object.keys(layer.config.mcp_servers ?? {})),
]);
adapter.readWorkspaceConfig = async (path) => {
  assert.equal(path, '/project');
  return {
    effectiveConfig: {
      config: {mcp_servers: {user: {command: 'user'}}},
      layers: [{config: {mcp_servers: {project: {}, managed_search: {}}}}],
    },
    permissionProfileMetadata: {permissionProfiles: []},
  };
};

const managed = [{name: 'managed_search', command: 'clackatoo'}];
const result = await adapter.createSessionConfig('/project', [], managed, false);
for (const name of ['user', 'project', 'inline']) {
  assert.deepEqual(result.config.mcp_servers[name], {enabled: false}, name);
}
assert.deepEqual(result.config.mcp_servers.managed_search, {command: 'clackatoo', enabled: true});
assert.equal(result.config.features.apps, false);
assert.equal(result.config.features.web_search, true);
assert.deepEqual(result.skippedMcpServers, []);
assert.deepEqual(result.permissionProfiles, []);

// With no servers of the host's, the provider's are still disabled.
const empty = await adapter.createSessionConfig('/project', [], [], false);
assert.deepEqual(empty.config.mcp_servers.user, {enabled: false});
assert.deepEqual(empty.config.mcp_servers.inline, {enabled: false});
assert.equal(empty.config.features.apps, false);

// Allowed, it's upstream's: one the config defines already is skipped.
const optIn = await adapter.createSessionConfig('/project', [], managed, true);
assert.deepEqual(optIn.skippedMcpServers, ['managed_search']);
assert.equal(optIn.config.mcp_servers.inline.command, 'inline');
assert.equal(optIn.config.features.apps, undefined);

// The process's default, without the chat saying.
process.env.CLACKATOO_NATIVE_MCP = 'off';
const off = await adapter.createSessionConfig('/project', [], []);
assert.deepEqual(off.config.mcp_servers.user, {enabled: false});
console.log('managed MCP patch checks passed');
