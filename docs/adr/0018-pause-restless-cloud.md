# ADR 0018 — Pause Restless Cloud

**Status:** Accepted

**Date:** 8 December 2026

## Context

Restless Cloud, the hosted version at `app.restless.run` (served on `restless.run` since Cloud's
ADR 0011), has almost no use outside the owner. Only one company plane exists, and it is the owner's.
Sign-ups are already invite-only.

The core experience has to work first. The owner's own feedback is that Restless feels like a worse
Claude: every hop from Exec to a lead to Staff adds time while the owner sees less of the work, and
the owner still does the scheduling, checking and remembering by hand. The evidence is in
[`docs/specs/owner-interaction.md`](../specs/owner-interaction.md): ten months of the owner's Claude
Code and Codex records, and the replay of 94 real owner messages. Hosting a product that loses to one
agent does not help, and keeping Cloud releasable costs a second release chain, servers and paid
services.

## Decision

Pause Restless Cloud and put the time into Core.

- **Sign-ups stay frozen.** Cloud was already invite-only; no new invites go out.
- **No more Cloud releases.** `cloud-release.sh` and `publish-deployment.sh` stop being part of a
  release.
- **The owner's three Cloud companies move to their local Core.** This needs a new per-company export
  and import: the existing export (`company_lifecycle.rs`) builds a zip of the charter, settings,
  governance record and computer files, but nothing reads one back into another install. Each move
  is checked on the local Core before the Cloud copy is retired.
- **Final backups are kept.** A Hetzner snapshot of the plane host is taken and kept before
  anything is shut down.
- **Cloud servers and paid services shut down** after the companies are moved and the backups are
  checked.
- **The `restless-cloud` repository is archived**, read-only, once the site has a home that does not
  depend on it (it holds the site source today).
- **`restless.run` stays up for Core.** The site says to run Restless on your own machine, and one
  sentence says hosted Restless is paused while Core gets better. The install path
  (`restless.run/install`, the registry Worker and R2) stays, because Core installs from it. The
  Cloud edge router in front of `restless.run` keeps passing site paths to the site until the address
  points at the site directly.

## Consequences

- A release is Core only: `core-release.sh` and the registry.
- Cloud-only code in Core stays for now: the hosted model relay, the network-mode owner entry
  (ADR 0007) and the Cloud identity tables (ADR 0012). It is reviewed for purge later under LLM_CURE
  frame 3, by looking at which paths no company exercised, not by taste.
- ADR 0006 (Cloud owns the public surface) still describes where the site source lives, until the
  repository is archived and the site moves.
- The hosted waitlist is closed. The emails people sent stay in the owner's mailbox, as the site's
  privacy notice says.

## Revisit when

At least 5 owners other than the founder have run Restless Core for a month, kept using it, and asked
for hosting.
