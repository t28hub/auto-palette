---
id: workflows
name: GitHub Actions workflows
paths:
  - ".github/workflows/**"
---
- Use `dtolnay/rust-toolchain@master` with the `toolchain` input, as the comment in `ci.yml` explains.
- Flag `permissions:` wider than the job needs, secrets passed to steps that run PR code, and `pull_request_target` or `workflow_run` jobs that check out PR code.
