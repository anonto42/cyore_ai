# Tasks

- [x] 4.1 `scope.rs`: `ScopeStore` (load/save, dry-run), target matching (host, domain+subdomain, IPv4, CIDR), with tests
- [x] 4.2 `ScopeTool` (`scope add/remove/clear`) and the list, with tests
- [x] 4.3 Gate in `act`: scan/whois/shodan targets must be in scope; with a test
- [x] 4.4 `--scope FILE`, default file; `help scope`; the tool in the help list
- [x] 4.5 `make check` green; scenarios for in-scope allowed, out-of-scope refused, empty = ungated
