#!/usr/bin/env python3
"""Write curated, locator-quoted knowledge notes into the repo evidence dir for ai-engineering.

Every quote is verified as a normalized substring of the fetched source text in
/tmp/fetch_ai-engineering/<id>.txt (fetched with 2s pacing + retries via evidence.fetch).
"""
import os
import re
import shutil
import sys

REPO = os.path.expanduser("~/lucid-skills-v4")
BASE = os.path.join(REPO, "plan/tools/convert/evidence/ai-engineering")
FETCH = "/tmp/fetch_ai-engineering"

# canonical note id -> fetched file stem
FETCH_ALIAS = {
    "owasp-prompt-injection": "owasp-llm01",
    "mcp-security-best-practices": "mcp-security",
    "anthropic-building-effective-agents": "anthropic-agents",
    "otel-semantic-conventions": "otel-semconv-core",
    "otel-genai-semconv": "otel-genai-readme",
    "langfuse-docs": "langfuse-docs-md",
    "ollama": "ollama-github",
    "chrome-built-in-ai": "chrome-ai",
    "lost-in-the-middle": "lost-middle",
    "anthropic-context-engineering": "anthropic-context-eng",
    "anthropic-prompt-caching": "anthropic-prompt-caching-md",
    "anthropic-pricing": "anthropic-pricing-docs",
    "openai-pricing": "openai-pricing-docs",
    "hamel-husain-evals": "hamel-evals",
    "llm-as-judge": "llm-judge",
    "anthropic-evals": "anthropic-evals-md",
    "anthropic-memory-tool": "anthropic-memory-tool-md",
    "langgraph": "langgraph-github",
    "mem0": "mem0-introduction",
    "openai-prompt-engineering": "openai-prompt-eng",
    "temporal-durable-execution": "temporal-durable-md",
    "anthropic-contextual-retrieval": "contextual-retrieval",
    "pinecone-rerankers": "pinecone-rerank",
    "openai-structured-outputs": "openai-structured",
    "anthropic-structured-outputs": "anthropic-structured-md",
    "outlines": "outlines-github",
    "guidance": "guidance-github",
    "anthropic-prompting-best-practices": "anthropic-prompting-best-md2",
    "anthropic-prompt-eng-overview": "anthropic-prompt-eng-md",
    "anthropic-writing-tools": "writing-tools",
}

