# Roadmap, to-do, and specification

This file describes **planned** work. [README.md](../README.md) documents
the behavior that has shipped, [CHANGELOG.md](../CHANGELOG.md) records each
release, and [architectures.md](architectures.md) explains the design.

When an item ships:

1. Move its behavior from the specification below into README.md.
2. Record it under **Unreleased** in CHANGELOG.md.
3. Tick it in the to-do list, and remove its specification here.

The version plan is a proposal; reorder it as priorities change.

## Roadmap

| Version | Theme | Contents |
| --- | --- | --- |
| 0.2.0 | Everyday card work (released 2026-12-20) | Boards and lists by name, `cards next` and `cards previous`, Trello URLs as IDs, the write-permission hint, key/value tables, and the `search`, `checklists`, and `labels` groups. |
| 0.3.0 | Members | The `members` group (45 commands), member profile URLs as IDs, and clearer URL error wording. |
| 0.4.0 | Workspaces and notifications | `workspaces` (26), `notifications` (11), `custom-fields` (8), `tokens` (8), and `webhooks` (5). |
| 0.5.0 | Full coverage | `enterprises` (21), `plugins` (5), `applications` (1), `batch` (1), and `emoji` (1): all 262 inventory commands. |
| 1.0.0 | Stable contract | No new behavior. Freeze the exit codes, output shapes, flag names, and configuration format, and commit to semantic versioning for them. |

Coverage today: 175 of 262 commands. `cargo xtask inventory coverage`
prints the current numbers.

## To-do

### 0.3.0

- [x] Enable the `members` group.
- [ ] Accept member profile URLs as member IDs; see "Member URLs".
- [x] Reword Trello URL errors to name the argument clearly.

### Later releases

- [ ] Enable `workspaces`, `notifications`, `custom-fields`, `tokens`, and
      `webhooks` (0.4.0).
- [ ] Enable `enterprises`, `plugins`, `applications`, `batch`, and
      `emoji` (0.5.0).
- [ ] Review the 1.0 contract: exit codes, output shapes, flag names, and
      the config file (1.0.0).

### Project chores

- [ ] Build and run the `Dockerfile` image once. It has never been
      verified, because local Docker was unavailable.
- [ ] Run `shellcheck` on `.github/scripts/release-notes.sh`; so far it
      has only been syntax-checked.
- [ ] Add chapter markers to the demo recording, set its title,
      description, and thumbnail frame (about 13 s) on asciinema.org, and
      update the README link if the recording is uploaded again.

## Specification

### Member URLs

Extend `src/links.rs` so a member profile URL stands for the username in
it, as card and board URLs stand for their short links today.

- `https://trello.com/u/<username>`, with an optional trailing path such
  as `/boards`, names a member. The shorter `https://trello.com/<username>`
  form is not accepted, since it cannot be told apart from other site
  pages.
- A member URL is accepted where the path segment before the ID is
  `members`, such as `trello members get https://trello.com/u/ada`, and in
  `idMember*` query parameters, such as `--id-member`.
- A member URL where a card or board is expected, or the reverse, exits 2,
  following the existing kind checks.
- Usernames are lowercase letters, digits, and underscores; anything else
  after `/u/` is not a member URL and exits 2.
- Tests: parsing cases in `src/links_tests.rs`, a mapping case in
  `src/api_tests.rs`, and a dry-run in `tests/cli.rs`.
