---
date: 2026-12-14
status: proposed
---

# Give the typing practice the family HTTPS root

## Context

The tailnet policy already grants family devices port 443 on the Pi.
The [family site decision](serve-family-sites-through-tailnet.md) shares that port and routes services by path.
The study player holds no route there today, and a manual `/ndl/` route keeps its prefix in the proxy target.
The private host configuration manages one root handler per port, with planning, backup, and checks.

## Decision

The host configuration routes the root of port 443 to `http://127.0.0.1:8094`.
The app serves everything under `/typing/`, redirects `/` there, and answers 404 outside the prefix.
More specific Serve paths such as `/ndl/` keep precedence.

## Alternatives

A `/typing/` path route leaves the root free, but the host configuration can't manage it without new path support.
A separate HTTPS port needs a tailnet policy change.

## Consequences

The study player needs a path route such as `/study/`.
The app's prefix keeps every address unchanged if a path route replaces the root later.
Reconsider when another family service needs the root.

## Confirmation

The host plan adds only the root handler, the host check passes, `/ndl/` answers as before, and a tailnet device opens `/typing/`.
