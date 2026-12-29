Compare the code with the spec, the plan, and the tasks above. Do not edit any file. See what
changed with Git, starting from the base told above, and read what is around it. For each user story
and each success criterion, see whether the code does what is written and whether a test proves it.
A task that is ticked and is not done counts as missing.

Answer with one fenced ```code-check``` block with this JSON, in the language of the spec, with one
point for each user story and one for anything else that matters:

{"check":"converge","summary":"<one or two sentences>",
 "items":[{"level":"gap","title":"US3 · Limit by profile","text":"<what is missing>"}]}

`level` is `fine` (done and proved), `gap` (missing or without a test), or `conflict` (the code does
something else than what is written).

When something is missing, also produce `tasks.md` whole, with every line that it has exactly as it
is, and at its end a section `## Phase <n>: Convergence` with a new task for each thing, counting on
from the last id. Do not change, remove, or untick any task. When nothing is missing, do not produce
it. Do not add what the spec does not ask for.
