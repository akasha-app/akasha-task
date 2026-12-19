# Akasha Task

Akasha Task keeps open work where a person and their assistant both find
it.

An AI assistant forgets its promises when the session ends. Task holds
them in one local list: what is to be done and why, the next step, what it
waits for, when to look again and whether it repeats. Whoever continues
the work, you, the same assistant or another one, finds what they need in
the entry. If a run dies halfway, the task comes up again by itself.

It is one command. It keeps nothing running, uses no network and calls no
model.

**First version, not released yet.**

## Install

With Nix, on macOS with Apple Silicon or Linux on x86_64 or ARM64:

```sh
nix profile install github:akasha-app/akasha-task
```

With a current stable Rust and a C compiler:

```sh
cargo install --locked --git https://github.com/akasha-app/akasha-task
```

To teach an assistant when and how to use it, install its skill:

```sh
akasha-task install skills "$HOME/.claude/skills"  # Claude Code
akasha-task install skills "$HOME/.agents/skills"  # Codex
```

Tasks live in `~/.local/share/akasha/task`. Set `AKASHA_DATA` to another
absolute directory for a separate list, such as a trial.

## Use it yourself

```sh
akasha-task add "Order matte paper" --brief --text
akasha-task add "Check the paper stock" --why "It ran out twice in autumn" \
  --next "Count the sheets in the flat file" --at 2030-01-07T09:00 --every mon --text
akasha-task list --text
```

```text
1@1  [due] Order matte paper
    due since Mon 2026-12-21 09:00 (its time came)
2@1  [later] Check the paper stock
    next: Count the sheets in the flat file
    look again: Mon 2030-01-07 09:00
```

`1@1` is the first task in its first version. Copy it to change the task:

```sh
akasha-task edit 1@1 --next "Order 50 sheets of A3" --at +1d --text
akasha-task done 1@2 --note "Arrives on Thursday" --text
```

If your assistant changed the task since you looked, the command refuses
instead of overwriting. `akasha-task --help` lists everything. An alias
saves typing, and `--text` can stand anywhere before `--`.

## What an assistant does

```sh
akasha-task due                                      # what needs attention
akasha-task hold 3@1 --until +30m --by claude        # nobody else takes it
akasha-task ask 3@2 "Matte or gloss?" --hold 3.2     # rests until you answer
akasha-task answer 3@3 "Matte" --text                # you; it is due again
```

Answers are JSON unless `--text` asks for readable ones. Longer requests go
in as one JSON object on stdin, with `-` in place of the arguments.

## Read more

- [Concept](docs/concept.md): what Task is, for whom and what it leaves to
  others
- Specification: [keeping open work](docs/spec/tasks.md) and
  [the command](docs/spec/command.md)
- [Decisions](docs/adr/) behind them

## Develop

Enter `nix develop` and run `just ci` for formatting, lint and tests.
[AGENTS.md](AGENTS.md) holds the project's conventions.

## License

MIT. See [LICENSE](LICENSE).
