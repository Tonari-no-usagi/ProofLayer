# ProofLayer development

## Workflow

- The owner maintains the code. Direct external feedback to Issues as described in [CONTRIBUTING.md](CONTRIBUTING.md). Keep vulnerability reports private.
- Start from the latest `main` on a short-lived branch prefixed with `feature/`, `fix/`, `refactor/`, `docs/`, `chore/`, or `security/`.
- Use English Conventional Commit subjects. Open one pull request per purpose against `main`. Never push directly to `main`.
- Squash merge only after CI passes and the owner explicitly approves. Keep automatic merging disabled.

## Rust and documentation

- Follow the existing Rust style and use rustfmt for both the host and guest.
- Obtain maintainer approval before adding or upgrading production dependencies.
- Keep [README.md](README.md) and [README.ja.md](README.ja.md) in sync.

## Verification and security

- Run the relevant checks in [README.md](README.md). For changes to proving or verification, run the real proof test on Linux.
- Review the diff for unrelated changes and sensitive data. Keep credentials, private keys, private inputs and generated proofs out of Git and CI logs.
- Summarize test results, skipped checks and known dependency risks in the pull request. Omit sensitive details.
