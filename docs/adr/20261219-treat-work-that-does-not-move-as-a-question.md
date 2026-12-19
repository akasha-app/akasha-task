# Treat work that does not move as a question to the person

Status: Proposed

## Context

A program that starts the assistant gives up on a task after some attempts
and leaves it to the person. The assistant itself also stops when it needs
a decision. In both cases the task must rest until the person has spoken
and then come up again.

## Decision

Giving up on a task is asking the person about it. Task has one way to
wait for the person, a question, and knows no separate state for work that
is stuck. It counts what a limit needs and leaves the limit to its callers.

## Alternatives considered

- Add a state for stuck tasks. The person would see two lists of things
  that wait for them, and need a second command to set such a task going.
- Let Task refuse a hold after a number of attempts. Task would then decide
  how patient to be, which depends on the cost of a run, and it does not
  know that.

## Consequences

- One list shows everything that waits for the person.
- What the person answers about a stuck task reaches the next attempt as
  any other answer does.