# component -> [(id, kind, url, title, summary, [(quote, locator), ...])]
NOTES = {
"Agent Safety": [
 ("owasp-prompt-injection", "standard", "https://genai.owasp.org/llmrisk/llm01-prompt-injection/",
  "OWASP: LLM01 Prompt Injection",
  "Prompt injection manipulates model behaviour through untrusted input; prevention needs layers.",
  [
   ("""A Prompt Injection Vulnerability occurs when user prompts alter the LLM’s behavior or output in unintended ways.""",
    """LLM01:2025 Prompt Injection, OWASP Gen AI Security Project"""),
   ("""Developers can build safeguards into system prompts and input handling to help mitigate prompt injection attacks, but effective prevention of jailbreaking requires ongoing updates to the model’s training and safety mechanisms.""",
    """LLM01:2025 Prompt Injection, OWASP Gen AI Security Project"""),
   ("""Scenario #1: Direct Injection An attacker injects a prompt into a customer support chatbot, instructing it to ignore previous guidelines, query private data stores, and send emails, leading to unauthorized access and privilege escalation.""",
    """LLM01:2025 Prompt Injection, OWASP Gen AI Security Project"""),
   ("""While techniques like Retrieval Augmented Generation (RAG) and fine-tuning aim to make LLM outputs more relevant and accurate, research shows that they do not fully mitigate prompt injection vulnerabilities.""",
    """LLM01:2025 Prompt Injection, OWASP Gen AI Security Project"""),
  ]),
 ("mcp-security-best-practices", "standard", "https://modelcontextprotocol.io/specification/2025-06-18/basic/security_best_practices",
  "MCP: Security Best Practices",
  "OAuth, token handling and scope risks for MCP servers and proxies.",
  [
   ("""Use principle of least privilege for proxy process permissions""",
    """Security Best Practices, Model Context Protocol"""),
   ("""“Token passthrough” is an anti-pattern where an MCP server accepts tokens from an MCP client without validating that the tokens were properly issued to the MCP server and passes them through to the downstream API.""",
    """Token Passthrough, MCP Security Best Practices"""),
   ("""Attackers can exploit MCP proxy servers that connect to third-party APIs, creating “ confused deputy ” vulnerabilities.""",
    """Confused Deputy Problem, MCP Security Best Practices"""),
   ("""Poor scope design increases token compromise impact, elevates user friction, and obscures audit trails.""",
    """Scope Minimization, MCP Security Best Practices"""),
  ]),
 ("anthropic-building-effective-agents", "practitioner", "https://www.anthropic.com/engineering/building-effective-agents",
  "Anthropic: Building Effective Agents",
  "Agent design guidance: simplest solution, stopping conditions, workflows and human checkpoints.",
  [
   ("""When building applications with LLMs, we recommend finding the simplest solution possible, and only increasing complexity when needed.""",
    """Building Effective Agents, Anthropic"""),
   ("""The task often terminates upon completion, but it’s also common to include stopping conditions (such as a maximum number of iterations) to maintain control.""",
    """Building Effective Agents, Anthropic"""),
   ("""Agentic systems often trade latency and cost for better task performance, and you should consider when this tradeoff makes sense.""",
    """Building Effective Agents, Anthropic"""),
  ]),
],
"Agent Tracing": [
 ("otel-semantic-conventions", "standard", "https://opentelemetry.io/docs/specs/semconv/",
  "OpenTelemetry: Semantic Conventions",
  "Common span names, kinds, attributes, and units so telemetry correlates across tools.",
  [
   ("""The Semantic Conventions specify among other things span names and kind, metric instruments and units as well as attribute names, types, meaning and valid values.""",
    """Semantic Conventions, OpenTelemetry"""),
  ]),
 ("otel-genai-semconv", "standard", "https://github.com/open-telemetry/semantic-conventions-genai",
  "OpenTelemetry: GenAI Semantic Conventions",
  "GenAI-specific spans, metrics and events for model clients and MCP.",
  [
   ("""Semantic Conventions for Generative AI (GenAI), including spans, metrics, and events for GenAI clients, MCP (Model Context Protocol), and provider-specific conventions (OpenAI, etc.).""",
    """OpenTelemetry GenAI Semantic Conventions"""),
  ]),
 ("langfuse-docs", "standard", "https://langfuse.com/docs",
  "Langfuse: Documentation",
  "Tracing, sessions, timeline latency debugging and dashboards for LLM applications.",
  [
   ("""Traces include all LLM and non-LLM calls, including retrieval, embedding, API calls, and more""",
    """Overview, Langfuse Docs"""),
   ("""See quality, cost, and latency metrics in the dashboard to monitor your LLM application.""",
    """Overview, Langfuse Docs"""),
   ("""Debug latency issues by inspecting the timeline view.""",
    """Trace Details, Langfuse Docs"""),
  ]),
],
"Client AI": [
 ("web-llm", "practitioner", "https://webllm.mlc.ai/",
  "WebLLM: High-Performance In-Browser LLM Inference",
  "Runs models in the browser with WebGPU, avoiding server-side processing.",
  [
   ("""WebLLM is a high-performance, in-browser language model inference engine that leverages WebGPU for hardware acceleration, enabling powerful LLM operations directly within web browsers without server-side processing.""",
    """Overview, WebLLM"""),
   ("""we could offer support for client personal AI models with the benefit of cost reduction, enhancement for personalization and privacy protection.""",
    """Overview, WebLLM"""),
  ]),
 ("ollama", "standard", "https://github.com/ollama/ollama",
  "Ollama: Run Large Language Models",
  "Local or cloud open-model runtime with a REST API on localhost.",
  [
   ("""Access the latest releases locally or in the cloud with complete privacy.""",
    """ollama/ollama README"""),
   ("""Ollama has a REST API for running and managing models.""",
    """ollama/ollama README"""),
  ]),
 ("chrome-built-in-ai", "standard", "https://developer.chrome.com/docs/ai/built-in",
  "Chrome: Built-in AI",
  "Browser-managed models, model download UX, and hybrid cloud fallback.",
  [
   ("""With built-in AI, your browser provides and manages foundation and expert models.""",
    """Built-in AI, Chrome for Developers"""),
   ("""Let the user know when the model is downloading and when it's ready to be used.""",
    """Inform users of model download, Chrome for Developers"""),
   ("""Use Firebase AI Logic with your AI apps for a cloud fallback for client-side AI.""",
    """Built-in AI, Chrome for Developers"""),
  ]),
],
"Context Budget": [
 ("lost-in-the-middle", "practitioner", "https://arxiv.org/abs/2307.03172",
  "Lost in the Middle: How Language Models Use Long Contexts",
  "Models use relevant information at the start or end of long context better than the middle.",
  [
   ("""In particular, we observe that performance is often highest when relevant information occurs at the beginning or end of the input context, and significantly degrades when models must access relevant information in the middle of long contexts, even for explicitly long-context models.""",
    """Lost in the Middle (Liu et al., 2023), Abstract"""),
  ]),
 ("anthropic-context-engineering", "practitioner", "https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents",
  "Anthropic: Effective Context Engineering for AI Agents",
  "Context is a finite attention budget; context rot worsens recall as tokens grow.",
  [
   ("""Context, therefore, must be treated as a finite resource with diminishing marginal returns.""",
    """Effective Context Engineering for AI Agents, Anthropic"""),
   ("""as the number of tokens in the context window increases, the model’s ability to accurately recall information from that context decreases.""",
    """Effective Context Engineering for AI Agents, Anthropic"""),
   ("""good context engineering means finding the smallest possible set of high-signal tokens that maximize the likelihood of some desired outcome.""",
    """Effective Context Engineering for AI Agents, Anthropic"""),
  ]),
 ("anthropic-prompt-caching", "standard", "https://platform.claude.com/docs/en/build-with-claude/prompt-caching",
  "Claude Docs: Prompt Caching",
  "Caching reuses prompt prefixes to cut processing time and cost; writes carry a premium.",
  [
   ("""Prompt caching optimizes your API usage by letting the API resume from specific prefixes in your prompts.""",
    """Prompt caching, Claude Docs"""),
   ("""This significantly reduces processing time and costs for repetitive tasks or prompts with consistent elements.""",
    """Prompt caching, Claude Docs"""),
   ("""Cache write tokens with a 5-minute TTL are 1.25 times the base input tokens price.""",
    """Pricing, Prompt caching, Claude Docs"""),
  ]),
],
"Cost Latency": [
 ("anthropic-pricing", "standard", "https://platform.claude.com/docs/en/about-claude/pricing",
  "Claude Docs: Pricing",
  "Per-token pricing, prompt caching discounts, batch discounts and long-context rates.",
  [
   ("""Prompt caching reduces costs and latency by reusing previously processed portions of your prompt across API calls.""",
    """Prompt caching pricing, Claude Docs"""),
   ("""Instead of reprocessing the same large system prompt, document, or conversation history on every request, the API reads from cache at a fraction of the standard input price.""",
    """Prompt caching pricing, Claude Docs"""),
   ("""The Batch API allows asynchronous processing of large volumes of requests with a 50 percent discount on both input and output tokens.""",
    """Batch processing, Claude Docs"""),
   ("""(A 900k-token request is billed at the same per-token rate as a 9k-token request.)""",
    """Long context pricing, Claude Docs"""),
  ]),
 ("openai-pricing", "standard", "https://platform.openai.com/docs/pricing",
  "OpenAI API: Pricing",
  "Model prices are quoted per 1M tokens with separate input, output, cached and long-context rates.",
  [
   ("""Prices per 1M tokens.""",
    """Pricing, OpenAI API"""),
  ]),
 ("anthropic-building-effective-agents", "practitioner", "https://www.anthropic.com/engineering/building-effective-agents",
  "Anthropic: Building Effective Agents",
  "Agentic systems trade latency and cost for task performance.",
  [
   ("""Agentic systems often trade latency and cost for better task performance, and you should consider when this tradeoff makes sense.""",
    """Building Effective Agents, Anthropic"""),
  ]),
],
"Evaluation": [
 ("ragas", "standard", "https://docs.ragas.io/",
  "Ragas: Evaluation Framework for RAG",
  "Moves LLM evaluation from vibe checks to systematic evaluation loops with LLM-driven metrics.",
  [
   ("""Ragas is a library that helps you move from "vibe checks" to systematic evaluation loops for your AI applications.""",
    """Introduction, Ragas Docs"""),
   ("""Traditional evaluation metrics don't capture what matters for LLM applications.""",
    """Why Ragas?, Ragas Docs"""),
   ("""Ragas solves this by combining LLM-driven metrics with systematic experimentation to create a continuous improvement loop.""",
    """Why Ragas?, Ragas Docs"""),
  ]),
 ("hamel-husain-evals", "practitioner", "https://hamel.dev/blog/posts/evals/",
  "Hamel Husain: Your AI Product Needs Evals",
  "Track test results over time; raw judge agreement misleads on imbalanced classes.",
  [
   ("""In addition to tracking tests, you need to track the results of your tests over time so you can see if you are making progress.""",
    """Your AI Product Needs Evals, Hamel Husain"""),
   ("""using raw agreement is generally not recommended and can be misleading when classes are imbalanced""",
    """Your AI Product Needs Evals, Hamel Husain"""),
   ("""Instead, you should typically measure precision and recall separately""",
    """Your AI Product Needs Evals, Hamel Husain"""),
  ]),
 ("llm-as-judge", "practitioner", "https://arxiv.org/abs/2306.05685",
  "Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena",
  "LLM judges exhibit position, verbosity and self-enhancement biases yet can match human agreement.",
  [
   ("""We examine the usage and limitations of LLM-as-a-judge, including position, verbosity, and self-enhancement biases, as well as limited reasoning ability, and propose solutions to mitigate some of them.""",
    """Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena, Abstract"""),
   ("""Our results reveal that strong LLM judges like GPT-4 can match both controlled and crowdsourced human preferences well, achieving over 80% agreement, the same level of agreement between humans.""",
    """Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena, Abstract"""),
  ]),
 ("anthropic-evals", "standard", "https://platform.claude.com/docs/en/test-and-evaluate/develop-tests",
  "Claude Docs: Define Success Criteria and Build Evaluations",
  "Define measurable success criteria, automate grading, prefer volume of graded cases.",
  [
   ("""Building a successful LLM-based application starts with clearly defining your success criteria and then designing evaluations to measure performance against them.""",
    """Define success criteria and build evaluations, Claude Docs"""),
   ("""Structure questions to allow for automated grading (for example, multiple-choice, string match, code-graded, LLM-graded).""",
    """Define success criteria and build evaluations, Claude Docs"""),
   ("""More questions with slightly lower signal automated grading is better than fewer questions with high-quality human hand-graded evals.""",
    """Define success criteria and build evaluations, Claude Docs"""),
  ]),
],
"Guardrails": [
 ("nemo-guardrails", "standard", "https://docs.nvidia.com/nemo/guardrails/",
  "NVIDIA NeMo Guardrails",
  "Input, output, retrieval and tool-call checks for content safety, jailbreaks and injection.",
  [
   ("""Conversational applications apply input and output checks; retrieval-augmented generation (RAG) systems filter retrieved content and check answers against evidence.""",
    """Overview, NVIDIA NeMo Guardrails"""),
   ("""Use the library to declare what each agent may do and configure low-latency local rules and model-backed checks for jailbreaks, injected instructions, and unsafe tool calls.""",
    """Overview, NVIDIA NeMo Guardrails"""),
   ("""Content safety guardrails help ensure that both user inputs and LLM outputs are safe and appropriate.""",
    """Content Safety, NVIDIA NeMo Guardrails"""),
   ("""When you run checks independently, your application or agent harness uses the results to decide whether to continue.""",
    """Overview, NVIDIA NeMo Guardrails"""),
   ("""Use the LLM itself to check inputs and outputs for harmful content.""",
    """Content Safety, NVIDIA NeMo Guardrails"""),
  ]),
 ("owasp-prompt-injection", "standard", "https://genai.owasp.org/llmrisk/llm01-prompt-injection/",
  "OWASP: LLM01 Prompt Injection",
  "Prompt injection can steer models past guidelines; layered mitigations remain necessary.",
  [
   ("""Prompt Injection vulnerabilities exist in how models process prompts, and how input may force the model to incorrectly pass prompt data to other parts of the model, potentially causing them to violate guidelines, generate harmful content, enable unauthorized access, or influence critical decisions.""",
    """LLM01:2025 Prompt Injection, OWASP Gen AI Security Project"""),
   ("""While techniques like Retrieval Augmented Generation (RAG) and fine-tuning aim to make LLM outputs more relevant and accurate, research shows that they do not fully mitigate prompt injection vulnerabilities.""",
    """LLM01:2025 Prompt Injection, OWASP Gen AI Security Project"""),
  ]),
],
"Memory": [
 ("anthropic-memory-tool", "standard", "https://platform.claude.com/docs/en/agents-and-tools/tool-use/memory-tool",
  "Claude Docs: Memory Tool",
  "Client-side memory directory: just-in-time recall, expiration, path traversal protection.",
  [
   ("""The memory tool lets Claude store and retrieve information across conversations in a directory of memory files.""",
    """Memory tool, Claude Docs"""),
   ("""Memory supports just-in-time context retrieval. Rather than loading all relevant information up front, an agent records what it learns in memory files and reads them back on demand.""",
    """Memory tool, Claude Docs"""),
   ("""Periodically delete memory files that haven’t been accessed in a long time.""",
    """Memory expiration, Claude Docs"""),
   ("""Your implementation must validate every path in every command to prevent directory traversal attacks.""",
    """Path traversal protection, Claude Docs"""),
   ("""The `/memories` path is a prefix that your handler maps onto real storage, such as a per-user directory or keys in a database.""",
    """Memory tool, Claude Docs"""),
  ]),
 ("memgpt", "practitioner", "https://arxiv.org/abs/2310.08560",
  "MemGPT: Towards LLMs as Operating Systems",
  "Virtual context management moves data between memory tiers beyond the context window.",
  [
   ("""To enable using context beyond limited context windows, we propose virtual context management, a technique drawing inspiration from hierarchical memory systems in traditional operating systems that provide the appearance of large memory resources through data movement between fast and slow memory.""",
    """MemGPT, Abstract"""),
  ]),
 ("langgraph", "practitioner", "https://github.com/langchain-ai/langgraph",
  "LangGraph",
  "Low-level orchestration: durable execution, human-in-the-loop, short and long-term memory.",
  [
   ("""Comprehensive memory — Create truly stateful agents with both short-term working memory for ongoing reasoning and long-term persistent memory across sessions.""",
    """LangGraph README"""),
   ("""Durable execution — Build agents that persist through failures and can run for extended periods, automatically resuming from exactly where they left off.""",
    """LangGraph README"""),
   ("""Human-in-the-loop — Seamlessly incorporate human oversight by inspecting and modifying agent state at any point during execution.""",
    """LangGraph README"""),
  ]),
 ("mem0", "practitioner", "https://docs.mem0.ai/introduction",
  "Mem0: Introduction",
  "Long-term memory layer persisting across sessions, tools and runs.",
  [
   ("""Mem0 gives your AI agents long-term memory that persists across sessions, tools, and runs.""",
    """Mem0 Documentation"""),
  ]),
],
"Model Selection": [
 ("anthropic-models-overview", "standard", "https://platform.claude.com/docs/en/models/overview",
  "Claude Docs: Models Overview",
  "Model IDs are pinned snapshots; aliases point to dated IDs; choose by criteria and evals.",
  [
   ("""Every Claude model ID is a pinned snapshot, including the dateless IDs used from the 4.6 generation on.""",
    """Models overview, Claude Docs"""),
   ("""For models before the 4.6 generation, the alias is a convenience pointer that resolves to the dated ID.""",
    """Models overview, Claude Docs"""),
   ("""Compare the current lineup, find the model ID for every platform, and open each model's page for its full specs and resources.""",
    """Models overview, Claude Docs"""),
   ("""Establish criteria and pick the right model for your use case.""",
    """Choosing a model, Claude Docs"""),
  ]),
 ("anthropic-model-deprecations", "standard", "https://platform.claude.com/docs/en/about-claude/model-deprecations",
  "Claude Docs: Model Deprecations",
  "Providers retire older models on a schedule; retired model requests fail.",
  [
   ("""As safer and more capable models launch, Anthropic regularly retires older ones.""",
    """Model deprecations, Claude Docs"""),
   ("""Anthropic provides a recommended replacement and assigns a retirement date.""",
    """Model deprecations, Claude Docs"""),
   ("""The model is no longer available for use. Requests to retired models fail.""",
    """Model deprecations, Claude Docs"""),
   ("""Deprecated models are likely to be less reliable than active models.""",
    """Model deprecations, Claude Docs"""),
  ]),
 ("openai-prompt-engineering", "standard", "https://platform.openai.com/docs/guides/prompt-engineering",
  "OpenAI API: Prompt Engineering",
  "Pin production to specific model snapshots; snapshots differ in behaviour.",
  [
   ("""Pinning your production applications to specific model snapshots (like gpt-4.1-2025-04-14 for example) to ensure consistent behavior""",
    """Prompt engineering, OpenAI API"""),
   ("""Even different snapshots of models within the same family could produce different results.""",
    """Prompt engineering, OpenAI API"""),
  ]),
 ("chatbot-arena", "practitioner", "https://arxiv.org/abs/2403.04132",
  "Chatbot Arena: An Open Platform for Evaluating LLMs by Human Preference",
  "Crowdsourced pairwise human preference ranking, validated against expert raters.",
  [
   ("""To address this issue, we introduce Chatbot Arena, an open platform for evaluating LLMs based on human preferences.""",
    """Chatbot Arena, Abstract"""),
   ("""We confirm that the crowdsourced questions are sufficiently diverse and discriminating and that the crowdsourced human votes are in good agreement with those of expert raters.""",
    """Chatbot Arena, Abstract"""),
  ]),
],
"Orchestration": [
 ("anthropic-building-effective-agents", "practitioner", "https://www.anthropic.com/engineering/building-effective-agents",
  "Anthropic: Building Effective Agents",
  "Workflows vs agents, routing, parallelization, checkpoints and stopping conditions.",
  [
   ("""Workflows are systems where LLMs and tools are orchestrated through predefined code paths.""",
    """Building Effective Agents, Anthropic"""),
   ("""Agents, on the other hand, are systems where LLMs dynamically direct their own processes and tool usage, maintaining control over how they accomplish tasks.""",
    """Building Effective Agents, Anthropic"""),
   ("""LLMs can sometimes work simultaneously on a task and have their outputs aggregated programmatically.""",
    """Workflow: Parallelization, Building Effective Agents"""),
   ("""The task often terminates upon completion, but it’s also common to include stopping conditions (such as a maximum number of iterations) to maintain control.""",
    """Building Effective Agents, Anthropic"""),
   ("""Agents can then pause for human feedback at checkpoints or when encountering blockers.""",
    """Building Effective Agents, Anthropic"""),
   ("""Routing classifies an input and directs it to a specialized followup task.""",
    """Workflow: Routing, Building Effective Agents"""),
  ]),
 ("temporal-durable-execution", "standard", "https://docs.temporal.io/durable-execution",
  "Temporal Docs: What is Durable Execution?",
  "Durable Execution preserves state and progress and resumes after transient failures.",
  [
   ("""Durable Execution preserves state and progress so code resumes after transient failures, waits out permanent ones, and leaves negative results to you.""",
    """What is Durable Execution?, Temporal Docs"""),
   ("""It preserves the state and progress of an operation as it runs.""",
    """What is Durable Execution?, Temporal Docs"""),
   ("""When a failure occurs, execution resumes where it left off and continues until the operation completes.""",
    """What is Durable Execution?, Temporal Docs"""),
   ("""Durable Execution keeps trying until a transient failure clears, so you can write most of your code as though these failures don't happen:""",
    """What is Durable Execution?, Temporal Docs"""),
  ]),
 ("langgraph", "practitioner", "https://github.com/langchain-ai/langgraph",
  "LangGraph",
  "Long-running stateful orchestration with durable execution and human-in-the-loop.",
  [
   ("""Durable execution — Build agents that persist through failures and can run for extended periods, automatically resuming from exactly where they left off.""",
    """LangGraph README"""),
   ("""Human-in-the-loop — Seamlessly incorporate human oversight by inspecting and modifying agent state at any point during execution.""",
    """LangGraph README"""),
  ]),
],
"Retrieval": [
 ("anthropic-contextual-retrieval", "practitioner", "https://www.anthropic.com/news/contextual-retrieval",
  "Anthropic: Introducing Contextual Retrieval",
  "Chunking, contextual embeddings, BM25 and reranking improve retrieval accuracy.",
  [
   ("""Break down the knowledge base (the “corpus” of documents) into smaller chunks of text, usually no more than a few hundred tokens;""",
    """Introducing Contextual Retrieval, Anthropic"""),
   ("""While embedding models excel at capturing semantic relationships, they can miss crucial exact matches.""",
    """Introducing Contextual Retrieval, Anthropic"""),
   ("""BM25 (Best Matching 25) is a ranking function that uses lexical matching to find precise word or phrase matches.""",
    """Introducing Contextual Retrieval, Anthropic"""),
   ("""This method can reduce the number of failed retrievals by 49% and, when combined with reranking, by 67%.""",
    """Introducing Contextual Retrieval, Anthropic"""),
  ]),
 ("pinecone-rerankers", "practitioner", "https://www.pinecone.io/learn/series/rag/rerankers/",
  "Pinecone: Rerankers and Two-Stage Retrieval",
  "Recall measures retrieved relevant documents; rerankers raise precision in a second stage.",
  [
   ("""The metric we would measure here is recall — meaning "how many of the relevant documents are we retrieving".""",
    """Rerankers and Two-Stage Retrieval, Pinecone"""),
   ("""The answer is that rerankers are much more accurate than embedding models.""",
    """Power of Rerankers, Pinecone"""),
   ("""We use this score to reorder the documents by relevance to our query.""",
    """Power of Rerankers, Pinecone"""),
   ("""Then, a second-stage model (the reranker) is used to rerank those documents retrieved by the first-stage model.""",
    """Power of Rerankers, Pinecone"""),
  ]),
 ("rag-survey", "practitioner", "https://arxiv.org/abs/2312.10997",
  "Retrieval-Augmented Generation for Large Language Models: A Survey",
  "RAG adds external, updatable knowledge to LLMs for knowledge-intensive tasks.",
  [
   ("""Large Language Models (LLMs) showcase impressive capabilities but encounter challenges like hallucination, outdated knowledge, and non-transparent, untraceable reasoning processes.""",
    """RAG Survey, Abstract"""),
   ("""Retrieval-Augmented Generation (RAG) has emerged as a promising solution by incorporating knowledge from external databases.""",
    """RAG Survey, Abstract"""),
   ("""This enhances the accuracy and credibility of the generation, particularly for knowledge-intensive tasks, and allows for continuous knowledge updates and integration of domain-specific information.""",
    """RAG Survey, Abstract"""),
  ]),
],
"Structured Output": [
 ("openai-structured-outputs", "standard", "https://platform.openai.com/docs/guides/structured-outputs",
  "OpenAI API: Structured Outputs",
  "Schema-constrained output still needs refusal, error and business-rule handling.",
  [
   ("""Your application still needs to handle refusals, incomplete responses, and API errors, and validate any business rules that the schema does not express.""",
    """Structured model outputs, OpenAI API"""),
   ("""While both ensure valid JSON is produced, only Structured Outputs ensure schema adherence.""",
    """Structured Outputs vs JSON mode, OpenAI API"""),
   ("""We recommend always using Structured Outputs instead of JSON mode when possible.""",
    """Structured Outputs vs JSON mode, OpenAI API"""),
   ("""Explicit refusals: Safety-based model refusals are now programmatically detectable""",
    """Structured model outputs, OpenAI API"""),
  ]),
 ("anthropic-structured-outputs", "standard", "https://platform.claude.com/docs/en/build-with-claude/structured-outputs",
  "Claude Docs: Structured Outputs",
  "Schema-compliant output, with refusals and token limits still able to break the schema.",
  [
   ("""Although structured outputs guarantee schema compliance in most cases, there are scenarios where the output might not match your schema""",
    """Invalid outputs, Claude Docs"""),
   ("""The output might not match your schema because the refusal message takes precedence over schema constraints.""",
    """Refusals, Structured outputs, Claude Docs"""),
   ("""If property order in the output is important to your application, mark all properties as required, or account for this reordering in your parsing logic.""",
    """Property ordering, Structured outputs, Claude Docs"""),
   ("""The output might be incomplete and not match your schema.""",
    """Token limit reached, Structured outputs, Claude Docs"""),
  ]),
 ("outlines", "practitioner", "https://github.com/dottxt-ai/outlines",
  "Outlines: Structured Outputs",
  "Guarantees valid structure during generation rather than repairing output afterwards.",
  [
   ("""Outlines guarantees structured outputs during generation — directly from any LLM.""",
    """README, Outlines"""),
   ("""Most solutions attempt to fix bad outputs after generation using parsing, regex, or fragile code that breaks easily.""",
    """Why Outlines?, Outlines"""),
   ("""Guaranteed valid structure - No more parsing headaches or broken JSON""",
    """Features, Outlines"""),
  ]),
 ("guidance", "practitioner", "https://github.com/guidance-ai/guidance",
  "Guidance: Constrained Generation and Interleaved Control",
  "Constrain generation with regex/CFGs and interleave control; JSON schema is a grammar.",
  [
   ("""It allows users to constrain generation (e.g. with regex and CFGs) as well as to interleave control (conditionals, loops, tool use) and generation seamlessly.""",
    """README, Guidance"""),
   ("""A JSON schema is actually a context free grammar, and hence it can be used to constrain an LLM using Guidance.""",
    """Generating JSON, Guidance README"""),
   ("""Guarantee output syntax with constrained generation""",
    """Guarantee output syntax, Guidance README"""),
  ]),
 ("json-schema", "standard", "https://json-schema.org/",
  "JSON Schema",
  "Declarative language for annotating and validating JSON structure and types.",
  [
   ("""JSON Schema is a declarative language for annotating and validating JSON documents' structure, constraints, and data types.""",
    """Introduction, JSON Schema"""),
  ]),
],
"Prompt Structure": [
 ("anthropic-prompting-best-practices", "standard", "https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices",
  "Claude Docs: Prompting Best Practices",
  "Clear instructions, XML delimiters, examples, success criteria and long-data placement.",
  [
   ("""Claude responds well to clear, explicit instructions.""",
    """Be clear and direct, Claude Docs"""),
   ("""Place your long documents and inputs near the top of your prompt, above your query, instructions, and examples.""",
    """Long context prompting, Claude Docs"""),
   ("""XML tags help Claude parse complex prompts unambiguously, especially when your prompt mixes instructions, context, examples, and variable inputs.""",
    """Structure prompts with XML tags, Claude Docs"""),
   ("""Examples are one of the most reliable ways to steer Claude’s output format, tone, and structure.""",
    """Use examples effectively, Claude Docs"""),
   ("""Define what constitutes a successful answer to your research question.""",
    """Research and information gathering, Claude Docs"""),
  ]),
 ("openai-prompt-engineering", "standard", "https://platform.openai.com/docs/guides/prompt-engineering",
  "OpenAI API: Prompt Engineering",
  "Few-shot examples, diverse inputs, XML boundaries and reusable prefix placement.",
  [
   ("""Few-shot learning lets you steer a large language model toward a new task by including a handful of input/output examples in the prompt, rather than fine-tuning the model.""",
    """Prompt engineering, OpenAI API"""),
   ("""When providing examples, try to show a diverse range of possible inputs with the desired outputs.""",
    """Prompt engineering, OpenAI API"""),
   ("""XML tags can help delineate where one piece of content (like a supporting document used for reference) begins and ends.""",
    """Prompt engineering, OpenAI API"""),
   ("""Put examples and reference material you reuse before the user’s changing input.""",
    """Prompt engineering, OpenAI API"""),
  ]),
 ("anthropic-prompt-eng-overview", "standard", "https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/overview",
  "Claude Docs: Prompt Engineering Overview",
  "Start prompt engineering from clear success criteria and empirical tests.",
  [
   ("""A clear definition of the success criteria for your use case""",
    """Before prompt engineering, Claude Docs"""),
   ("""Some ways to empirically test against those criteria""",
    """Before prompt engineering, Claude Docs"""),
  ]),
],
"Tool Design": [
 ("anthropic-tool-use", "standard", "https://platform.claude.com/docs/en/agents-and-tools/tool-use/overview",
  "Claude Docs: Tool Use with Claude",
  "Model chooses tools from the user request and each tool's description.",
  [
   ("""Claude determines when to call a tool based on the user’s request and the tool’s description.""",
    """Tool use with Claude, Claude Docs"""),
   ("""Tool use (also called function calling) lets Claude call functions that you define or that Anthropic provides.""",
    """Tool use with Claude, Claude Docs"""),
  ]),
 ("anthropic-writing-tools", "practitioner", "https://www.anthropic.com/engineering/writing-tools-for-agents",
  "Anthropic: Writing Effective Tools for Agents",
  "Choose, namespace, consolidate and optimize tools; return high-signal context and clear errors.",
  [
   ("""More tools don’t always lead to better outcomes.""",
    """Writing effective tools for agents, Anthropic"""),
   ("""A common error we’ve observed is tools that merely wrap existing software functionality or API endpoints—whether or not the tools are appropriate for agents.""",
    """Writing effective tools for agents, Anthropic"""),
   ("""When tools overlap in function or have a vague purpose, agents can get confused about which ones to use.""",
    """Writing effective tools for agents, Anthropic"""),
   ("""Namespacing (grouping related tools under common prefixes) can help delineate boundaries between lots of tools; MCP clients sometimes do this by default.""",
    """Writing effective tools for agents, Anthropic"""),
   ("""tool implementations should take care to return only high signal information back to agents.""",
    """Writing effective tools for agents, Anthropic"""),
   ("""lots of tool errors for invalid parameters might suggest tools could use clearer descriptions or better examples.""",
    """Writing effective tools for agents, Anthropic"""),
   ("""Tracking tool calls can help reveal common workflows that agents pursue and offer some opportunities for tools to consolidate.""",
    """Writing effective tools for agents, Anthropic"""),
  ]),
 ("anthropic-building-effective-agents", "practitioner", "https://www.anthropic.com/engineering/building-effective-agents",
  "Anthropic: Building Effective Agents",
  "Tool definitions include usage, edge cases, formats and clear boundaries.",
  [
   ("""A good tool definition often includes example usage, edge cases, input format requirements, and clear boundaries from other tools.""",
    """Appendix 2: Prompt engineering your tools, Anthropic"""),
   ("""Put yourself in the model's shoes.""",
    """Appendix 2: Prompt engineering your tools, Anthropic"""),
  ]),
],
}


