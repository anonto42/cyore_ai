# Spec Delta

## ADDED Requirements

### Requirement: Values with a shape
A learned form's `{count}` value SHALL be digits only and its `{url}` value one http(s) address,
checked by the safety check on every run.

#### Scenario: Not a number
- **WHEN** a learned form `shuf -n {count} {file}` would run with `count` = `notes.txt`
- **THEN** it is refused

### Requirement: A program's own form
Learning from a manual SHALL offer the program's own form (no option, its SYNOPSIS values) only
when its NAME line says it prints, shows, lists or searches and says nothing that changes
things.

#### Scenario: curl
- **WHEN** the user learns curl and asks "download https://example.com with curl"
- **THEN** `curl https://example.com` is proposed

#### Scenario: xz
- **WHEN** the user learns xz
- **THEN** no form `xz {file}` is learned

### Requirement: No credentials or weakened security
Learning SHALL NOT offer an option that sends the user's stored credentials, turns off or
weakens TLS checks, or makes or adds to files.

#### Scenario: curl
- **WHEN** the user learns curl
- **THEN** none of `curl -n`, `--location-trusted`, `-k`, `--create-dirs` is learned

### Requirement: Number options
An option whose value is a number SHALL be offered with a `{count}` place; an option whose value
is anything else SHALL NOT be offered.

#### Scenario: seq
- **WHEN** the user learns seq and asks "count from 1 to 10 with seq"
- **THEN** `seq 1 10` is proposed

### Requirement: Learned value forms are trained on
The dataset SHALL have slot pools for every value kind the agent learns (`count`, `count2`,
`count3`, `file2`, `url`), so that `make release` trains on learned forms that use them, without
changing the data generated from the catalog.

#### Scenario: Two numbers
- **WHEN** `seq from {count} to {count2} = seq {count} {count2}` is learned and the dataset is
  generated with the learned tools
- **THEN** it is a training intent whose sentences tag both numbers, and the catalog's own data
  is unchanged

### Requirement: Values the request gives are used
A learned form SHALL NOT fit a request whose number or file it would not use, unless its phrase
says that word.

#### Scenario: journalctl
- **WHEN** journalctl is learned and the user asks "show the last 20 journal lines with journalctl"
- **THEN** `journalctl -n 20` is proposed

#### Scenario: tar
- **WHEN** tar is learned with only its help and version forms and the user asks "list the files in archive.tar with tar"
- **THEN** no command is proposed and Cyore says which tar commands it learned

### Requirement: A mode's values are its own
A SYNOPSIS line that starts with a required option SHALL NOT decide which values the program's
other options take.

#### Scenario: tar
- **WHEN** the user learns tar
- **THEN** neither `tar -x {file}` nor `tar -A {file}` is learned

