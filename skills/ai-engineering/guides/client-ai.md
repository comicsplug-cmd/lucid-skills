---
id: client-ai
component: client-ai
domain: ai-engineering
summary: Detect the model's availability at runtime and keep a path that completes the task with no model at all.
load_when: Running a model in the browser or on device — "does this work offline, and what happens on a browser without the API".
bends_when: the device has no accelerator and the weights must download — the fallback is then the only path, and the one tested least
sources: [chrome-ai, anthropic-docs, simonwillison]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**Availability is a runtime fact, not a browser name.** A user-agent string cannot tell you whether weights are installed, downloadable or blocked on this device. → Ask the platform for the tri-state and branch on the answer.

**Weights are a download the user has to agree to.** Hundreds of megabytes spent on page load are spent from someone else's data allowance. → Put the download behind an explicit action with progress and cancellation.

**The no-model path is the one a new user sees first.** A device without an accelerator never reaches the local path, so the fallback is the default experience. → Make the plain control complete the task and test it as the primary path.

**Local inference shares the page's budget.** The model and the interface compete for the same CPU and GPU. → Cap prompt length, output length and concurrency before the page starts to stutter.

## What good looks like

The feature works where a local model exists and degrades to a server call or a plain control where it does not. The decision is made from a runtime availability check, not a user-agent string. The download is something the user asked for and can cancel.

## How to

1. Ask the platform, not the browser. `LanguageModel.availability()` returns a tri-state — available, downloadable, unavailable — and only the first means you can call it now.
2. Put the download behind an explicit action. The weights are hundreds of megabytes; starting them on page load spends the user's data allowance without consent.
3. Show progress and allow cancellation. A silent 400MB download looks like a hung page.
4. Cap the work: short prompts, capped output, one request at a time. Local inference competes with the page for the same CPU and GPU.
5. Keep on-device prompts short and structured. A small model degrades quickly with long instructions, and few-shot examples beat prose explanation.
6. Design three tiers — local model, server model, no-AI path — and make the third one complete the task. A feature that only works with a model is a feature with an availability bug.
7. Treat local output as untrusted. It can be wrong, and it is not a security boundary: text from a page can steer it.

## Worked example

```js
const a = await LanguageModel.availability();
if (a === 'available') return runLocal(prompt);
if (a === 'downloadable' && userOptedIn) return downloadThenRun(prompt);
return runServer(prompt);          // same interface, different latency and cost
```

The caller sees one function; the tier is an implementation detail.

## Variations

- **WebGPU versus WASM** backends differ by an order of magnitude in throughput; the availability check should include the backend you need.
- **Extension and WebView contexts** expose different APIs — an extension page and a tab do not share the same model instance.
- **Privacy-sensitive text** (medical notes, drafts) is the strongest argument for local: nothing leaves the device, which changes the compliance story rather than the cost story.
- **Model updates** change weights without a deploy on your side, so re-test the prompt on a version change the same way you would on a server model upgrade.

## Where this bends

Assumes an accelerator on the device. Without one the weights download before the first token, so the fallback is the only path a new user sees — and the one tested least. `chrome-ai`

## Signals you got it wrong

- Sniffing `navigator.userAgent` to decide whether a model exists.
- A download that starts on first paint, before the user has done anything.
- A prompt copied verbatim from the server path, three times too long for the local model.
- An empty panel where the local model is unavailable, with no fallback and no message.
- Local model output written to the DOM without the same escaping the server path uses.
