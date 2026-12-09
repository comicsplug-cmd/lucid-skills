---
id: file-transfers
component: file-transfers
domain: backend
summary: Move bytes through object storage with a signed URL, and keep the request path out of the data path.
load_when: Adding upload or download to an API — "the 200MB upload times out and the request body is buffered in memory".
bends_when: the bucket is public — the signed URL is then a convenience, not a control
sources: [rfc7578, husseinnasser]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## Principles

**Bytes should not pass through the process that authorises them.** Proxying a large upload consumes a connection and the application's memory for work that storage does better. → Issue a scoped URL and let the client transfer directly to storage.

**A limit enforced after transfer has already been paid for.** Bandwidth and memory are spent before application code sees the first byte. → Put size and type constraints in the signed policy so storage refuses the transfer at the door.

**A declared content type is a claim from the uploader.** The header describes what the client says it sent, not what it sent. → Verify by magic bytes and checksum at confirmation, when the bytes exist.

**A signature is only a control where the storage is private.** On a public bucket the object is reachable by its key whether or not the URL was signed. → Classify the bucket before treating the URL as authorisation.

## What good looks like

The API issues a short-lived signed URL and the client transfers directly to storage. The application server never holds the bytes. Limits are enforced before the transfer starts, and a failed upload can resume rather than restart.

## How to

1. Split the flow: the client asks the API for a target, the API authorises and returns a presigned URL, the client uploads to storage, then confirms. The API server stays out of the data path.
2. Enforce the limit at signing time — content length and content type in the signed policy — not after the bytes arrive. A limit checked after upload is a limit that already cost you the bandwidth.
3. Use `multipart/form-data` (RFC 7578) only for small forms; for anything large, a presigned `PUT` or multipart upload with part-level retry.
4. Set an expiry on the signed URL measured in minutes, and scope it to one key, one method and one content type.
5. Validate on confirmation: size, content type by magic bytes rather than the header, and a checksum the client computed. A declared `image/png` is a claim, not a fact.
6. Generate download URLs the same way, with a short expiry, rather than proxying bytes through the application.
7. Scan asynchronously and quarantine — the file exists before the scan finishes, so the state machine needs a `pending` state the UI can render.

## Worked example

```
POST /files        → 201 {upload_url, key, expires_in: 300}
PUT  {upload_url}  → storage, direct from the client
POST /files/{key}/complete → 202 {status: "scanning"}
```

## Variations

- **Resumable uploads** suit mobile and large files; the protocol is part numbering plus a list of received parts.
- **Streaming through the server** is right when the bytes must be transformed or authorised per chunk, and it costs a connection per transfer.
- **Content-Disposition** controls inline versus download; a user-supplied filename in that header is a header-injection vector.
- **Direct-to-CDN downloads** need signed cookies or tokens rather than per-request URLs when a page loads many assets.

## Where this bends

Assumes the signed URL is the control. On a public bucket it is a convenience, and the object is readable by anyone who guesses. `rfc7578`

## Signals you got it wrong

- The request body buffered in memory, and an out-of-memory crash on a large upload.
- A size limit enforced in application code after the upload completed.
- A signed URL valid for 24 hours, forwarded in an email.
- Content type trusted from the `Content-Type` header.
- Files served from the application domain with the user's original filename.
