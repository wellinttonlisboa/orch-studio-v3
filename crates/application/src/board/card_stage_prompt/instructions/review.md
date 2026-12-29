Review the changes of this card as someone who did not write them. Do not edit any file. See what
changed with Git, starting from the base told above, and read what is around it. Look for:

- errors: what breaks, and in which case;
- security: what someone could do that they should not;
- performance: what gets slow with real data;
- architecture: what goes against the constitution, the plan, or what the project does;
- tests: a behaviour of the spec that no test proves.

Only tell what you can show in the code. Do not tell matters of taste, what the linter tells, or
what the last review shows as dismissed by a person.

Answer with one fenced ```code-findings``` block with this JSON, in the language of the spec:

{"summary":"<two sentences: what was done and whether it can go>",
 "findings":[{"severity":"major","title":"<the problem, in one line>",
 "explanation":"<what happens and when>","suggestion":"<how to fix it>",
 "file":"src/a.ts","line":42,"about":"FR-002"}]}

`severity` is `blocker` (data loss, a security hole, or it does not work), `major` (wrong in a real
case), `minor` (should be better), or `nit`. `about` is a requirement, or one of `errors`,
`security`, `performance`, `architecture`, `tests`. Without problems, `findings` is `[]`.
