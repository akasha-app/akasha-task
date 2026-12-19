# Akasha Task

Akasha Task keeps open work where a person and their assistant both find
it.

## How it is built

- **Test first.** Red → green → refactor. Write the failing test before the
  code that makes it pass.
- **Each layer holds one thing.** Put a fact in the one layer that owns it,
  and nowhere else.

  | Layer | Holds |
  | --- | --- |
  | `docs/concept.md` | what this is and for whom |
  | `docs/adr/` | one decision and why it was made |
  | `docs/spec/` | the behaviour users and other components can rely on |
  | Tests | the details that pin the behaviour down: rules, boundaries, tables |
  | Code | how it is done |
  | Commits | why a change was made |
  | Comments | why it is not done another way |

  Before writing, fixing or reviewing a record, read `docs/adr/README.md`;
  before writing, fixing or reviewing a spec, read `docs/spec/README.md`.
  Follow their writing order.
- **Dependencies are current.** Before adding or bumping one, look up its
  latest release in the registry. Do not copy a version from memory or from
  another repository.
- **Errors never carry a person's text.** Not a title, an argument or a
  field that was sent. Say which field is wrong, not what it held.

## Quality gate

Run `just ci` before reporting a change as done. CI runs the same recipe.
Use invented examples only, and point `AKASHA_DATA` at a temporary
directory whenever you run the command: the default is the user's own list.

## Layout

| Path | What lives there |
| --- | --- |
| `docs/` | concept, ADRs and specs |
| `src/` | the library and the `akasha-task` command |
| `tests/` | behaviour tests for the library and the command |
| `skills/` | the agent skill the command installs |
| `scripts/` | the version stamp the release runs and `just ci` checks |
| `.github/` | CI workflows |

## Language

- README, docs and commit messages: English
- Code comments, log and error messages: English

## Commits

Scoped Commits:

```
<scope>: <description>

<why this change is needed>
```

- The scope names where the change is, from the table below. Several scopes
  are joined with `, `; a change across the whole tree uses `treewide`.
- The description starts in lower case, has no trailing period, and stays
  within 72 characters.
- The body explains why. The code shows how; the tests show what.
- A release commit is `release: vX.Y.Z`.
- A breaking change says so in the body and carries a `BREAKING CHANGE:`
  trailer.

| Scope | Covers |
| --- | --- |
| `adr` | `docs/adr/` |
| `spec` | `docs/spec/` |
| `docs` | README, concept and writing conventions |
| `task` | `src/`, `tests/` |
| `skills` | `skills/` |
| `build` | `Cargo.toml`, `flake.nix`, `justfile`, toolchain, `scripts/` |
| `ci` | `.github/workflows/` |

Add a row when a new area appears.
