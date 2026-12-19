# Derive what is due from stored times

Status: Proposed

## Context

A task comes up again when its time arrives, when the run working on it
dies, or when the person answers a question. The first two happen while
nobody is calling, and a crashed run cannot say that it crashed.

## Decision

Whether a task is due is computed, whenever somebody asks, from the times
stored with it. Nothing has to run for a task to become due. Each time a
task comes up has an identity of its own, fixed when the time is stored,
so that asking twice gives the same one.

## Alternatives considered

- Run a service that marks tasks as they become due. It would have to be
  installed and kept alive, and what it missed while it was down would need
  the same computation anyway.
- Record the moment a caller first sees a task due. Reading would then
  change the data, and two callers would race to create the identity.

## Consequences

- A crash needs no detection: a hold simply runs out.
- Times missed while the machine was off collapse into one by themselves.
- Something outside has to ask, and a change of the clock changes the
  answer.
