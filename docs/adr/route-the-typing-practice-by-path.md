---
date: 2026-12-14
status: accepted
---

# Route the typing practice by path

## Context

The tailnet policy already grants family devices port 443 on the Pi.
The [family site decision](serve-family-sites-through-tailnet.md) gives the study player the root and routes other services by path.
The `/ndl/` service already uses such a route.

## Decision

`just typing-serve` mounts `/typing/` on port 443 and proxies to `http://127.0.0.1:8094/typing`.
Serve strips the mount path before forwarding, so the target restores the prefix that the app serves under.
[Serve path specification](https://tailscale.com/docs/reference/tailscale-cli/serve#use-https-and-http-servers) · [Serve proxy implementation](https://github.com/tailscale/tailscale/blob/v1.104.5/ipn/ipnlocal/serve.go#L1271-L1286)

## Alternatives

The root route would displace the study player and its entry point checks.
A separate HTTPS port needs a tailnet policy change.

## Consequences

The private host configuration doesn't plan, back up, or check the route, as with the study and `/ndl/` routes.
The family address is `/typing/` on the Pi's HTTPS name.
Reconsider if the host configuration gains path routes.

## Confirmation

`tailscale serve status` lists `/typing/` beside the earlier mounts, and a tailnet device opens the practice.
