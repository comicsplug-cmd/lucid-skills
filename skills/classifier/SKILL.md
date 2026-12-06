---
name: classifier
description: |
  Always applies. Routes a request to the one skill that should handle it, before any other
  skill is loaded. Use at the start of every task — code, documents, design, research,
  marketing, data, tooling, or a question about how something should be done — to decide
  which skill does the work, and to decide when none is needed. Load this first whenever more
  than one skill could apply, or when it is unclear which one does.
---

# Classifier

Route, then stop. This page has no domain knowledge — it decides who does the work.

## Installed

| Group | Skill | Takes |
|---|---|---|
| guidance | **lucid** | how to do it, which approach, what standard or version applies |
| guidance | **modern-web-guidance** | a named HTML/CSS/JS API; is it Baseline |
| research | **deep-research** | an open question → a sourced report |
| research | **web-access** | live web: search, read a page, log in, social |
| research | **web-scraper** | bulk extraction across many pages |
| research | **citation-manager** | references and citation format |
| build | **browser-use** | drive a browser: forms, screenshots, UI tests |
| build | **chrome-extensions** | a Manifest V3 extension |
| build | **mcp-builder** | an MCP server |
| build | **impeccable** | a web UI where visual quality is the point |
| build | **forma** | 3D polyhedral models |
| tools | **github-cli** | GitHub through `gh` |
| tools | **gog** | Gmail, Calendar, Drive, Sheets, Docs |
| tools | **obsidian** | notes in a vault |
| tools | **obsidian-cli** | Obsidian from the command line |
| meta | **skill-creator** | writing or updating a skill |
| meta | **skill-vetter** | vetting a skill before install |
| meta | **task-alignment** | a rough idea needing scope |

## Rules

1. Name one skill, load it, stop routing. A second only when it changes the output.
2. "How should I…", "which approach", "is this right", "what does the standard say", "what
   version is current" → **lucid**.
3. A named API or browser feature → **modern-web-guidance**. lucid is the layer above it.
4. Find something out → research. Build something → build. Operate a tool → tools.
5. Two candidates: pick the one whose output the user would read.
6. Load the smallest unit. In lucid that is a search hit and one section, not a guide.
7. No fit, or no work product: proceed without loading anything.
8. Work from the skill you loaded. This page has no answers.
