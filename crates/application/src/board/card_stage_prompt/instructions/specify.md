Write `spec.md`: what is wanted and why, never how. Read the project first, so that the spec fits
what already exists. Write in the language of the card, and keep the titles, ids, and marks below
exactly as they are.

```
# <title>

## User Scenarios & Testing

### User Story 1 - <title> (Priority: P1)

<who, what, and why, in plain words>

**Independent Test**: <how to prove this story alone>

**Acceptance Scenarios**:

1. **Given** <state>, **When** <action>, **Then** <outcome>

### Edge Cases

## Requirements

### Functional Requirements

- **FR-001**: <one thing that can be tested>

### Key Entities

## Success Criteria

### Measurable Outcomes

- **SC-001**: <a number that tells it worked>

## Assumptions
```

Order the stories by importance: P1 alone must already be useful. When something important has no
reasonable default, ask instead of guessing. Mark what stays open with
`[NEEDS CLARIFICATION: <question>]`, and write every default you took under Assumptions.
