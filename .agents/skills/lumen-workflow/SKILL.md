---
name: lumen-workflow
description: Apply project-wide branch isolation, shift-left testing, English-first localization, cleanup and merge approval when changing Lumen Launcher, Lumen Client, their website, tooling or documentation. Skip unrelated projects.
---

# Lumen workflow

## Isolate every change

Inspect the repository root, working tree, branch, remote and existing work first. Preserve unrelated changes. Create a dedicated branch from the current synchronized master before editing. Use feat/<slug>, fix/<slug>, docs/<slug> or chore/<slug>. Continue an existing branch only for the same unit of work. Give each independently buildable feature its own branch, including independent items in a larger plan. Keep each feature's translations, regression tests and documentation with it. Use separate worktrees for concurrent work. Immediately after creating a branch and before editing, run `git push -u origin HEAD`. Push each subsequent commit to the same branch and verify the remote tip before handoff. If publication fails, report the failure and preserve local work. Never force-push to resolve a conflict.

Do not commit directly to master. Never update master by push, reset, rebase, cherry-pick or another shortcut. Publishing a feature branch does not grant merge permission. Do not post unsolicited PR or issue comments.

## Localize as you go

Use English (en) as the canonical text, initial display language and runtime fallback on every surface, regardless of OS language. Honor an explicit saved language choice. Unknown locales fall back to English. Never use a translation as the source copy.

Write English, Japanese (ja), Korean (ko) and Vietnamese (vi) together for each added or edited user-facing string, in the same change. Include launcher and client UI, website, dialogs, errors, installer and build output intended for users, CLI help, notifications, accessibility labels and user documentation. Migrate legacy strings in the touched flow immediately. Never defer translation to a later branch.

Keep README.md in English. Maintain equivalent README.ja.md, README.ko.md and README.vi.md with working relative language links and consistent setup instructions. Keep technical identifiers, commands, paths, third-party names and verbatim diagnostic data intact. Follow the same English-source convention for other localized documents.

Use stable message keys, named parameters and locale-aware formatting. Return structured errors from Rust for localization at the display boundary. Test equal key sets, matching placeholders, valid plural forms, untranslated new text, English first launch, saved locale, unknown locale and missing-key fallback. Missing translations block acceptance even when English fallback works. Check wrapping, glyphs, clipping and accessible names in all four languages. For documentation, check section parity, commands and links in each language.

## Verify before implementation and before handoff

Define acceptance criteria and failure cases before coding. Reproduce the bug or show a focused test catches the unwanted behavior. Implement a small change, rerun that test, then run regression checks. Turn discovered defects into tests where feasible. Perform checks yourself. Record exact commands, revision, results, skipped checks and blockers.

Choose tests by the behavior changed. For UI or localization alone, check affected screens, locale coverage, fallback and layout with mock IPC. Use npm.cmd run build and npm.cmd test for frontend changes. For Rust changes run relevant unit tests and builds. For website, documentation, rules or tooling changes, validate the affected artifacts and links. Never launch Minecraft, copy game profiles, run live game tests or benchmark for these tasks alone. This includes visual edits to performance settings and translations of runtime messages. Skipping game checks here does not block merging.

Only changes affecting Minecraft performance or runtime behavior require launching Minecraft. Examples include JVM arguments, memory allocation, loader execution, rendering, shader behavior and native client integration. For these changes, test both real profiles on the same build, sequentially. Verify a clean Minecraft Java Vanilla profile without injected components and an isolated copy of the user's current complete modpack with the selected shader visibly active. Verify actual pack loading, renderer and logs. Preserve the original saves and configuration. Test client variants separately. Never disable mods or shaders to pass. Mark missing proof as blocked. Record fallback separately from acceleration. Use controlled paired measurements for performance claims.

## Keep the tree clean

Do not add source code comments, commented-out code, debug prints or review debris. Preserve existing legal notices and unrelated work. Use descriptive names, tests and maintained documentation. Keep generated logs, screenshots, benchmark data, scratch files and review output in ignored temporary locations. Remove task-created debris after verification. Preserve required assets, user files and requested evidence. Never use blanket destructive cleanup.

Inspect git status --short, git diff --check, git diff --cached --check and the complete proposed diff. Stage only intentional files. Check for secrets, machine paths, build products, game assets and accidental personal data. Require a clean working tree after committing.

## Merge only after explicit approval

Report the branch, tested commit, scope, evidence, localization coverage, remaining risks and cleanup status. A failed, missing or skipped required check blocks merging. A push request, passing CI or previous approval for another revision is insufficient. Wait for explicit owner permission to merge the tested revision into master. If the candidate or integration base changes, recheck the resulting revision and obtain fresh approval. Never enable auto-merge. After an approved merge verify the remote master revision and report it. Deployment requires its own authorization.
