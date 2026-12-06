---
name: cister
description: Use before any code change in a repository that has a cister/ folder.
---
Changes here go through gated stages tracked by cister.
- Run `cister next` before touching code, and do what its output says.
- If no change is open, create one with `cister new <name>`.
- At each approval gate, show the file to the human; run `cister approve` only after they agree.
- Do not edit code before the gates allow it; the guard hook may block you.
