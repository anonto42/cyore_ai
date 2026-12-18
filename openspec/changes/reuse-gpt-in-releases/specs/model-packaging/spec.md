# Spec Delta

## ADDED Requirements

### Requirement: Published GPT reused by releases
The release workflow SHALL NOT train the GPT. It SHALL embed the int8 GPT named in
`release/gpt-model.txt`, downloaded from that GitHub pre-release, and SHALL fail when a
downloaded file's SHA-256 differs from the one recorded there. When `release/gpt-model.txt` is
absent it SHALL build a router-only `cyore`. `make gpt-publish` SHALL upload the local int8 GPT
to a new pre-release that is not marked latest and write `release/gpt-model.txt`.

#### Scenario: Release with a published GPT
- **WHEN** a version tag is pushed and `release/gpt-model.txt` names a published GPT
- **THEN** the workflow retrains only the router, embeds the downloaded GPT after checking its
  checksums, and finishes without any GPT training

#### Scenario: Tampered or wrong GPT file
- **WHEN** a downloaded GPT file's SHA-256 differs from `release/gpt-model.txt`
- **THEN** the workflow fails before building any binary
