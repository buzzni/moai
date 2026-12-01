---
name: moai-pstack
description: Run pstack's /poteto-mode on moai, the playbook router with its playbooks and principles, carried by moai at a pinned upstream commit. Use for /moai-pstack.
disable-model-invocation: true
---

# pstack on moai

This is `/poteto-mode` on moai. The router, the playbooks and the principles are pstack's own text at the commit moai pins. This file only finds that text and hands it the request. Do not paraphrase it from memory.

1. Run `moai pstack path`. It prints `<pstack>`, an absolute folder. Write every `<pstack>` path below in full. Follow any `Skipped:` line it prints.
2. Read `<pstack>/docs/harness/claude-code.md`, then `<pstack>/docs/harness/moai.md`. Where the two differ, `moai.md` wins.
3. Read `<pstack>/skills/poteto-mode/SKILL.md` in full, and follow it for the request below as if it had been invoked as `/poteto-mode`. Its folder is `<pstack>/skills/poteto-mode`: where it asks for this skill's folder or this file's absolute path, give that folder or `<pstack>/skills/poteto-mode/SKILL.md`, never this skill's own. Where it names another pstack skill, read it with `moai pstack show <name>` or from `<pstack>/skills/<name>/SKILL.md`.

The request:

$ARGUMENTS
