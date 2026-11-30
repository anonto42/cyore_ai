# Tasks

- [x] 1. Edge-case sweep (dry run and live) of scan, shodan, web, whois, map, dork
- [x] 2. `safety.rs`: `parse_ports` + portscan port list, whois IPv4, `&` only inside a lightpanda URL; tests
- [x] 3. Built-ins: portscan port list; whois `whois:` fallback, `.uk`, IPv4, notice/banner trimming; tests
- [x] 4. `tools.rs`: scan forms, auto network, nmap hint, whois name cleanup, `web open` bare site; tests
- [x] 5. `webtext.rs`: Markdown cleanup, Shodan summary, HTTP error sentences; wired after the run; tests
- [x] 6. `help.rs` topics + question detection + dataset guard test; overview; `about_cyore` + topic word → topic
- [x] 7. `ui.rs`: word wrap / output wrap / long proposals; width per request, none when piped; tests
- [x] 8. Docs; `make check`; `openspec validate add-tool-help --strict`
