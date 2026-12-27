# Vendored OpenCode asset attribution

The assets under `.opencode/skills/`, `.opencode/commands/`, `.opencode/agents/` and
`.opencode/references/` in this repository are vendored from:

- **Source:** https://github.com/diegaccio/opencode-agent-skills
- **Lineage:** OpenCode-adapted fork of https://github.com/addyosmani/agent-skills
- **Installed commit:** `03a26bff284de9d67563a00e2587ba2e61366c67` (branch `main`)
- **License:** MIT License — Copyright (c) 2025 Addy Osmani (original project);
  fork maintained by diegaccio. License text:
  https://github.com/diegaccio/opencode-agent-skills/blob/main/LICENSE

## Install decisions

- Copied manually (assets inspected before copying): 21 skills, 7 commands,
  3 agents, 4 reference checklists.
- `.opencode/plugins/session-bootstrap.js` was **inspected and intentionally NOT
  installed**: it is an optional plugin that appends a cosmetic reminder string to TUI
  prompts. It is unnecessary here because the project `AGENTS.md` provides project
  instructions natively.
- `.opencode-vendor.json` (repository root) records source, commit and installed paths
  for future refreshes, matching the upstream bootstrap script's manifest format.

## Updating

Re-vendor from the source repository at a newer commit, refresh
`.opencode-vendor.json`, and re-check `AGENTS.md` for any upstream guidance changes
(project-specific rules in `AGENTS.md` and `windrop/CLAUDE.md` take precedence).
