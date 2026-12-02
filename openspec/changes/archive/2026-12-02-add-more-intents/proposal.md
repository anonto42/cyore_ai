# Proposal

## Why

The owner asked the model to understand more kinds of requests. Common read-only questions had
no intent: which folders are biggest, big or empty files, files changed today, and several git
questions (last commit, a file's history, tags, contributors, stashes).

## What Changes

- Nine intents, each with read-only commands using allowlisted programs: `folder_sizes`
  (`du -h -d 1 {dir=.}`), `find_large_files` (`find {dir=.} -type f -size +100M`),
  `files_changed_today` (`find {dir=.} -type f -mtime -1`), `empty_files`
  (`find {dir=.} -type f -empty`), `git_last_commit` (`git show --stat HEAD`),
  `git_file_history` (`git log --oneline -- {file}`), `git_tags` (`git tag`),
  `git_contributors` (`git shortlog -sn HEAD`, HEAD so it never waits for input), `git_stashes`
  (`git stash list`). Three test and three dev sentences each, written before the phrasings.
- The typed-command detector treats commits/edited/modified/touched/versions/tagged/released as
  English, so "who edited notes.txt" goes to the model, not to `who`.
- `explain` knows the new options. Both brains retrained (seed 42), one test look at the end.

## Capabilities

### Modified Capabilities
- `command-dataset`: nine intents.

## Impact
- `dataset/src/catalog.rs`, `agent/src/{tools,explain,help}.rs`, retrained models, docs.
