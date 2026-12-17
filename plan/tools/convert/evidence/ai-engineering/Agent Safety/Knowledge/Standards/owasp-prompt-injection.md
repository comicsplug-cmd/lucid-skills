---
type: knowledge
kind: standard
url: https://genai.owasp.org/llmrisk/llm01-prompt-injection/
---

# OWASP: LLM01 Prompt Injection

Prompt injection manipulates model behaviour through untrusted input; prevention needs layers.

<https://genai.owasp.org/llmrisk/llm01-prompt-injection/>

## Locator

> A Prompt Injection Vulnerability occurs when user prompts alter the LLM’s behavior or output in unintended ways.
> — LLM01:2025 Prompt Injection, OWASP Gen AI Security Project

> Developers can build safeguards into system prompts and input handling to help mitigate prompt injection attacks, but effective prevention of jailbreaking requires ongoing updates to the model’s training and safety mechanisms.
> — LLM01:2025 Prompt Injection, OWASP Gen AI Security Project

> Scenario #1: Direct Injection An attacker injects a prompt into a customer support chatbot, instructing it to ignore previous guidelines, query private data stores, and send emails, leading to unauthorized access and privilege escalation.
> — LLM01:2025 Prompt Injection, OWASP Gen AI Security Project

> While techniques like Retrieval Augmented Generation (RAG) and fine-tuning aim to make LLM outputs more relevant and accurate, research shows that they do not fully mitigate prompt injection vulnerabilities.
> — LLM01:2025 Prompt Injection, OWASP Gen AI Security Project

Cited by [Agent Safety](../../Agent Safety.md).
