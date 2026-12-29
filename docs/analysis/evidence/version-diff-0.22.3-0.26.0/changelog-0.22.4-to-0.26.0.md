## 0.26.0

Loom programs: a 3D model can now be made from several pictures of the same object, with packages that support it (see [Loom programs](docs/loom.md#audio-image-and-3d-packages)). A reply with a small `max_tokens` now keeps room for its answer instead of spending everything on reasoning, as on halogen's own models (#349, reported by @OffsiteGuru).

A change aimed at the engine exits under load with `gpu.event_wait` on Linux 7.3.9 and later (#337, traced by @leo-3889, with tests by @Siyarbekir47 and @OGAhole). We could not test it on one of those kernels, so please report on #337 whether it helps.

Every model: if the server loses its connection to the engine while both are running, the next request reconnects. Before, later requests could wait without an answer while `/health` looked fine (#351, reported by @tkajdro).

Speed and replies of halogen's own models are unchanged.

## 0.25.0

Loom programs: four new kinds of package now open, each with its own route. Music, sound effects and voices (`/v1/audio/speech`), speech recognition (`/v1/audio/transcriptions`), image generation and editing (`/v1/images/generations`, `/v1/images/edits`), and 3D models from a picture (`/v1/3d/generations`). The packages are separate downloads; see [Loom programs](docs/loom.md).

More image requests at once than the server has slots no longer freeze a Loom program.

Every model: a prompt over the context is now refused with the same words on every route, so clients that shorten the conversation and retry recognize it (#344, reported by @peterurbanec).

The image is much smaller, but this one update downloads it whole. Speed and replies of halogen's own models are unchanged.

## 0.24.2

Loom programs: the server's request defaults, such as `HALOGEN_REASONING_EFFORT` and `HALOGEN_TEMPERATURE`, now apply (#342), and adding an image to a chat no longer makes the whole chat be read again (#343). Packages can now take a required or named tool call, one tool call at a time, a thinking budget, and a JSON schema together with tools. A reasoning level the package lacks is served at its nearest one. JSON schemas, `logit_bias` and penalties work on more packages, including ones that check their own drafts; if such a package misbehaves after the update, `HALOGEN_LOOM_SAMPLER=0` serves it as shipped.

Qwen4-35B-A3B: faster first token on prompts of about 650 to 1,300 tokens. On both Qwen MoE models, a follow-up message now resumes from the end of the last reply in cases where it used to read that reply again, most often in chats that are not in English. A GGUF of another model is refused at startup with a clear message (#324).

Known issue, not new in this release: more image requests at once than the server has slots can freeze a Loom program.

## 0.24.1

Loom programs: some packages failed to start when a slot count was set; they now start (#339). A likely cause of the engine exiting under load is fixed (#337). When memory runs short, requests wait instead of ending the engine. Every other model is unchanged.

## 0.24.0

Qwen4-35B-A3B has a second checkpoint, in 5 bits a weight, that stays closer to the original model ([peonist-ai/halogen-qwen4-35b-a3b-ht5](https://huggingface.co/peonist-ai/halogen-qwen4-35b-a3b-ht5)), and a block drafter trained for it, which drafts by default on the 5-bit checkpoint (`HALOGEN_DRAFTER=mtp` uses the draft head instead; the 4-bit checkpoint keeps the draft head by default). Against the original BF16 model, the 5-bit checkpoint's KL divergence is 0.035 and it picks the same top token 92.3% of the time. The 4-bit checkpoint reads longer prompts a little faster. Every other model is unchanged.

## 0.23.13

Faster prefill and decode for Qwen4-35B-A3B. Its draft head now drafts alone by default; set `HALOGEN_DRAFTER=block` to draft with the block drafter instead. Every other model is unchanged.

## 0.23.12

Loom programs: requests that arrive together and share a prompt now read the shared part once, and agents that share instructions or tools keep reusing them when the cache is full. Long prompts no longer look stalled to a streaming client, a client that disconnects stops the work, `/v1/messages/count_tokens` works, and `/metrics`, `/slots` and `/health` report a Loom program's requests. Every other model is unchanged.

## 0.23.11

Loom programs: the prompt cache can be kept on disk across restarts (off by default), long conversations stay cached longer beside other traffic, and packages with their own chat format are picked up without extra settings. Image support, reasoning levels and `min_p` now follow the package. Replies that mention a tool-call marker are no longer cut short, and the cache and draft counters are filled in. Every other model is unchanged.

## 0.23.10

Qwen4-35B-A3B: faster long prompts, and the draft acceptance figure no longer reads above 100% (#332). Loom programs: the slot count setting now limits how many requests a package serves at once (extra requests wait their turn), and a package no longer stops when more requests arrive than it has rows (#334). Every other model is unchanged.

## 0.23.9

Qwen4-35B-A3B: faster drafting on prose and long prompts, and a fix for an engine exit on short replies with thinking on. Every other model is unchanged.

## 0.23.8

Faster prefill for Qwen4-35B-A3B on long prompts. Every other model is unchanged.

## 0.23.7

Fixes a Qwen4-35B-A3B crash in 0.23.6, and Loom programs can return token logprobs (opt-in). Every reply 0.23.6 finished on the native models is unchanged.

### Fixed

- Qwen4-35B-A3B could exit with `joint_commit: segment N keep 0 outside [1, 1]` (the client sees a 502 and the server shuts down) when several sessions ran at once and one of them was sampled with strict tools. Fixed. On 0.23.6, `HALOGEN_SAMPLED_GUMBEL=0` avoids it.

### Added

- Loom programs answer OpenAI `logprobs` / `top_logprobs` requests when the server starts with `HALOGEN_LOOM_LOGPROBS=1` (off by default: without it nothing changes).
  - Limits: the package's card must turn its logits export on (`llm.logits`, off in published packages) and list its vocabulary; a request that combines logprobs with `min_p`, `response_format` or strict tools is refused with the reason; while a logprobs request runs, other requests on that server do not draft; a server started with it does not grow past its package's preset number of slots (further requests wait).

## 0.23.6

Qwen4-35B-A3B drafts faster, alone and with several sessions at once. Greedy replies are unchanged. Flash-Next, Qwen3.8-27B and Loom programs run the same engines as in 0.23.5.

### Changed

- Qwen4-35B-A3B drafts with a block drafter beside its draft head and picks between them per session. Put `qwen4-35b-a3b-dflash2-mixed.hgn` beside the checkpoint (it is in the model's Hugging Face repo, 305 MB; with `HALOGEN_DOWNLOAD` set it is fetched once). Without the file, Qwen4 drafts as in 0.23.5. `HALOGEN_DF2_FILE=none` turns it off.
- Qwen4-35B-A3B checks longer drafts in one pass, and a reply that reaches its thinking budget keeps drafting while the thinking block is closed.
- Qwen4-35B-A3B samples with a new draw (coupled Gumbel-Max): replies follow the same distribution as before, but a fixed seed gives a different text than 0.23.5. `HALOGEN_SAMPLED_GUMBEL=0` restores the previous draw.

## 0.23.5

Four reported problems are fixed. Flash-Next, Qwen3.8-27B and Loom programs run the same engines as in 0.23.4.

### Fixed

- Qwen4-35B-A3B: with `HALOGEN_KV_SLOTS` raised above 8, some requests with a JSON schema stopped partway with an error while other requests were running. This affected 0.23.2 to 0.23.4; the default of 8 slots was not affected.
- Qwen4-35B-A3B: when the disk prompt cache is full, removing the oldest entries no longer makes the next request wait. Flash-Next gets this fix in its next update. (#295, thanks @TRIBUSeric)
- A request that names another halogen GPU model, not the one loaded, gets a 404 `model_not_found` instead of being served by the loaded model. (#322, thanks @0x62ash)
- When a tool parameter accepts a string or a list, a list the model writes arrives as a list, streamed or not, on every model. A plain word or a number still arrives as the text the model wrote, and the same holds for a string that may also be an object. (#323, thanks @tehcrashxor)
- The startup line about the NPU models' host memory says that part of it is taken at start (a speech model takes most of its share then), not only as the models are used. (#256, thanks @liyimeng)

### Documentation

- GGUF: which model's files are read, how much memory the repacked weights take, and why a 1,048,576-position context does not fit beside them on a 124 GiB host. (#324, thanks @zdx52)

## 0.23.4

Qwen4-35B-A3B serves many requests at once faster and with less waiting. Greedy replies are unchanged. Flash-Next, Qwen3.8-27B and Loom programs run the same engines as in 0.23.3.

### Changed

- Qwen4-35B-A3B fits more requests at once and starts short requests sooner when the server is busy. When memory runs out, a long reply can now end early with `finish_reason` `length` instead of waiting to start.
- Long conversations on Qwen4-35B-A3B reach the first token sooner.

## 0.23.3

Six reported problems are fixed, Qwen4-35B-A3B reads prompts up to 10% faster with the same output, and it serves eight requests at once, as 0.23.0 announced. Flash-Next, Qwen3.8-27B and Loom programs run the same engines as in 0.23.2.

### Added

- `HALOGEN_CORS_ALLOW_ORIGINS` and `HALOGEN_CORS_ALLOW_HEADERS`: CORS for browser clients, off by default. The server answers a preflight from a listed origin and adds the `Access-Control-*` headers to its replies. `*` is refused unless an API key is set (`HALOGEN_API_KEY` or `HALOGEN_API_KEY_FILE`). (#316, thanks @style7en)
- `/metrics` reports the prompt cache, the disk cache, the KV pool and the slots: stores, hits, restores and their seconds, evictions, the disk cache's bytes, records and budget, the pool's busy, held and waiting regions, and `halogen:slots` / `halogen:slot_ctx`. Three fields the report asked for are not available yet. (#317, thanks @Quat3rnion)
- `HALOGEN_SCHEMA_LENIENT=1`: a response schema's `pattern` and `format` are accepted instead of refused. They are not enforced; each one is named in the request's log line and counted in `halogen:schema_keywords_unenforced_total`. `HALOGEN_SCHEMA_INT_BOUNDS=1`: `minimum`, `maximum`, `exclusiveMinimum` and `exclusiveMaximum` on an integer are enforced. Both are off by default, and in this release both apply to Qwen4-35B-A3B only. (#315, thanks @alexcf)
- `HALOGEN_NGRAM_PREWARM=1`: once the server is up, it reads the lookup table into memory in the background at the lowest priority, capped to the free memory, so the first requests after a restart do not wait on the disk. Off by default; `ionice -c3 cat` over the table file does the same by hand. (#297, thanks @sarcomattys)

### Fixed

- Qwen4-35B-A3B calls the tools that a client's tool search loads, such as Claude Code's `tool_reference` results. The loaded tools now reach the model the way its chat template lists tools, instead of inside the tool result. `HALOGEN_TOOL_DEFER=1` restores the previous form. (#313, thanks @denis-susan)
- `/v1/responses` keeps the reasoning items a client sends back, so the next turn sees the earlier reasoning, as on `/v1/chat/completions`. (#298, thanks @NovaNix)
- Qwen4-35B-A3B served four requests at once in the published images since 0.23.0, not the eight that 0.23.0 announced. With `HALOGEN_KV_SLOTS` unset it now serves eight; Flash-Next and Qwen3.8-27B still serve four.

### Changed

- Qwen4-35B-A3B reads prompts faster with the same output: about 4% at 2,000 tokens, 7 to 8% at 8,000 and 9 to 10% at 32,000. With `HALOGEN_KV8=1` it reads long prompts from the 8-bit cache directly.

## 0.23.2

Qwen4-35B-A3B serves many sessions at once faster. Flash-Next, Qwen3.8-27B, Loom programs, the tools and the front end are the same files as in 0.23.1.

### Changed

- Qwen4-35B-A3B drafts for up to 64 requests at once. It used to draft for at most 8: with more requests than that in flight, every request ran without drafting. With 16 requests at once it produces about 18% more tokens per second greedy and 15% more sampled; with 24 or 32, 4 to 10% more. With 4 or 8 nothing changes. To serve that many sessions at once, set `HALOGEN_KV_SLOTS` to at least that number (for example 16 or 32). The sessions share one KV pool, as before.
- Qwen4-35B-A3B decodes faster with the same replies: about 1.5 to 1.9% with one request, and with eight requests about 5% greedy and 8 to 11% sampled.
- Greedy replies are identical to 0.23.1's at every number of requests. Sampled replies follow the same distribution, but a seeded sampled reply can differ from 0.23.1's when other requests run beside it.
- The start line gives Qwen4-35B-A3B's new limit: "up to 64 requests at a time are served with drafting".

## 0.23.1

Prompt processing shows up in `/metrics` and `/slots` while it runs.

### Fixed

- `/metrics` counted a request's prompt only when the whole request finished, unless the client sent `return_progress`, so a dashboard showed no prefill while several slots were reading long prompts and then a jump at the end (the prefill half of public #307, reported again after 0.23.0). Every request now reports its prompt as it is read: `llamacpp:prompt_tokens_total` and `llamacpp:prompt_tokens_seconds` move during prefill, and `/slots` shows `n_prompt_tokens_processed` and `n_prompt_tokens_cache` for every busy slot. The totals after a request are unchanged, and a client that did not ask for progress frames still gets none. A Loom program's prompt still counts when its request ends. Replies are unchanged; the engines are 0.23.0's.

## 0.23.0

Loom programs now run inside the server. Qwen4-35B-A3B prefills long prompts faster and serves eight requests at once by default. Five reported problems are fixed. Flash-Next and Qwen3.8-27B keep their kernels and their replies.

### Added

- **Loom programs.** Point `HALOGEN_CHECKPOINT` at a folder that holds a compiled Loom text package (a `model.json`) and the server runs it with the same API, streaming, tool calling, structured output and reasoning controls as the other models. The package brings its own weights, tokenizer, context length and drafting; nothing else needs mounting. A request field the package would ignore is refused by name instead of dropped. Checked on Qwen 2.5, Qwen3, Gemma 3, Gemma 4, gpt-oss, LFM3, HyperCLOVA X, Llama 3.2 and a Qwen4-35B-A3B package: the same replies as Loom's own server, at about the same speed. See the new [Loom programs](docs/loom.md) page.
- `halogen:schema_enums_degraded_total` on `/metrics`: how many enums larger than 128 members were held to their members' type (see Fixed).
- `/slots` carries `is_processing` for every slot, and `n_decoded`, `n_remain` and `n_past` for a busy one. `n_prompt_tokens_processed` and `n_prompt_tokens_cache` appear for a request that sent `return_progress`. A field the server cannot know is left out.

### Changed

- Qwen4-35B-A3B prefills long prompts faster, with the same output token for token.
- Qwen4-35B-A3B serves eight requests at once by default (it was four): eight concurrent requests produce more tokens per second. Set `HALOGEN_KV_SLOTS` to choose another number. The server holds the same memory as before.
- Qwen4-35B-A3B decodes faster, with one request and with several at once. Replies are unchanged.
- `/health` `busy` is true whenever a request is in flight (it used to be true only when every slot was taken). `in_flight` still gives the count.
- Qwen3.8-27B and Flash-Next: no kernel changes. Their replies change only where a thinking budget fires (see Fixed).

### Fixed

- Qwen4-35B-A3B tool calls with a small `max_tokens` (public #312, thanks @slamdunk111): when the model went straight to a tool call, the thinking budget missed that it had already closed its think block, and the reply carried the budget sentence and a second `</think>` in the answer. On the reporter's request, 15 of 18 runs leaked before and 0 of 18 after. The same one-token slip made a thinking budget of B close after B plus one tokens on Flash-Next and the 27B, so a budget there now ends one token earlier, as documented.
- `/metrics` counters and the "since the last scrape" rates moved only when a request finished, so they read zero during a stream (public #307, thanks @Quat3rnion; #302, thanks @Archmonger). Generated tokens now count as they arrive, and the totals after a request are unchanged. `/slots` now fills in the llama.cpp fields described above, and `busy` reads as described above.
- A `json_schema` response format with an enum of more than 128 members was refused with a 400, while a strict tool with the same enum was quietly left unenforced (public #292, thanks @xXm-mXx). The request now runs. That one field is held to its members' type, so the model may return a value outside the list, and the rest of the schema is enforced. The log line names each enum that was relaxed and `/metrics` counts them. Enums of 128 members or fewer behave as before.
- `halogen verify --measure` on a Qwen4-35B-A3B file stopped at the KL step with a tensor shape error, because it ran Flash-Next's tool (public #311, thanks @blueandhack). It now runs the Qwen4 tool and finds the Qwen4 lookup table beside the file. The shape error names the model the engine was built for.

## 0.22.4

A faster draft head for Qwen4-35B-A3B.

### Changed

- **Qwen4-35B-A3B drafts with a new head, `qwen4-35b-a3b-drafter-v2.hgn` (510 MB).** It starts from the draft head Qwen updated on 2026-12-07 and is trained further on this server's own outputs. Decode is about 4% faster at 1 and 2 sessions with greedy requests and 3 to 5% faster with sampled requests (one session: +3.7% greedy, +5.0% sampled). Replies are unchanged: the model checks every drafted token. With `HALOGEN_DOWNLOAD` the server fetches the new file beside the checkpoint; a models folder that holds only `qwen4-35b-a3b-drafter-v1.hgn` keeps drafting with it.