def norm(s):
    s = s.replace("’", "'").replace("‘", "'")
    s = s.replace("“", '"').replace("”", '"')
    s = s.replace("–", "-").replace("—", "-")
    return re.sub(r"\s+", "", s).strip()


def main():
    only = sys.argv[1] if len(sys.argv) > 1 else None
    bad = 0
    written = 0
    for comp, notes in NOTES.items():
        if only and comp != only:
            continue
        for nid, kind, url, title, summary, quotes in notes:
            path = os.path.join(FETCH, FETCH_ALIAS.get(nid, nid) + ".txt")
            text = norm(open(path, encoding="utf-8").read()) if os.path.isfile(path) else None
            for q, _loc in quotes:
                if text is None:
                    print("NOFETCH", nid)
                    bad += 1
                elif norm(q) not in text:
                    print("MISS ", comp, nid, "|", q[:120])
                    bad += 1
            if not quotes:
                continue
            sub = "Standards" if kind == "standard" else "Practitioner"
            d = os.path.join(BASE, comp, "Knowledge", sub)
            os.makedirs(d, exist_ok=True)
            lines = ["---", "type: knowledge", f"kind: {kind}", f"url: {url}", "---", "",
                     f"# {title}", "", summary, "", f"<{url}>", "", "## Locator", ""]
            for q, loc in quotes:
                lines += [f"> {q}", f"> — {loc}", ""]
            lines += [f"Cited by [{comp}](../../{comp}.md).", ""]
            with open(os.path.join(d, nid + ".md"), "w", encoding="utf-8", newline="\n") as f:
                f.write("\n".join(lines))
            written += 1
    print(f"done, notes: {written}, problems: {bad}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
