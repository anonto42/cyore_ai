## ADDED Requirements

### Requirement: Option values come from a reviewed list
The agent SHALL offer a learned form whose option takes a value other than a number only from a
list reviewed in the code, and SHALL refuse a value that does not have the shape of its kind.

#### Scenario: Mail servers
- **WHEN** dig is learned and the user asks "get the mail servers of example.com with dig"
- **THEN** `dig -t MX example.com` is proposed and needs its y

#### Scenario: A value of another shape
- **WHEN** a `{record}` value is not a known record type
- **THEN** the command is refused

#### Scenario: An option that writes
- **WHEN** sort is learned
- **THEN** no form with `-o` is offered
