---
id: pr-title
name: PR title
# A title can still be fixed when squash merging, so warn instead of block.
mode: warning
report: coderabbit
---
Squash merges turn the PR title into the commit message. Fail if the PR title does not follow all of these rules:

- It is a Conventional Commit: `type: subject` or `type(scope): subject`, with an optional `!` before the colon for a breaking change.
- `type` is one of feat, fix, refactor, docs, test, chore, perf, ci, build.
- The subject starts with an imperative verb, is lowercase except for code and package names, and has no trailing period.
