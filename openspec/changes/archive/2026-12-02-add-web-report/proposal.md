# Proposal

## Why

The owner asked for "search about X and give me a report". It became `uname -a`. Cyore had web
search but no report, and the owner wants everything to be Cyore's own (no AI provider).

## What Changes

- `report_topic` + `ReportTool`: "give me / write / make a report about|on|of X", "report on X",
  "research X", "search about X and give me a report" (quoted topics keep their spaces). Only the
  word "report" triggers ("a summary of HEAD" stays the git command; guard test).
- `Decision::Report`: the Wikipedia search through Lightpanda is proposed, checked and confirmed
  like any web search; its page becomes a report instead of plain text.
- `webtext::make_report`: Cyore's own extractive summary: the article's first sentence and the
  highest-scoring sentences (word frequency over the article, the subject's own name not counted,
  opening paragraphs ×1.5), in reading order; key facts from the info box; section headings; the
  source and the 20 KB limit stated. No model, no AI.

## Capabilities

### Modified Capabilities
- `command-agent`: reports.

## Impact
- `agent/src/{tools,agent,webtext,shortcuts,help}.rs`, docs.
