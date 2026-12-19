# Concept

Akasha Task keeps open work where a person and their assistant both find
it.

## What it is

Work outlives the session that took it on. An assistant promises to ask
the gallery again on Monday, and the session ends on Friday. A person
hands over a half-formed request and expects not to think about it again.
Somewhere the promise has to stay until it is kept.

Task is that place. Each entry says what is to be done and why, the next
step, what the work waits for, when to look at it again and whether it
repeats. One local command reads and changes the entries. There is nothing
to keep running and no account to create.

## Who it is for

One person and the assistant that works for them. They use the same list:
the person writes down what they want done, the assistant what it took
on, and either can finish what the other began.

The other reader is a program that starts the assistant. It asks which
tasks are due and needs neither to know what they mean nor to read Task's
files.

## Principles

- **An entry can be continued by someone else.** The next session may be
  another agent with no memory of this one. What it needs stands in the
  entry.
- **Nothing is lost by stopping.** A session can end, crash or run out of
  budget at any point. The work comes up again without anyone noticing the
  crash.
- **Due until handled.** Reporting a task does not settle it. Only moving
  the work does.
- **One at a time.** Two runs never work on the same task because neither
  knew of the other.
- **Nobody is overwritten unawares.** A change says which state it was
  based on, and is refused when that state has passed.
- **The person has the last word.** They can change, take back or drop
  any task at any time, also one an assistant is working on, and see what
  was changed before them.

## What it does not do

It does not watch the clock, start an assistant or send a reminder. It
answers when asked which work is due; something else has to ask.

It does not judge. It counts how often a task was taken up without moving
or put off, and leaves it to others to decide when that is too often.

It is not a calendar. An appointment happens whether or not anyone works
on it, and belongs in the person's calendar. It is not a project manager
either: there are no teams, priorities, subtasks or estimates.

It does not protect tasks from an assistant that can read them, nor can it
tell who typed an answer. Whoever can read the data can read and change
all of it.
