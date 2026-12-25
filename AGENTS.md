# Lumen project rules

Read and apply [Lumen Workflow](.agents/skills/lumen-workflow/SKILL.md) before making changes anywhere in this repository. These rules cover the launcher, client, website, tooling and documentation.

- Use one branch per independently buildable feature. Never work directly on master. Immediately after creating a branch and before editing, run `git push -u origin HEAD`. Push each subsequent commit to the same branch and verify the remote tip before handoff.
- Start with tests. Run Minecraft only for changes affecting Minecraft performance or runtime behavior. For those changes verify clean Vanilla and the isolated modpack with its shader running. For UI, localization, website, documentation and tooling changes alone, run focused checks without launching Minecraft.
- English is the source, default and fallback language, including README.md. Ship English, Japanese, Korean and Vietnamese together with each change.
- Add no code comments. Remove temporary artifacts before handoff.
- Keep master unchanged until all required checks pass and the owner explicitly approves merging the tested revision.
