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
