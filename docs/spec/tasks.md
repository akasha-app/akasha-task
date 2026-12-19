# Keeping open work

What a task holds, when it comes up and what happens to it. The exact
options and fields are in [the command](command.md).

## What a task says

A task has a title, the reason for it and the next step, so that a session
or an agent that never saw it can continue. Adding one without the reason
or the next step is refused, unless the caller says that it is meant to be
brief. That is for a person jotting something down. The missing parts of a
brief task read as null, and once filled in they cannot be emptied again.

It can also say what the work waits for, such as a reply from somebody.
This is for the reader. Task cannot see the reply, so the task comes up
only at the time the caller gives it, or never if the caller says so.

Every change is kept in the task's history, with a note if the caller gave
one, the name the caller gave itself and the wording that was replaced. A
note is the place for what was tried and what came of it.

## When it comes up

A task is **due** when the first of these applies, and stays due until
someone handles it:

- the time to look at it again has arrived;
- the person answered its question;
- a hold on it ran out.

A new task is due at once unless it names a time. Choosing no time at all
has to be said. Such a task is parked: it stays on the list and never
comes up by itself.

Asking what is due lists every such task with the reason, the moment since
when, and an identity. The identity stays the same for as long as the task
stays due for that reason, however often and whoever asks. When the task
comes up another time, the identity is a new one, and none is used twice.
Wording, notes and other edits do not give a task a new identity; a new
time does. A caller that remembers the identities it has seen therefore
learns exactly what is new.

The answer also says when the next task will come up if nothing changes
before, so a caller can wait instead of asking all the time.

## Working on a task

A run **holds** a task until a time it names. While the hold lasts the
task is not due, and nobody else can hold, finish or release it or ask
about it. The run ends its hold by:

- **releasing** the task, with the next step and the time to look again.
  Without a new time, the old one counts, and a task that was due is due
  again.
- **asking** the person, after which the task rests until it is answered;
- finishing it, as **done**.

A run that needs longer holds the task again before its time is up. A run
that dies does nothing, and the task becomes due when its time is up. Until
another takes it, a run that was only late can still finish.

A hold prevents accidents and is no protection. Its identity is shown to
everybody, and whoever names it acts for its holder. So can the person,
when a run no longer answers. Editing, answering and dropping a task need
no hold, and the run notices because the version it read is no longer
current. A run names its hold when it edits, so that it is refused once it
has lost the task.

## Attempts

A task counts its **attempts**: how often it was held since it last moved.
It moves when the title, the reason, the next step or what it waits for
changes, when its next time is moved into the future or taken away, when it
is asked about or answered, and when it is done or reopened. A note, a
longer hold and a release that changes nothing are not movement. A caller
that starts runs can compare the count with a limit of its own.

A run that only moves the time is not stuck: waiting for a reply can take
weeks. But it can also be a way to avoid the work. Task therefore counts
separately how often a run **postponed** the task without any other
movement, again without judging when that is too often. The person moving
the time with an edit is not counted.

A program that starts runs can hold the task itself before it starts one,
and tell the run the hold. Then an attempt counts even if the run dies
before its first command.

## Waiting for the person

A task holds one question at a time. With a question open it is not due,
unless the caller also gave a time at which to come back to it unanswered.
The answer makes the task due, and the question and answer stay readable
until the task is done or asks something else. A caller that gives up on a
task asks the person about it in the same way.

Task cannot tell who answers. Recording as an answer what the person did
not say is a mistake on the caller's side.

## Repeating

A task can repeat every so many days, weeks, months or years, or on given
days of the week. Its first time sets the time of day and the date from
which the others are counted. Times are those of a clock on the wall in
the task's time zone: nine o'clock stays nine o'clock when summer time
begins or the machine travels. A monthly task of the 31st comes up on the
last day of a shorter month.

When a repeating task is done it moves to its next time after now, and
starts again with the next step it had when it was made to repeat, without
a question or anything to wait for. Times that passed while it was due, or
while the machine was off, are not made up for. Doing it early settles the
time it was planned for. Postponing one occurrence leaves the rhythm
alone.

## Ending

Done and dropped tasks leave the list and stay readable. Dropping also
ends a task that repeats. Either can be reopened. Task erases nothing.

## Changing what someone else may have changed

Every change names the version of the task it is based on. If the task
changed since, the change is refused and nothing is written. The caller
reads the task again and decides anew.

A change can also carry a key the caller chose. Repeating the same request
under the same key returns the first answer, marked as a repeat, and
changes nothing again, even if the task has moved on. The same key with
different content is refused. A refused request is not remembered. Keys
are remembered for 30 days.

Two callers that share a key get the same answer, also the same hold, so a
key belongs to one attempt.
