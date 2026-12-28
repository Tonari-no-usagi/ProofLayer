# Feedback and development

ProofLayer is maintained by its owner. Please use Issues for bugs, feature
requests, questions and documentation corrections. External pull requests
are closed to submission.

For bugs, include the OS, Rust version, minimal reproduction steps and
expected and actual results. Remove credentials, private inputs and local
paths from examples. Never post vulnerability details in public issues.
Use **Security → Report a vulnerability** if available. Otherwise, request
a private contact channel without disclosing technical details.

## Maintainer workflow

Branch from an up-to-date main, push the branch and open a pull request
against main. Review the diff and checks, then squash merge. GitHub deletes
the merged branch automatically.

On a fresh clone, inspect `hooks/pre-push` before installing a copy in
`.git/hooks/pre-push`. Make it executable on Linux. Preserve any existing
hooks. This local guard can be bypassed and only protects that clone.

## Commit subjects and pull request titles

Write a short English summary in the imperative, using `type(scope): summary`.
The scope is optional. Put `!` before the colon for a breaking change.
Examples include `docs: explain installation`, `fix(cli): reject invalid input`
and `feat(sdk)!: change the verification API`.

CI checks PR titles, not individual commits. It validates the type, syntax
and presence of a Latin letter. Review the English wording manually.
The PR title becomes the default squash commit title.

| Type | Use for | Automatic label |
| --- | --- | --- |
| feat | New features | enhancement |
| fix | Bug fixes | bug |
| docs | Documentation | documentation |
| refactor | Internal restructuring | refactoring |
| test | Tests | testing |
| perf | Performance | performance |
| ci | Automation | ci |
| build | Build or packaging | build |
| chore | Maintenance | maintenance |
| revert | Undoing a change | revert |

Scopes use lowercase letters, digits and hyphens. The scopes `cli`, `sdk`,
`runtime`, `verifier`, `prover`, `engine` and `guest` add the matching
`area: ...` label. Use `build(deps)` for dependency updates to add
`dependencies`. Automation only adds labels. Remove obsolete labels
manually after changing the title.

During triage, choose at most one priority label (`priority: critical`,
`priority: high`, `priority: medium` or `priority: low`). Apply `security`
only to work that is safe to discuss publicly.
