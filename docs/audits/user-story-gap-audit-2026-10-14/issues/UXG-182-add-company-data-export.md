# UXG-182 — Add company data export

| Surface | Severity | Type | Stories |
|---|---|---|---|
| Company | medium | missing-function | US-098 |

## Problem

No route or UI exports a company's charter, documents, decisions, receipts or settings.

## Evidence

- `crates/restless-owner/src/owner_documents.rs:96` and web/src/lib/model/sharing.ts:47 are the only exports

## Suggested direction

"Export company" producing an archive of files and the governance record.

_Audit finding only — not implemented. Status lives in the checklist in [`../README.md`](../README.md)._

## Resolution

`restless company export <company> <file>` writes one restorable archive of a single company
(settings, its database, its Authority rows, spend history, computer files, kept files and tool
data, plus the names of every secret and old-install integration it uses). `restless company
import <file> [--as <name>]` adds it to another install beside its other companies. See
[`docs/self-hosting.md`](../../../self-hosting.md#move-a-company-between-installs).
