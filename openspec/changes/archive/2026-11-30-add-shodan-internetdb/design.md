# Design

- `ShodanTool` claims `shodan …` (word boundary, any case). The target must parse as
  `std::net::Ipv4Addr` and be public: not `is_private`, `is_loopback`, `is_link_local`,
  `is_multicast`, `is_broadcast`, `is_documentation` or `is_unspecified`.
- The command reuses `WEB_FLAGS`, so `--obey-robots` and `--block-private-networks` apply and the
  existing `lightpanda` argument rule accepts it. The answer is InternetDB's JSON, e.g.
  `{"ports":[53,80,443],"hostnames":["one.one.one.one"],"vulns":[],…}`; an unknown address gives
  `{"detail":"No information available"}` with HTTP 404, which `--fail-on-http-error` reports as
  a failure.
- The `why` text says the lookup is passive, so the user knows the address is not contacted.
