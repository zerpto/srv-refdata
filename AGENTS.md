# Agent guide: Zerpto reference data

Two projects in one repository. Open the one the task belongs to and read its `AGENTS.md` before
working; its rules win over this file.

- `service/`: the Rust service. Run its commands from there. Do not run `cargo` there; list the
  commands for the user.
- `federation/`: the federated frontend (a placeholder page today). pnpm only.

Never run remote git operations. Never read or print `.env`.
