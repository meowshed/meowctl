---
artifact: requirements
topic: net
revised: 2026-12-05
---

# Net

## REQ-1801

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Http` MUST expose one method: fetch a URL and return its body as bytes.

A component that wants a document parses the bytes itself, because a trait that
decoded JSON would need a second method for TOML and a third for a tarball (from
docs/spec/net.md, high). The alternative was a method each for JSON, TOML and a
tarball, which lost because three decoders behind a trait means three test
doubles and a trait that grows with every format (from
docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a caller needs
streaming in place of bytes (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-001` in `docs/spec/net.md`.

## REQ-1802

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A module or registry request MUST be bounded by a timeout covering the whole
exchange, from the DNS lookup to the last byte of the body, 30 seconds by
default, which is what `v0.1.0` gives its module loaders.

A shell hook that triggers a resolution is otherwise a hang with no output (from
docs/spec/net.md, high). The alternative was no timeout, as a bare `http.Client`
would have, which lost because a shell hook that triggers a resolution becomes a
hang with no output (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-NET-002` in `docs/spec/net.md`.

Reworded during onboarding from the failure-path research to say which bound it
is; the shipped `RealHttp` sets the `ureq` global timeout, which is end to end
(from crates/meowctl-net/src/real.rs:40-51, high). A download gets its own
bound: REQ-2872 for `ctx.download` and REQ-3572 for `self-update`, because
`v0.1.0` gave neither the 30 seconds its loaders had (from
`git show v0.1.0:internal/ctx/methods.go` line 840 and
`v0.1.0:internal/cli/selfupdate.go` line 44, high).

## REQ-1803

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`RealHttp` MUST refuse a URL whose scheme is not `https`.

`v0.1.0` accepts whatever string the index hands it, so a registry index could
downgrade a module fetch to plaintext by writing one `source` template; see
REQ-2413 (from docs/spec/net.md, high). The alternative was to fetch whatever
scheme the URL names, as `v0.1.0` does, which lost because one `source` template
in a registry index would silently downgrade every module fetch to plaintext
(from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a module
has to be served from a host without TLS (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-NET-003` in `docs/spec/net.md`, its first obligation.

## REQ-1804

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A response whose status is not 200 MUST fail.

`v0.1.0` does this and the code is what tells a missing module from a
rate-limited one (from docs/spec/net.md, high). The alternative was to treat any
response as the body, which lost because a 404 page would be extracted as a
tarball (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-NET-004` in `docs/spec/net.md`, its first obligation.

## REQ-1805

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`Http` MUST NOT follow a redirect to a non-`https` URL.

A redirect is the other way a plaintext fetch happens, and it is not visible in
the URL a caller passed (from docs/spec/net.md, high). This and REQ-1803 are one
setting on the client: a caller can check the URL it passed and cannot check
where a redirect goes, so the rule lives below the call (from docs/spec/net.md,
high). The alternative was to follow redirects wherever they lead, which lost
because a redirect to `http` is a plaintext fetch that is not visible in the URL
the caller passed (from docs/design/0.2.0-requirement-tradeoffs.md, high). The
trade-off table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Only ureq's per-hop `https_only` check holds this today, and no test would
notice if the setting were removed; the evidence still missing is a test in
`crates/meowctl-net/src/real.rs` asserting that the client is configured
`https_only` (from crates/meowctl-net/src/real.rs:41-47 and :133-147, high).

Migrated from `R-NET-005` in `docs/spec/net.md`.

## REQ-1806

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A response body MUST be bounded at 64 MiB.

`v0.1.0` calls `io.ReadAll` on every response, so a server that streams forever
is an out-of-memory kill with no message (from docs/spec/net.md, high). The
bound is a number rather than a judgement, and 64 MiB is two orders of magnitude
above the largest module published (from docs/spec/net.md, high). The
alternative was to read the body to the end, as `io.ReadAll` does, which lost
because a server that streams forever is an out-of-memory kill with no message
(from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a module
legitimately exceeds the bound (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-006` in `docs/spec/net.md`, its first obligation.

## REQ-1810

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The error MUST distinguish four cases that a request can reach: the URL was
refused before any request, the host could not be reached, the server answered
with a status, and the body could not be read.

A fifth, the refusal REQ-1814 produces, is not one of them because no request
happened (from docs/spec/net.md, high). REQ-2460 requires a module resolution to
say which of these happened, and it can only say it if this trait reports it
(from docs/spec/net.md, high). The alternative was one error for every failure,
which lost because REQ-2460 requires naming which of the four happened, and it
can only report what it is told (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-010` in `docs/spec/net.md`.

## REQ-1811

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

An error MUST carry the URL it is about.

A resolution fetches an index, a tarball, and a commit; an error that says only
"connection refused" does not say which (from docs/spec/net.md, high). The
alternative was to report the failure without the URL, which lost for the same
reason (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-NET-011` in `docs/spec/net.md`.

## REQ-1812

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`RealHttp` MUST perform the request.

The alternative was a real implementation only, which lost because every test
would then need a server, which is the shape `v0.1.0`'s loader tests have (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-012` in `docs/spec/net.md`.

## REQ-1813

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ScriptedHttp` MUST answer from a table of URL to response.

A test that silently gets nothing back passes for the wrong reason (from
docs/spec/net.md, high). The alternative was to return empty bytes for an
unknown URL, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-013` in `docs/spec/net.md`, its first obligation.

## REQ-1814

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`OfflineHttp` MUST fail every request with the offline error.

It is how REQ-2443 is proved: a resolution that completes against `OfflineHttp`
made no network call, and no assertion about call counts can be forgotten (from
docs/spec/net.md, high). The alternative was to assert on a request counter,
which lost because a counter assertion can be left out of a test, while an
implementation that cannot make a request cannot be forgotten (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-014` in `docs/spec/net.md`, its first obligation.

## REQ-1900

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`RealHttp` MUST say so rather than attempting the request when it refuses a URL
whose scheme is not `https`.

`v0.1.0` accepts whatever string the index hands it, so a registry index could
downgrade a module fetch to plaintext by writing one `source` template; see
REQ-2413 (from docs/spec/net.md, high). The alternative was to fetch whatever
scheme the URL names, as `v0.1.0` does, which lost because one `source` template
in a registry index would silently downgrade every module fetch to plaintext
(from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a module
has to be served from a host without TLS (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The choice is argued at
length in `docs/design/0.2.0-decisions.md` (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-NET-003` in `docs/spec/net.md`, its second obligation.

## REQ-1901

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

The error for a response whose status is not 200 MUST carry the code.

`v0.1.0` does this and the code is what tells a missing module from a
rate-limited one (from docs/spec/net.md, high). The alternative was to treat any
response as the body, which lost because a 404 page would be extracted as a
tarball (from docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off
table names nothing that would reverse it (from
docs/design/0.2.0-requirement-tradeoffs.md, high).

Migrated from `R-NET-004` in `docs/spec/net.md`, its second obligation.

## REQ-1902

- class: non-functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

A body that exceeds the bound MUST fail rather than being truncated.

`v0.1.0` calls `io.ReadAll` on every response, so a server that streams forever
is an out-of-memory kill with no message (from docs/spec/net.md, high). The
bound is a number rather than a judgement, and 64 MiB is two orders of magnitude
above the largest module published (from docs/spec/net.md, high). The
alternative was to read the body to the end, as `io.ReadAll` does, which lost
because a server that streams forever is an out-of-memory kill with no message
(from docs/design/0.2.0-requirement-tradeoffs.md, high). Revisit it if a module
legitimately exceeds the bound (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-006` in `docs/spec/net.md`, its second obligation.

## REQ-1903

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ScriptedHttp` MUST record the requests it was given in order.

A test that silently gets nothing back passes for the wrong reason (from
docs/spec/net.md, high). The alternative was to return empty bytes for an
unknown URL, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-013` in `docs/spec/net.md`, its second obligation.

## REQ-1904

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`ScriptedHttp` MUST fail a URL that is not in the table rather than returning
empty bytes.

A test that silently gets nothing back passes for the wrong reason (from
docs/spec/net.md, high). The alternative was to return empty bytes for an
unknown URL, which lost for that reason (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-013` in `docs/spec/net.md`, its third obligation.

## REQ-1905

- class: functional
- status: approved
- revised: 2026-09-27
- elaborates:
- verification: behavioural

`OfflineHttp` MUST make no request.

It is how REQ-2443 is proved: a resolution that completes against `OfflineHttp`
made no network call, and no assertion about call counts can be forgotten (from
docs/spec/net.md, high). The alternative was to assert on a request counter,
which lost because a counter assertion can be left out of a test, while an
implementation that cannot make a request cannot be forgotten (from
docs/design/0.2.0-requirement-tradeoffs.md, high). The trade-off table names
nothing that would reverse it (from docs/design/0.2.0-requirement-tradeoffs.md,
high).

Migrated from `R-NET-014` in `docs/spec/net.md`, its second obligation.
