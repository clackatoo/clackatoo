// codex-acp 2.12.1's createSessionConfig, verbatim from its dist/index.js
// (Apache-2.0), for managed-mcp-test.mjs: codex_patch.rs edits it as it
// edits the installed bundle.
  async createSessionConfig(projectPath, additionalDirectories, mcpServers) {
    const sessionRoots = [projectPath, ...additionalDirectories];
    const activeProvider = this.gatewayConfig ? {
      apiType: gatewayApiTypeFromConfig(this.gatewayConfig),
      baseUrl: this.gatewayConfig.config.base_url
    } : this.getNativeProviderConfig();
    logger.log("Creating session config", {
      projectPath,
      overrideActive: this.gatewayConfig !== null,
      modelProvider: this.getModelProvider(),
      apiType: activeProvider.apiType,
      baseUrl: activeProvider.baseUrl
    });
    const overrides = mcpServers.length ? expandConfigTables(this.config, "mcp_servers", "features") : this.config;
    const mergedConfig = {
      ...disableUnsupportedSkills(forceGitRootTurnDiffPaths(mergeGatewayConfig(overrides, this.gatewayConfig))),
      projects: Object.fromEntries(sessionRoots.map((root) => [root, {
        trust_level: "trusted"
      }]))
    };
    const configWithWorkspaceRoots = mergeSandboxWorkspaceWriteRoots(mergedConfig, additionalDirectories);
    const { effectiveConfig, permissionProfileMetadata } = await this.readWorkspaceConfig(projectPath, additionalDirectories);
    if (mcpServers.length === 0) {
      return { config: configWithWorkspaceRoots, skippedMcpServers: [], ...permissionProfileMetadata };
    }
    const localServers = overrides["mcp_servers"];
    const requestedServers = normalizeMcpServers(mcpServers, this.verifiedMcpBridge);
    let serversToConfigure = requestedServers;
    if (shouldDeduplicateMcpConflicts()) {
      const existingNames = this.getConfigMcpServerNames(effectiveConfig, localServers);
      serversToConfigure = requestedServers.filter((mcp) => !existingNames.has(mcp.name));
    }
    const skippedMcpServers = requestedServers.filter((mcp) => !serversToConfigure.includes(mcp)).map((mcp) => mcp.name);
    if (skippedMcpServers.length > 0) {
      logger.log("Skipping requested MCP servers that the Codex config already defines", {
        projectPath,
        skippedMcpServers
      });
    }
    if (serversToConfigure.length === 0) {
      return { config: configWithWorkspaceRoots, skippedMcpServers, ...permissionProfileMetadata };
    }
    const prepared = await Promise.all(serversToConfigure.map(prepareMcpServer));
    const configured = prepared.filter((server) => "config" in server);
    const failures = prepared.flatMap((server) => "failure" in server ? [server.failure] : []);
    const features = configWithWorkspaceRoots["features"];
    return {
      config: {
        ...configWithWorkspaceRoots,
        // Without modern discovery Codex sends `initialize`, which the ACP bridge does not accept.
        ...configured.some((server) => server.bridged) && {
          features: { ...isJsonObject4(features) ? features : {}, [STATELESS_MCP_FEATURE]: true }
        },
        ...configured.length > 0 && { mcp_servers: {
          ...isJsonObject4(localServers) ? localServers : {},
          ...Object.fromEntries(configured.map(({ name, config: config2 }) => [name, config2]))
        } }
      },
      skippedMcpServers,
      ...failures.length > 0 && { mcpStartupFailures: failures },
      ...permissionProfileMetadata
    };
  }
