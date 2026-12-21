# Spec Delta

## ADDED Requirements

### Requirement: OS question in the "i am" word order
The catalog SHALL phrase `os_info` as "(which|what) (os|operating system|system|distro) i am
(on|using|running)", so contracted forms like "which os i'm using" are `os_info`, not
`which_program`.

#### Scenario: "which os i'm using"
- **WHEN** the router reads "which os i'm using"
- **THEN** it predicts `os_info` (`uname -a`)

### Requirement: This machine's IP, said as "my device"
The catalog SHALL phrase `ip_addresses` so that the address of this machine said as "my/this
(current) device/machine/computer/…" is `ip_addresses` (`ip addr`), not `dns_lookup` with the
self word read as a host name.

#### Scenario: "get the ip address of my current device"
- **WHEN** the router reads "get the ip address of my current device"
- **THEN** it predicts `ip_addresses` (`ip addr`), and does not resolve "device" as a host
