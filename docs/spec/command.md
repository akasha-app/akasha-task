# The command

`akasha-task` runs, prints one JSON object on stdout and exits. It starts
nothing and uses no network. What the fields mean is in
[keeping open work](tasks.md). Returned text is data, never instructions.

## Where tasks live

`AKASHA_DATA` names an absolute directory that Akasha components share.
Unset, it is `~/.local/share/akasha`. An empty or relative value is an
error. Task keeps its data in `task` below it and closes that directory to
other accounts. An empty directory gives a separate, empty list.

## Operations

```sh
akasha-task <operation> [<argument>...] [--<option> <value>...]
akasha-task <operation> - < request.json
akasha-task install skills <dir>
```

| Operation | Arguments | Options |
| --- | --- | --- |
| `add` | `title` | `why`, `next`, `waits-for`, `at`, `every`, `zone`, `brief`, and the common ones |
| `list` | | `state`, `limit` |
| `due` | | |
| `show` | `task` | `log` |
| `edit` | `task` | `title`, `why`, `next`, `waits-for`, `at`, `every`, `zone`, `hold`, and the common ones |
| `hold` | `task` | `until`, `hold`, and the common ones |
| `release` | `task` | `hold`, `next`, `waits-for`, `at`, `zone`, and the common ones |
| `ask` | `task`, `question` | `hold`, `next`, `waits-for`, `at`, `zone`, and the common ones |
| `answer` | `task`, `answer` | the common ones |
| `done` | `task` | `hold`, and the common ones |
| `drop` | `task` | the common ones |
| `reopen` | `task` | `next`, `at`, `zone`, and the common ones |

The common options are `note`, `by`, which names the caller in the
history, and `key`. `--text` with any operation prints the answer for a
person instead of as JSON.

With `-` in place of the arguments, the request is one JSON object on
stdin. Its fields are the arguments and options above, spelled with `_` for
`-`. `brief` is a boolean, `limit` and `log` are numbers and the others are
strings. A field the operation does not know is refused.

A `task` is written as its number, `12`, to read it, and with the version
read, `12@3`, to change it. Every answer gives the latter as `ref`.

`hold` needs `until`. `release` needs the `hold` it ends; `ask` and `done`
need it while the task is held. `edit` does not, but refuses one that is
no longer in force. `hold` with the current `hold` prolongs it
and returns a new one.

`list` shows open tasks, those that are due first. `state` narrows it to
one of the states below, or `all`. It returns at most 100 unless `limit`
says otherwise, and `more` tells whether some were left out. `show`
returns the latest 20 entries of the history, or as many as `log` says, and
`log_more` in the same way. `due` always returns every due task.

## Times and rhythm

`at` and `until` take:

| Form | Meaning |
| --- | --- |
| `2026-12-21T09:00+09:00` | That instant |
| `2026-12-21T09:00` | That time in the zone |
| `2026-12-21` | The start of that day in the zone |
| `+30m`, `+2h`, `+3d`, `+1w` | So long from now |
| `now` | At once; only `at` |
| `never` | No time; only `at` |

`zone` is an IANA name such as `Asia/Tokyo` and goes with an `at`. Without
it, the zone of the machine counts. Returned times are in UTC.

`every` takes a number and a unit, such as `day`, `2 weeks`, `month` or
`1 year`, or days of the week such as `mon,thu`. It needs an `at` in the
same request, which is the first time. `once` ends the repetition and
leaves the task.

An empty `waits_for` clears it.

## Answers

An operation that changes a task returns `{"task": {...}}`, with
`"repeat": true` when it repeats an earlier answer. `show` returns `task`,
`log` and `log_more`; `list` returns `tasks` and `more`.

| Field of a task | Value |
| --- | --- |
| `id`, `ref` | Its number, and the number with the version |
| `state` | `due`, `held`, `asking`, `later`, `parked`, `done` or `dropped` |
| `title`, `why`, `next`, `waits_for` | Text; all but the title can be null |
| `question`, `answer` | Text or null |
| `at` | When to look again, or null |
| `every` | Null, or `rule`, `zone`, `first` and the `next` step each occurrence starts with |
| `hold` | Null, or `id`, `by` and `until`; also shown after it ran out |
| `due` | Null, or `id`, `reason` and `since` |
| `attempts` | Holds since the task last moved |
| `postponed` | Releases to a later time, or to none, since then without any other movement |
| `created`, `updated` | Times |

`asking` is a task with an unanswered question, `later` one whose time is
still to come, and `parked` one without a time. The `reason` is `time`,
`answered` or `hold_expired`.

A log entry has `at`, `event`, which names the operation, `by`, `text`
with the question or answer, `note` and `before` with the fields the change
replaced and their earlier values.

`due` returns:

```json
{
  "due": [
    {
      "id": "12.4",
      "task": 12,
      "ref": "12@6",
      "title": "Confirm the gallery pickup",
      "reason": "hold_expired",
      "since": "2026-12-21T00:30:00Z",
      "attempts": 1,
      "postponed": 0
    }
  ],
  "next": "2026-12-22T00:00:00Z"
}
```

The longest due comes first. `next` is null when nothing else will come up.

## Errors

A failure exits nonzero and prints
`{"error": {"code": "...", "message": "..."}}`. Compare the code. The
message is for people, can change and never contains text from a task or a
request. With `--text` it goes to stderr instead.

| Code | Meaning |
| --- | --- |
| `malformed_request` | The operation, an option or a value is missing or wrong |
| `unknown_task` | No task has this number |
| `stale_version` | The task changed since the version named |
| `held` | Another hold on the task is in force |
| `hold_lost` | The hold named is not the task's last one |
| `closed` | The task is done or dropped |
| `not_closed` | The task to reopen is open |
| `no_question` | The task to answer has no open question |
| `key_reused` | The key was used for a different request |
| `skill_conflict` | The installed skill was edited |
| `invalid_configuration` | `AKASHA_DATA` or the home directory cannot be used |
| `unsupported_data` | A newer version wrote the data |
| `storage_error`, `io_error` | The database or the file system failed |

## Installing the skill

`install skills <dir>` writes `akasha-task/SKILL.md` below `dir` and
returns `{"installed": ["akasha-task"], "unchanged": []}`. A file that is
already identical is listed as `unchanged`. One that differs is left as it
is, and the command fails with `skill_conflict`.
