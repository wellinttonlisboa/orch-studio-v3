Break the plan down into `tasks.md`. Write in the language of the spec and keep the marks exactly as
they are. Divide the tasks in `## Phase <n>: <title>` sections: setup, what every story needs, one
phase for each user story in order of priority, and the finishing touches. Leave out a phase with
nothing to do. Each task is one line:

```
- [ ] T001 [P] [US1] <what to do, in which file> (FR-001)
```

`T001` counts from the first task to the last. `[P]` is for a task that touches other files than the
ones around it and waits for none of them. `[US1]` is for a task of a user story. Name the file and,
when there is one, the requirement. Write the test of a behaviour before the code of it. A task is
something an agent does at once, without deciding anything that the plan left open.
