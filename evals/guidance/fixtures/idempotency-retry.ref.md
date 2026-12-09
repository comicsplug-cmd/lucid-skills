# Calibration: a good answer

The charge is duplicated because the retry is treated as a new request. Make the
request carry a client-generated idempotency key, and make the key the identity
of the request, so a repeat resolves to the original result.

- The client supplies an idempotency key with every attempt.
- Put keys in a shared store that every instance reaches, and make the write atomic.
- Store the response with the key: status and body after completion, and return
  409 while the attempt is in flight.
- Store a fingerprint of the payload and reject a same key with a different body
  as a client bug.

The test: send the same request twice and confirm one charge and one stored
response.

Guidance: `backend/Idempotency`.
