# Spec Delta

## ADDED Requirements

### Requirement: Programs read at their original source
When the user asks to learn, research or know about a program, the agent SHALL propose reading
the homepage named by the package that installed it (shown, confirmed), and when there is none,
a web search for its official site in which the most likely original is pointed out. It SHALL
NOT use Wikipedia for this unless Wikipedia is asked for, and SHALL NOT read a search page whose
robots.txt forbids it.

#### Scenario: An installed program with a homepage
- **WHEN** tmux's package names `https://github.com/tmux/tmux/wiki` and the user asks "what is tmux"
- **THEN** reading that page as a report is proposed

#### Scenario: No package homepage
- **WHEN** a search for "zoxide official site" returns an "Unofficial" guide first and
  `github.com/ajeetdsouza/zoxide` second
- **THEN** the agent proposes reading result 2 (shown, needs y)

#### Scenario: Its documentation is followed
- **WHEN** the official page links to its Getting Started page and its FAQ
- **THEN** both are shown together as the exact commands that will run, one y reads exactly
  those two pages (an n reads none), and all pages read are kept as one note named after the
  program
