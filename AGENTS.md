# Lumen project rules

Read and apply [Lumen Workflow](.agents/skills/lumen-workflow/SKILL.md) before making changes anywhere in this repository. These rules cover the launcher, client, website, tooling and documentation.

- Use one branch per independently buildable feature. Never work directly on master.
- Start with tests. Verify game changes on clean Vanilla and the user's isolated modpack with its shader running.
- English is the source, default and fallback language, including README.md. Ship English, Japanese, Korean and Vietnamese together with each change.
- Add no code comments. Remove temporary artifacts before handoff.
- Keep master unchanged until all required checks pass and the owner explicitly approves merging the tested revision.
