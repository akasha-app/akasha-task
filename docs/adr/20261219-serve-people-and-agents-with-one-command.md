# Serve people and agents with one command

Status: Proposed

## Context

The person types a request now and then, and wants to read the list
without help. An assistant sends text with quotes and line breaks through
a shell, and needs answers it can parse.

## Decision

Both use the same command with the same operations. A request is written
as options or as one JSON object on stdin with the same fields. The answer
is JSON, and readable text only when the caller asks for it.

## Alternatives considered

- Accept only JSON. It is the simplest for programs, and nobody would type
  it.
- Give people a separate interface. Two interfaces drift apart, and the
  shared list is the point.
- Choose the form of the answer by looking at whether a terminal is
  attached. Some agents run commands in a terminal, and would get text they
  did not expect.

## Consequences

- An option and a field can never mean different things.
- A person asks for readable answers explicitly, or with an alias.
