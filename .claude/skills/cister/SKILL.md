---
name: cister
description: Use before any code change in a repository that has a cister/ folder.
---
Changes here go through gated stages tracked by cister.
- Run `cister next` before touching code, and do what its output says.
- If no change is open, create one with `cister new <name>`.
- Stop at each approval gate and ask the human to run `cister approve` in a terminal.
- You must never run `cister approve` yourself.
- Do not edit code before the gates allow it; the guard hook may block you.
