Compare the spec, the plan, and the tasks above with each other and with the constitution. Only
read: do not edit any file and do not produce any document. Look for:

- what goes against the constitution, which is never open to discussion here;
- requirements that contradict each other, or a plan or a task that contradicts a requirement;
- a requirement or a success criterion without a task, and a task that no requirement asks for;
- the same requirement said twice, and words that can be read in two ways;
- the same thing with two names, and an order of the tasks that cannot work.

Answer with one fenced ```code-check``` block with this JSON, in the language of the spec, with the
most serious first and at most 30 points:

{"check":"analyze","summary":"<one or two sentences>",
 "items":[{"level":"conflict","title":"T014 contradicts FR-004",
 "text":"<what each one says>","solved_in":"tasks"}]}

`level` is `conflict` (a contradiction, or against the constitution), `gap` (missing, repeated, or
unclear), or `fine`. Use `fine` for what was looked at and has nothing, as the constitution, in at
most 3 points. `solved_in` is the document to correct: `specify`, `plan`, or `tasks`.
