# Keep tasks in a local database

Status: Proposed

## Context

The person and several runs of an assistant change the same list. Two of
them may try to take the same task in the same moment, and a caller that
lost an answer sends its request again.

## Decision

Tasks live in one SQLite database that only the command opens. A change,
its entry in the history and the record of its request key are written
together or not at all.

## Alternatives considered

- Keep each task as a Markdown file the person can edit. It suits writing
  that is read for years, but an open task changes many times in its short
  life, and an editor knows nothing of versions or holds. Taking a task
  exactly once across files would need a lock of our own.

## Consequences

- The person needs the command to read and change tasks, so it has to be
  comfortable for them too.
- Other programs ask through the command and do not depend on the storage.
