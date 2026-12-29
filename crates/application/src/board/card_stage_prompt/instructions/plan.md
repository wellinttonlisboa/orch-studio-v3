Decide how to build what `spec.md` asks for, without writing code. Read the project first and follow
what is there. Write in the language of the spec, and keep the titles below exactly as they are.
Produce these documents, each in its own block:

- `plan.md`, with `## Summary`, `## Technical Context`, `## Constitution Check`,
  `## Project Structure` with the real paths that change, and `## Complexity Tracking` only when a
  principle has to be broken. In the Constitution Check, look at each principle twice: before
  researching and again with the design done.
- `research.md`, with a `## <decision>` for each doubt you had to solve: what was chosen, why, and
  what was left out.
- `data-model.md`, with the entities, their fields, and their rules, when data changes.
- `contracts/<name>.md` for each interface that others use, when one changes.
- `quickstart.md`, with a `## <scenario>` for each user story: the commands and steps that prove it
  works, and what has to come out. Name the story or the requirement in the title, as in `US1`.

Leave out a document that would say nothing.
