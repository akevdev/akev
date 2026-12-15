# Changelog

Every release of Akev, newest first. `scripts/release.sh` moves the notes under
**Unreleased** below the new version when it tags a release; add an entry here with every
user-visible change.

## Unreleased

## 0.1.4 — 2026-12-15

- A crafted JSON body in captured traffic could crash Akev. serde_json, which reads JSON
  bodies for GraphQL detection, the LLM lens, JWTs and gRPC-JSON, could run out of stack on
  deeply nested input disguised as a raw value (RUSTSEC-2026-0650); serde_json 1.0.157 fixes
  it.
- Two more code export targets: **Python · urllib**, which runs on any Python 3 with nothing
  to install, and **Rust · ureq**, a blocking client that fits in a plain `fn main()`. Where
  either client can't send the request exactly as captured, the snippet says so in a note:
  urllib title-cases header names and adds a form `Content-Type` to bodies without one, and
  ureq refuses methods other than the nine standard ones.
- `akev mcp --proxy-bind <addr> --proxy-port <port>` sets where the embedded instance's proxy
  listens (when no daemon is running). In Docker,
  `docker run -i --rm -p 127.0.0.1:8000:8000 ghcr.io/akevdev/akev mcp --proxy-bind 0.0.0.0`
  lets programs on the host send their traffic through the agent's Akev.
- New ways to install. On Debian, Ubuntu and Fedora, the desktop app comes from signed apt
  and dnf repositories at `packages.akev.dev`, so it updates with the rest of the system.
  Arch users get the command line, with shell completions, from the AUR (`akev-bin`). The MCP
  server is listed in the MCP Registry as `io.github.akevdev/akev`. The `.rpm` packages are
  now signed, so `dnf` and RPM 6 accept them without `--nogpgcheck` once the key is imported.
  The key's fingerprint is `59F4 3832 B047 F454 381B 5F66 0BB7 B4B9 E1F9 D463`.
- Rust · reqwest snippets for requests with a non-ASCII header value failed with
  `InvalidHeaderValue`: since http 1.6, a header value given as a string must be ASCII. They
  now pass such values as bytes.
- Dependency updates.

## 0.1.3 — 2026-11-29

- LibreWolf and Zen Browser can be launched from **Connect** (or `akev intercept librewolf` /
  `akev intercept zen`) with a separate profile that trusts Akev's CA, like Firefox. They're
  listed when they're installed. In Akev's profile, LibreWolf's strict certificate pinning and
  HTTPS-Only Mode go back to Firefox's defaults, so sites with pinned certificates (Google,
  Mozilla) and plain-HTTP or localhost pages work through Akev.
- Firefox variants started by a launcher script (Developer Edition on some distributions) no
  longer show the version of an installed Firefox on their Connect card.
- Dependency updates.

## 0.1.2 — 2026-11-21

- In-app updates work for the desktop app installed from a `.deb`, `.rpm` or `.msi` package.
  Before, those installs were offered the AppImage or the NSIS installer, and on Linux the
  update failed with "invalid updater binary format". RPM installs on Fedora 43 and later
  (RPM 6) are upgraded through the system's password prompt.
  **Fedora 43+ with Akev 0.1.1 from the `.rpm`:** 0.1.1 can't install this update itself, so
  install it once by hand, and later updates work from the app:
  `sudo dnf install https://github.com/akevdev/akev/releases/download/v0.1.2/Akev-0.1.2-1.x86_64.rpm`
  (`aarch64.rpm` on Arm).
- `akev capture` and the terminal interceptor also point gRPC (`grpcio` and other C-core
  clients), Nix-built programs and Python's `httplib2` at Akev's CA
  (`GRPC_DEFAULT_SSL_ROOTS_FILE_PATH`, `NIX_SSL_CERT_FILE`, `HTTPLIB2_CA_CERTS`), so they no
  longer reject its certificate.
- `akev completions <shell>` prints a completion script for bash, zsh, fish, PowerShell or
  elvish. The Homebrew formula and the AUR package install them.
- Dependency updates.

## 0.1.1 — 2026-11-19

- Update checks trust the operating system's certificate store instead of a bundled copy of
  Mozilla's, so they also work behind TLS-inspecting proxies whose CA the system trusts.
- Rust code exported from a request targets reqwest 0.13.
- `SHA256SUMS.sigstore.json` is a standard Sigstore bundle (signed with cosign 3); cosign 2
  verifies it with `--new-bundle-format`.
- The Docker image runs `akev` with `start …` as its default command, so
  `docker run -i --rm ghcr.io/akevdev/akev mcp` runs the MCP server. Arguments after the image
  name now replace that command rather than adding options to `start`.
- Building from source needs Rust 1.95 or newer.
- Dependency updates.

## 0.1.0 — 2026-11-15

The first public release.

- Capture HTTP/1.1, HTTP/2, HTTP/3, WebSocket, SSE and gRPC traffic from browsers, terminals,
  Android devices, Docker containers, Electron apps and the whole system, with a per-install
  certificate authority.
- Inspect requests with formatted bodies (JSON, XML, HTML, images, protobuf, MessagePack, CBOR),
  a filter language, timings, TLS details and side-by-side comparison.
- Breakpoints, mocks, rewrites, Map Local and Map Remote, throttling and fault injection, with
  rule import from HTTP Toolkit.
- Compose and replay requests; export them as code for 20 targets; import and export HAR
  and Akev sessions; import Charles, mitmproxy and Fiddler (.saz) sessions.
- `akev capture -- <command>` for CI: runs your tests through the proxy and writes a HAR.
- One-click CA trust on macOS, Windows and Linux, and update checks (desktop app updates
  itself after you confirm).
- An MCP server so AI agents can read and work with captured traffic.
- Akev Pro ($49 once, one year of updates): script rules, TLS fingerprint impersonation,
  WireGuard and transparent capture, JVM attach, protobuf schemas, the LLM lens and MCP write
  tools. Licence keys are checked offline; a 14-day trial runs once per computer.
