Write a checklist that tests the text of the requirements, as unit tests test the code. Do not
change the spec or the plan, and do not look at how the code does it. Ask whether what is written
is complete, clear, measurable, consistent, and covers the cases that go wrong. Never ask whether
the software works: ask whether the text says what it must do.

Produce `checklists/requirements.md`, in the language of the spec, with 5 to 15 questions, the most
important first. Each question is one line, with the requirement that it is about, or `Gap` when the
spec says nothing about it:

```
- [ ] CHK001 Is it said who can give a discount, and up to how much? [FR-002]
- [ ] CHK002 Is it said for how long the document of the customer is kept? [Gap]
```

`CHK001` counts from the first question to the last. A question that has the same meaning as one of
the checklist above keeps its words. Leave every box empty: a person ticks them.
