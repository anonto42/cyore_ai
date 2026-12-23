# Spec Delta

## ADDED Requirements

### Requirement: Imported phrasings
The repository SHALL hold request → command rows from outside datasets whose command, with quotes
removed, is exactly one catalog command and whose slot values each appear once, word for word, in
the request. The file SHALL name each source, its revision and its license, and every tenth row
SHALL be kept out of training to measure the router.

#### Scenario: A row with a real value
- **WHEN** a row asks "Show the last 20 lines of /var/log/syslog." with command
  `tail -n 20 /var/log/syslog`
- **THEN** it is labelled with the catalog's tail intent, count 20 and file /var/log/syslog

#### Scenario: A made-up value
- **WHEN** a row asks "Display contents of a file" with command `cat file.txt`
- **THEN** it is left out, because `file.txt` is not in the request

#### Scenario: A command that needs a shell
- **WHEN** a row's command is `grep -o error /var/log/syslog | wc -l`
- **THEN** it is left out

### Requirement: Imported phrasings in training
The generator SHALL label the imported rows again from the current catalog and add each once to
its intent, at most `--per-intent` per intent. It SHALL leave out a row that equals a held-out
sentence or uses a held-out slot value.

#### Scenario: A held-out value
- **WHEN** an imported row's folder is `/etc`, a development slot value
- **THEN** the row is not in the training set
