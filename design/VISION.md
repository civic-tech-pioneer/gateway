# gateway: vision

Gateway is for a participant whose mods reach services that need the participant's identity: it
lets those mods reach the services as the participant without ever holding the participant's key,
unlike a mod that holds the key itself.

## Why

A mod that needs the participant's identity to reach a service would otherwise hold their key,
and the participant could not see or limit where the key goes. Adding the participant's identity
is the gateway's work, set up by the participant once; other mods use it to reach services as the
participant, and never read the key.

## Goals

- **V1 The key stays out of the mod.** A maker's mod reaches a service with the participant's key
  and never reads the key.
- **V2 The participant decides the reach.** The participant decides which services each mod may
  reach through the gateway, and the mod reaches no other.
- **V3 Identities set up once.** The participant sets up once which of their keys each service
  receives.
- **V4 Makers build without real secrets.** A maker builds and previews a mod that reaches
  services through the gateway, without reaching any real service or any participant's key.

## Non-goals

- **VB1** Never a credential shown to a mod, in an error, a log or on a page.
- **VB2** Never a request to a host that the caller's approved scope does not name.
- **VB3** Never a store of secrets: values come from a vault at each use.
- **VB4** Never one vendor's protocol: requests are standard web requests.

## Priorities

1. A participant's mod reaches a service as the participant, only where the participant approved
   it; makers build without real keys or services (V1, V2, V3, V4).
2. Every service a mod reaches sees the participant's own identity, never one the participant did
   not set up (V1, V3).

## Success

- A participant keeps a key and sets up which service receives it; a mod approved for that
  service reaches it as the participant and never receives the key. The same mod is refused a
  service it was not approved for, and refused when it sends its own credential.
- A maker previews a mod that reaches a service through the gateway, and no real key or service
  is reached.

## Later

- Services that need more than a fixed key to identify the participant, through later kinds of
  set-up or other gateways the participant picks.
