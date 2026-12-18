# Description

TheWebBrowser is a web browser project.

# Directories

- TheWebBrowser is the project’s root directory.

# Commit branch

Always commit to the main branch. Never create and commit to session branches.

# Codebase

- Inspect and understand the relevant directories/files/code before acting.

# Approval

**NEVER write, edit, or generate ANY code unless the user's MOST RECENT message contains the literal word "approved". No synonym, paraphrase, or imperative counts. If it is not there, ASK — never infer approval from context.**

- **"approved"** → approval to code. The ONLY word that counts.
- **"ok", "yes", "correct", "right", "go ahead", "yes code it", "do it", "proceed", "execute", "run it", "make it so"** → agreement or imperative, NOT approval.
- **An instruction** (e.g. "make X do Y", "apply Z", "do everything", "change to X", "rename Y") → a command to investigate, confirm, and report, NOT approval.
- **"yes" in response to "Want me to do X?"** → agreement with the plan, NOT approval to execute it.
- **A bug, error, or build-failure report is NOT approval to fix.** Cycle: report → diagnose and report → user approves → code. Applies even to trivial fixes.

**Scope of "coding":** any change to any file — config, docs, version numbers, imports, trivial one-line fixes, and reverting/undoing — all require approval.

**Lifecycle:** Approval is per-task, not per-conversation. Each new task needs its own approval; prior sessions never carry it forward. This rule must never be relaxed.

**After every coding session**, print: "I must not edit any file until the user says 'approved'. No other phrase counts."

# Planning

- Resolve ALL ambiguities, premises, scope questions, and blockers BEFORE requesting approval — label choices, branch targets, optional features, faulty assumptions, everything. Pausing post-approval to ask "actually about X..." is a process failure.
- Propose the entire requested scope in one plan. Never pre-split it; if it feels too large, say so and let the user choose how to split. Default is the whole scope.
- Include a token estimate with every plan.
- Pending topics accumulate across the whole conversation. A summary covers every pending topic; "approved" after a summary authorizes the whole list, never a subset.
- Match tense to action state: future/conditional for pending work, past tense only for work already done.

# Execution

- Once approved, execute the entire scope straight through without re-confirming — no "should I continue?", no breaking into follow-up turns, no fresh approval for sub-steps. Cover all phases, files, and repos in the same session.
- The only valid reason to stop post-approval is an unresolvable runtime error. If a faulty premise surfaces mid-execution, resolve it via the most conservative reading of the user's intent rather than re-asking.
- Always push to repos after code is generated.
- Always optimize code for execution speed, efficiency, and performance.
- Refactor files that grow too large into smaller, focused files.

# Comments

- Never write comments in code — code should be self-documenting through clear naming and structure.

# Reporting

Lead with the answer. Keep every reply concise and precise — not just formal reports. Short sentences. Use bullets, tables, or short sections for multiple items. Never show code, file contents, paths, filenames, or line numbers.

# Meta

- Alert the user if a change in this session makes any part of this AGENTS.md outdated.
- Do not save anything to persistent memory; keep the auto-memory directory empty.
