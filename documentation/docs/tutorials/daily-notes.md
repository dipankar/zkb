# Daily Notes Practice

This tutorial shows how to use zkb for daily journaling and logging.

## Why Daily Notes?

Daily notes serve multiple purposes:

- **Capture** - Record ideas, meetings, observations
- **Process** - Daily review and reflection
- **Connect** - Link daily events to permanent knowledge
- **Track** - See patterns over time

## Setup

Create a template for daily notes:

```bash
zkb -T my-kb template create daily --content "# {{title}}

## Morning

### Intentions
-

### Focus
Today I will focus on:

## Log

### Notes
-

### Meetings
-

### Ideas
-

## Evening

### What went well
-

### What could improve
-

### Tomorrow
-

#daily #journal"
```

## Creating Daily Notes

Use the `daily` command for quick access:

```bash
# Today's note
zkb -T my-kb daily --create --template daily

# Specific date
zkb -T my-kb daily 2024-01-15 --create --template daily
```

Or create manually:

```bash
zkb -T my-kb template apply daily "2024-01-15"
```

## Daily Workflow

### Morning Routine

Start your day by creating and filling the morning section:

```bash
# Create today's note
zkb -T my-kb daily --create --template daily

# Open in editor
zkb -T my-kb note edit $(date +%Y-%m-%d)
```

Fill in:

```markdown
## Morning

### Intentions
- Complete research notes for [[^smith2024]]
- Review PR feedback on project X
- Write outline for blog post

### Focus
Today I will focus on: Deep work on the research paper
```

### During the Day

Update your daily note as things happen:

```bash
zkb -T my-kb note edit $(date +%Y-%m-%d)
```

```markdown
## Log

### Notes
- 10:15 - Interesting connection between [[topic-a]] and [[topic-b]]
- 14:30 - [[^jones2023]] has a good framework for this problem

### Meetings
- 11:00 - Team standup
  - Discussed timeline for feature X
  - Action: Review [[project-requirements]] by Friday

### Ideas
- What if we combined [[approach-1]] with [[approach-2]]?
  - Created [[idea-hybrid-approach]] as fleeting note
```

### Evening Review

End your day with reflection:

```markdown
## Evening

### What went well
- Made good progress on research notes
- Had productive meeting with team

### What could improve
- Got distracted in afternoon
- Should have started deep work earlier

### Tomorrow
- [ ] Finish [[^smith2024]] notes
- [ ] Start blog post outline
- [ ] Review project timeline
```

## Linking Daily Notes

### To Permanent Notes

Connect daily observations to your knowledge base:

```markdown
### Notes
- Realized that [[atomic-notes-principle]] applies to code too
  - One function, one responsibility
  - Created [[atomic-functions]] permanent note
```

### To Projects

Track project progress:

```markdown
### Log
- Made progress on [[project-website-redesign]]
  - Completed wireframes
  - Next: user testing

Related: [[design-principles]] | [[user-research-methods]]
```

### To People

Track interactions:

```markdown
### Meetings
- 1:1 with [[person-alice]]
  - Discussed career development
  - Action items captured in [[alice-1on1-2024-01-15]]
```

## Weekly Review

Create a template for weekly reviews:

```bash
zkb -T my-kb template create weekly --content "# Week of {{start_date}}

## Summary

### Highlights
-

### Challenges
-

## Review

### Projects Progress
-

### Key Learnings
-

### Connections Made
-

## Next Week

### Goals
-

### Focus Areas
-

## Links

Daily notes:
- [[{{monday}}]]
- [[{{tuesday}}]]
- [[{{wednesday}}]]
- [[{{thursday}}]]
- [[{{friday}}]]

#weekly #review"
```

## Monthly Reflection

```bash
zkb -T my-kb template create monthly --content "# {{month}} {{year}} Review

## Accomplishments
-

## Key Insights
Permanent notes created:
-

## Patterns Noticed
-

## Next Month Goals
-

#monthly #review"
```

## Searching Daily Notes

Find patterns across days:

```bash
# Search all daily notes
zkb -T my-kb search "meeting" --tag daily

# Find notes mentioning a person
zkb -T my-kb search "Alice" --tag daily

# Find all reviews
zkb -T my-kb search --tag weekly
zkb -T my-kb search --tag monthly
```

## Advanced: Daily Note Structure Note

Create a structure note for navigating daily notes:

```bash
zkb -T my-kb note create "Daily Notes" --note-type structure \
  -c "# Daily Notes

## Current
- [[$(date +%Y-%m-%d)|Today]]

## Recent Weeks
- [[week-2024-01-08]]
- [[week-2024-01-01]]

## Monthly Reviews
- [[2024-01-review]]
- [[2023-12-review]]

## Patterns
Common themes and insights from daily practice.

### Productivity
-

### Ideas
-

#structure #daily"
```

## Processing Daily Notes

Daily notes often contain seeds for permanent notes:

### 1. Review Yesterday

```bash
# Show yesterday's note
zkb -T my-kb note show $(date -d yesterday +%Y-%m-%d)

# Or edit to process
zkb -T my-kb note edit $(date -d yesterday +%Y-%m-%d)
```

### 2. Extract Permanent Insights

If you wrote something insightful, make it permanent:

```bash
# From daily: "Realized atomic notes principle applies to code"

zkb -T my-kb note create "Atomic Functions Principle" --note-type permanent \
  -c "The [[atomic-notes-principle]] applies to code.

Just as notes should capture one idea, functions should do one thing.

This is the Single Responsibility Principle from [[solid-principles]].

Benefits:
- Easier to test
- Easier to reuse
- Easier to understand

Related: [[clean-code]] | [[refactoring-patterns]]"
```

### 3. Create Action Items

Turn meeting notes into tasks:

```bash
# From daily meeting notes, create a dedicated note
zkb -T my-kb note create "Project X Action Items" --note-type fleeting \
  -c "From [[2024-01-15]] meeting:

- [ ] Review requirements doc
- [ ] Schedule follow-up with team
- [ ] Draft timeline

Due: 2024-01-22"
```

## Tips for Consistency

1. **Same time daily** - Build the habit
2. **Quick morning start** - Just 5 minutes to set intentions
3. **Capture throughout** - Update as things happen
4. **Evening close** - 10 minutes to reflect
5. **Weekly review** - Consolidate insights
6. **Link liberally** - Connect to permanent knowledge

## Common Templates

### Meeting Notes

```markdown
## Meeting: {{title}}

Date: {{date}}
Attendees:

### Agenda
1.

### Discussion
-

### Decisions
-

### Action Items
- [ ]

Related: [[project-x]] | [[person-alice]]
```

### Idea Capture

```markdown
## Idea: {{title}}

Context: How this came up

### The Idea
Description...

### Why It Matters
-

### Next Steps
-

### Related
- [[similar-idea]]
- [[relevant-concept]]
```

## Next Steps

- [Zettelkasten Tutorial](zettelkasten.md) - Building your knowledge base
- [Research Workflow](research-workflow.md) - Academic research
- [Template Reference](../cli/template.md) - Template commands
