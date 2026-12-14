# gateway: vision

Gateway is for a participant whose mods reach services that need the participant's identity: it
sends those mods' requests and adds the credential from the participant's vault, unlike a mod that
holds the key itself.

## Why

A mod that needs an identity to reach a service should not hold the key. The host grants plain
network access, without any identity or credentials, to the mods the participant allows. Adding
an identity to a request is a mod's work: the gateway reads the credential from the vault, through
the participant's configuration of which host gets which header with which key. Other mods use
the gateway to reach the network with identification.

So the gateway sends HTTPS requests for the mods that call it, adds the credential from the vault,
and hands the answer back. The calling mod never reads the key.

## Goals

- **V1 The key stays out of the mod.** A maker's mod reaches a service with the participant's key
  and never reads the key.
- **V2 The participant decides the reach.** At each mod's install the participant sees which hosts
  it asks the gateway to reach, and the gateway sends it to no other host.
- **V3 Credentials configured once.** The participant sets, on the gateway's page, which header
  with which keys of the vault goes to which host.
- **V4 Makers build without real secrets.** A maker builds and previews a mod that sends through
  the gateway against a scripted stand-in, never a real vault or a real host.

## Non-goals

- **VB1** Never a credential in an item, an error, a log or a page.
- **VB2** Never a request to a host that the caller's approved scope does not name.
- **VB3** Never a store of secrets: values come from a vault at each use.
- **VB4** Never one vendor's protocol: requests are standard web requests.

## Priorities

1. A participant's mod sends to a service through the gateway with the participant's key, only to
   the hosts the participant approved for it; makers build against a scripted stand-in (V1, V2,
   V3, V4).
2. The judge of the decision-making models sends through the gateway, so the host keeps no
   account of its own for it (V1).

## Success

- A participant keeps a key in the vault and sets a route for a host on the gateway's page; a mod
  that was approved for that host reaches it with the credential added, and never receives the
  credential. The same mod is refused a host it was not approved for, and refused when it sets a
  credential header itself.
- A maker previews a mod that sends through the gateway, and no real vault or host is reached.

## Later

- Kinds of credential beyond one header per host, such as keys in the query string, request
  signing and refreshed tokens: later kinds of route, or other gateways the participant picks.
