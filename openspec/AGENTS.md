# OpenSpec Agent Guide

## What is OpenSpec?
OpenSpec is a spec-driven development system. Every significant change starts as a proposal, gets refined into a spec, implemented via tasks, then archived when shipped.

## When to Open a Proposal
Open a proposal when:
- Introducing a new capability, service, or data model
- Making a breaking change to an API or schema
- Performing a large port or migration (>3 files changed)
- Any architecture shift or significant performance/security work

## Directory Layout
```
openspec/
  config.yaml          # Project context and per-artifact rules
  project.md           # Tech stack, conventions, domain context
  AGENTS.md            # This file
  changes/
    <id>/
      proposal.md      # Why / What / Scope / Non-goals
      tasks.md         # Ordered checklist of verifiable work items
      specs/
        <capability>/
          spec.md      # Requirements with Scenario blocks
  specs/               # Promoted specs (post-archive)
  archive/             # Completed changes
```

## Creating a Proposal
```bash
# Scaffold manually or use the skill
mkdir -p openspec/changes/<id>/specs/<capability>
# Then create proposal.md, tasks.md, specs/<capability>/spec.md
```

## Spec Delta Format
Every `spec.md` uses delta sections to express change intent:

```markdown
## ADDED Requirements

### REQ-01: <Short name>
<One sentence description.>

#### Scenario: <Happy path name>
- **Given** <precondition>
- **When** <action>
- **Then** <expected outcome>

#### Scenario: <Edge case name>
- **Given** <precondition>
- **When** <action>
- **Then** <expected outcome>

## MODIFIED Requirements

### REQ-XX: <Existing requirement being changed>
<What changes and why.>

## REMOVED Requirements

### REQ-XX: <Requirement being dropped>
<Rationale for removal.>
```

## Validation
Before submitting or implementing, validate each proposal:
```bash
openspec validate <id> --strict --no-interactive
```
Fix all reported issues before proceeding. Common failures:
- Missing `#### Scenario:` block under a requirement
- `proposal.md` missing required sections (why/what/scope/non-goals)
- `tasks.md` items not formatted as checkboxes (`- [ ]`)

## Applying a Change
1. Implement all items in `tasks.md`
2. Run `openspec validate <id> --strict --no-interactive` — must pass
3. Run `openspec archive <id>` to promote specs and close the change

## Key Rules
- Never skip validation before archiving
- One capability per `specs/<capability>/` directory
- Keep `proposal.md` under 50 lines
- All task items must be independently verifiable
- Reference file paths and line numbers in specs (`backend/src/controllers/content.rs:45`)
- OKLCH color values required in any color-related specs
- Cite WCAG 2.2 criterion numbers for accessibility requirements
