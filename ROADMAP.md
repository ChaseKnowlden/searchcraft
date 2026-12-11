# Searchcraft Roadmap

Searchcraft is a web search project with an original visual identity. The first release searches a bounded corpus.
Functional reference for the search entry point and utility navigation. [Google Search homepage](https://www.google.com/)

## 01. Product scope
**Outcome** · Establish a public web search MVP around a licensed seed corpus.
**Exit gate** · Approve the supported journeys and document launch exclusions.
**Priorities** · P0 gates the public pilot, P1 follows the core release, and P2 requires a separate product decision.

- [ ] **Search journey**
  - Map home, query entry, results, refinements, and recovery.
  - Verify that a first-time visitor can complete a query without signing in.
  - Document the path when a query has zero matches.

- [ ] **Release boundaries**
  - Limit the MVP to text search and basic preferences.
  - Verify that each proposed feature is assigned to MVP or later delivery.
  - Track voice and image upload as separate future decisions.

- [ ] **Audience**
  - Define research, navigational, and quick fact lookup scenarios.
  - Verify that each scenario has a representative query and success condition.
  - Include visitors using keyboard-only navigation.

- [ ] **Service promises**
  - Explain the indexed corpus and its freshness limits in Help.
  - Verify that a visitor can find scope and update cadence from the footer.
  - Use plain language for missing content.

- [ ] **Baseline tasks**
  - Create a small set of timed usability tasks.
  - Verify that a reviewer can run the same tasks after each milestone.
  - Record task abandonment alongside completion time.

- [ ] **Milestone ownership**
  - Assign owners for frontend, ingestion, relevance, and operations.
  - Verify that every launch gate has a reviewer and a decision owner.
  - Assign a fallback owner for production incidents.


## 02. Visual identity

**Priority** · P0
**Depends on** · Product scope

**Outcome** · Create an original Searchcraft brand and interface for familiar search workflows.
**Exit gate** · Approve desktop and mobile prototypes against usability tasks.
**Tracking** · Required before public launch.

- [ ] **Wordmark**
  - Develop a Searchcraft wordmark using original typography and color.
  - Verify that it remains legible in the home hero and compact header.
  - Provide a plain-text fallback.

- [ ] **Design tokens**
  - Define palette, typography, spacing, motion, and focus styles.
  - Verify that core components use tokens in both supported themes.
  - Check disabled and error states explicitly.

- [ ] **Home composition**
  - Use a left-aligned search panel with a compact utility header.
  - Verify that the search action is visible at common mobile and desktop sizes.
  - Account for browser zoom and landscape viewports.

- [ ] **Results composition**
  - Use a split desktop layout with results and filters.
  - Verify that reading order remains clear and switches to one column on small screens.
  - Long queries and URLs wrap without hiding controls.

- [ ] **Icon system**
  - Choose a consistent icon set with a compatible license.
  - Verify that every interactive icon has an accessible name.
  - Test unfamiliar icons with visible labels.

- [ ] **Brand assets**
  - Create original favicon, social preview artwork, and metadata.
  - Verify that assets render correctly in browser tabs and shared previews.
  - Preserve legibility in monochrome.


## 03. Project foundation

**Priority** · P0
**Depends on** · Product scope

**Outcome** · Set up the repository and a reproducible development loop.
**Exit gate** · A clean checkout can run the app and execute integration checks.
**Tracking** · Required before public launch.

- [ ] **Stack decision**
  - Select a frontend, API runtime, and supported search engine after a prototype.
  - Verify that the decision records hosting cost, maintainability, and index needs.
  - Verify the stack runs on Windows and in CI.

- [ ] **Repository structure**
  - Organize UI, API, ingestion, schemas, and evaluation fixtures.
  - Verify that a contributor can locate the owner of each component.
  - Keep generated outputs outside tracked source.

- [ ] **Local environment**
  - Document startup for app, engine, and seed corpus.
  - Verify that a clean local setup can execute a successful query.
  - Make ports configurable for conflicting services.

- [ ] **Configuration**
  - Validate runtime configuration at startup.
  - Verify that missing values produce a clear error identifying the setting.
  - Keep production secrets in the runtime secret store.

- [ ] **Continuous integration**
  - Run lint, type checks, builds, and core tests on changes.
  - Verify that failed required checks prevent merging.
  - Protect privileged credentials from untrusted jobs.

- [ ] **Development corpus**
  - Bundle a small, redistributable text collection with attribution.
  - Verify that the seed is reproducible and shows varied result types.
  - Include accented, short, and duplicate documents.


## 04. Homepage

**Priority** · P0
**Depends on** · Visual identity and Project foundation

**Outcome** · Ship a fast entry point for anonymous searches.
**Exit gate** · All home controls work on mobile, desktop, and keyboard.
**Tracking** · Required before public launch.

- [ ] **Search form**
  - Build a labeled form with a prominent submit control.
  - Verify that enter and the submit control open the same results URL.
  - Whitespace-only input keeps focus and receives guidance.

- [ ] **Clear control**
  - Allow clearing the current query from the input.
  - Verify that clear resets the text and restores the typing cursor.
  - Hide the control when there is no input.

- [ ] **Utility navigation**
  - Expose Help, Settings, and About where visitors can find them.
  - Verify that each destination works by keyboard and direct URL.
  - Collapse links cleanly at narrow widths.

- [ ] **Initial focus**
  - Support predictable entry into the search field.
  - Verify that tab order begins with meaningful navigation and reaches search promptly.
  - Avoid opening the mobile keyboard without deliberate input.

- [ ] **No-script entry**
  - Provide a server-handled form submission.
  - Verify that basic searches remain usable with JavaScript disabled.
  - Offer essential content during hydration failure.

- [ ] **Homepage metadata**
  - Add a concise page title, description, and share preview.
  - Verify that metadata identifies Searchcraft and describes web search accurately.
  - Use the production origin from configuration.


## 05. Query and URL behavior

**Priority** · P0
**Depends on** · Homepage

**Outcome** · Make search state dependable across navigation and shared links.
**Exit gate** · Round-trip tests cover representative query encodings and state changes.
**Tracking** · Required before public launch.

- [ ] **Query normalization**
  - Trim surrounding whitespace while preserving intent-bearing characters.
  - Verify that common Unicode and punctuation queries survive submission.
  - Apply consistent normalization at API boundaries.

- [ ] **Canonical URLs**
  - Serialize the query, active filters, and page into documented parameters.
  - Verify that a copied URL restores the same search state.
  - Omit defaults and ignore unknown parameters.

- [ ] **History navigation**
  - Restore URL-backed search state on back and forward.
  - Verify that moving between searches preserves each query and filter state.
  - Restore scroll position when the browser makes it available.

- [ ] **Input bounds**
  - Choose limits for query length and filter count.
  - Verify that oversized requests return a clear validation response.
  - Measure Unicode characters consistently across layers.

- [ ] **Query syntax**
  - Support quoted phrases in the first structured-query release.
  - Verify that quoted tests match phrases across supported tokenizers.
  - Treat unmatched quotes predictably and provide feedback.

- [ ] **Form lifecycle**
  - Keep text editable during request transitions.
  - Verify that rapid submissions show results for the latest committed query.
  - Cancel obsolete requests where supported.


## 06. Autocomplete

**Priority** · P1
**Depends on** · Query and URL behavior and Privacy and data lifecycle

**Outcome** · Offer suggestions based on vetted data and clear interaction rules.
**Exit gate** · Suggestions pass accessibility, privacy, and quality checks.
**Tracking** · Schedule after the core release.

- [ ] **Suggestion corpus**
  - Generate candidates from approved terms and aggregated queries.
  - Verify that the suggestion index has documented provenance and rebuild cadence.
  - Suppress sensitive and low-frequency terms.

- [ ] **Prefix lookup**
  - Return bounded suggestions from a dedicated lookup endpoint.
  - Verify that exact prefixes lead the list for common fixture inputs.
  - Handle punctuation and mixed-language typing.

- [ ] **Keyboard selection**
  - Implement combobox navigation and dismissal.
  - Verify that arrow keys, Escape, and Enter follow documented behavior.
  - Support composing characters with an IME.

- [ ] **Request scheduling**
  - Debounce suggestions and discard obsolete responses.
  - Verify that out-of-order responses cannot replace suggestions for newer input.
  - Continue supporting typing during slow responses.

- [ ] **Suggestion presentation**
  - Render matched text and selectable rows with visible focus.
  - Verify that touch, mouse, and keyboard selections resolve to the same query.
  - Avoid layout shifts when rows arrive.

- [ ] **Abuse prevention**
  - Apply lookup rate limits and removal rules.
  - Verify that blocked candidates disappear after the configured refresh interval.
  - Give operators a way to verify removal without logging raw input.


## 07. Results interface

**Priority** · P0
**Depends on** · Query and URL behavior and Search API

**Outcome** · Show understandable, actionable ranked results.
**Exit gate** · Visitors can identify sources, open results, and refine their query.
**Tracking** · Required before public launch.

- [ ] **Result card**
  - Render title, source hostname, and a concise snippet.
  - Verify that cards remain usable when optional metadata is absent.
  - Display unusually long titles without overlap.

- [ ] **Safe snippets**
  - Highlight matched terms with structured spans.
  - Verify that hTML-like fixture input displays as text.
  - Highlight offsets remain correct with Unicode.

- [ ] **Results states**
  - Provide loading, empty, failure, and success views.
  - Verify that each state has a descriptive title and appropriate next action.
  - Keep the submitted query visible during errors.

- [ ] **Navigation between pages**
  - Use stable pagination and linkable page URLs.
  - Verify that visitors can reach subsequent pages and return to earlier results.
  - Handle a page whose results disappeared after an index refresh.

- [ ] **Result context**
  - Show estimated totals only when the engine supports defensible counts.
  - Verify that the interface labels approximations clearly.
  - Omit totals when unavailable.

- [ ] **External links**
  - Use validated destination URLs in native links.
  - Verify that open, copy, and browser context menu behavior work normally.
  - Reject dangerous URL schemes.


## 08. Filtering and refinement

**Priority** · P1
**Depends on** · Results interface and index schema

**Outcome** · Help visitors narrow broad result sets with explicit controls.
**Exit gate** · A shared URL reproduces visible filters and supported sort order.
**Tracking** · Schedule after the core release.

- [ ] **Date filter**
  - Offer vetted recent date ranges where dates are reliable.
  - Verify that each range uses a consistent time boundary.
  - Define behavior for documents with unknown dates.

- [ ] **Site filter**
  - Limit results to a validated hostname or its subdomains.
  - Verify that boundaries match the documented hostname rule.
  - Normalize internationalized domains without widening scope.

- [ ] **Sort controls**
  - Offer relevance and recency when both are supported.
  - Verify that a selected sort produces stable ties.
  - Use a defined ordering for missing timestamps.

- [ ] **Filter chips**
  - Represent active refinements as removable controls.
  - Verify that removing one chip preserves the other active refinements.
  - Return focus to a sensible neighboring element.

- [ ] **Reset behavior**
  - Provide a single action to clear current refinements.
  - Verify that the query remains intact and pagination restarts.
  - Respect browser history on reset.

- [ ] **Mobile filters**
  - Use an accessible disclosure on narrow screens.
  - Verify that visitors can open, edit, apply, and dismiss all supported filters.
  - Return focus to the trigger after dismissal.


## 09. Search API

**Priority** · P0
**Depends on** · Project foundation and Retrieval and ranking

**Outcome** · Expose a versioned, validated interface between clients and retrieval.
**Exit gate** · Contract tests verify representative requests and failures.
**Tracking** · Required before public launch.

- [ ] **Request contract**
  - Document query, filters, locale, pagination, and supported defaults.
  - Verify that server validation agrees with the published schema.
  - Reject contradictory filter combinations consistently.

- [ ] **Response contract**
  - Return result IDs, display metadata, links, and pagination state.
  - Verify that uI can render all results without knowing engine internals.
  - Define nullable fields explicitly.

- [ ] **Error mapping**
  - Map invalid requests, timeouts, and upstream failures to stable codes.
  - Verify that clients can show recovery instructions from the returned code.
  - Keep exception details inside operational logs.

- [ ] **Deadline handling**
  - Allocate a query deadline across API and engine calls.
  - Verify that slow engine responses end within the declared request budget.
  - Propagate cancellation when the caller disconnects.

- [ ] **Cache policy**
  - Key eligible responses by normalized query state and index generation.
  - Verify that different filters and locales cannot share cached results accidentally.
  - Exclude private state and expire entries predictably.

- [ ] **Contract evolution**
  - Define compatibility requirements for additions and removals.
  - Verify that old clients continue working across additive deployments.
  - Exercise mixed frontend and backend release versions.


## 10. Content acquisition

**Priority** · P0
**Depends on** · Product scope and Project foundation

**Outcome** · Build the initial corpus from sources approved for indexing.
**Exit gate** · Every searchable document has a recorded source and acquisition history.
**Tracking** · Required before public launch.

- [ ] **Source register**
  - Record origin, usage rights, refresh cadence, and contact channel.
  - Verify that ingestion accepts sources registered as active.
  - Preserve the reason and timestamp for deactivation.

- [ ] **Import adapter**
  - Read a bounded feed or licensed snapshot into the ingest schema.
  - Verify that reprocessing the same batch produces stable document IDs.
  - Report malformed rows without losing valid siblings.

- [ ] **Fetch policy**
  - Respect publisher permissions, robots directives, and request limits for crawling.
  - Verify that disallowed URLs are excluded from the fetch queue.
  - Recheck policy before fetching redirects.

- [ ] **Fetch limits**
  - Set timeouts, response-size caps, and per-host concurrency.
  - Verify that oversized or slow responses cannot exhaust workers.
  - Handle compressed responses with decoded-size limits.

- [ ] **Scheduling**
  - Separate first-time imports from refresh jobs.
  - Verify that already indexed documents remain searchable during refresh.
  - Bound retries when the origin repeatedly fails.

- [ ] **Provenance**
  - Attach source, fetch time, and rights reference to indexed records.
  - Verify that operators can trace a sampled result to acquisition.
  - Preserve provenance across metadata updates.


## 11. Extraction and normalization

**Priority** · P0
**Depends on** · Content acquisition

**Outcome** · Turn approved source material into consistent searchable documents.
**Exit gate** · Representative formats produce auditable, deduplicated records.
**Tracking** · Required before public launch.

- [ ] **Main text**
  - Extract titles, body text, and relevant metadata from HTML.
  - Verify that fixture pages strip navigation and retain primary content.
  - Handle pages without a title.

- [ ] **Canonical URL**
  - Compute stable document URLs using declared rules.
  - Verify that equivalent fixture URLs map to one document key.
  - Avoid collapsing distinct pages on query-driven sites.

- [ ] **Language tagging**
  - Record source-provided or inferred document language.
  - Verify that supported languages route to the correct analyzer.
  - Preserve an unknown label for ambiguous content.

- [ ] **Dates**
  - Parse publication and modification timestamps separately.
  - Verify that fixtures distinguish publication from fetch time.
  - Reject implausible or malformed dates.

- [ ] **Deduplication**
  - Group identical documents and flag likely near duplicates.
  - Verify that one representative is returned for exact duplicate fixtures.
  - Record why a representative won.

- [ ] **Index eligibility**
  - Exclude records lacking usable content or permission.
  - Verify that each rejected record has a reason code.
  - Re-evaluate records when rights or quality rules change.


## 12. Indexing pipeline

**Priority** · P0
**Depends on** · Extraction and normalization

**Outcome** · Maintain a searchable and recoverable index from approved records.
**Exit gate** · A fresh build and a rollback both pass query smoke tests.
**Tracking** · Required before public launch.

- [ ] **Index schema**
  - Define stored fields, analyzed fields, filters, and sort fields.
  - Verify that required query paths are supported by the schema.
  - Version schema changes alongside analyzers.

- [ ] **Batch writes**
  - Use stable document keys and bounded bulk writes.
  - Verify that retries after partial success do not duplicate documents.
  - Surface document-level failures with retry context.

- [ ] **Incremental updates**
  - Apply additions, replacements, and deletions from the ingest stream.
  - Verify that a replay produces the same active document set.
  - Order updates correctly when source events arrive late.

- [ ] **Full rebuild**
  - Build a new index while the active generation serves reads.
  - Verify that promotion waits for document counts and relevance checks.
  - Retain the previous generation for rollback.

- [ ] **Deletion propagation**
  - Remove content from live indexes, caches, and rebuild inputs.
  - Verify that a removed fixture is absent after a rebuild.
  - Keep a minimal suppression record to avoid reintroduction.

- [ ] **Integrity checks**
  - Sample index records against source metadata and batch manifests.
  - Verify that mismatch rates trigger an actionable pipeline alert.
  - Check expected counts by source and language.


## 13. Retrieval and ranking

**Priority** · P0
**Depends on** · Indexing pipeline and Relevance evaluation

**Outcome** · Return relevant results for the supported corpus and query patterns.
**Exit gate** · Ranking changes pass a labeled evaluation and latency budget.
**Tracking** · Required before public launch.

- [ ] **Lexical baseline**
  - Start with field-aware lexical ranking over title and body.
  - Verify that common known-item queries return their expected documents.
  - Document engine scoring defaults and overrides.

- [ ] **Field weighting**
  - Tune weights using judged navigational and informational queries.
  - Verify that a tracked comparison supports proposed changes.
  - Prevent repeated terms from dominating scores.

- [ ] **Phrase handling**
  - Add exact and ordered phrase features where supported.
  - Verify that quoted and unquoted queries behave according to the contract.
  - Cap expensive phrase scans on long inputs.

- [ ] **Freshness signal**
  - Apply recency where query intent and evidence justify it.
  - Verify that time-sensitive fixtures benefit without harming static references.
  - Handle unknown or unreliable publication dates.

- [ ] **Domain diversity**
  - Reduce redundant hosts when equivalent alternatives exist.
  - Verify that broad queries show source variety in judged samples.
  - Preserve strong single-host intent.

- [ ] **Fallback retrieval**
  - Use conservative normalization or broader matching when recall is low.
  - Verify that users can identify when a fallback broadens their query.
  - Avoid fallback loops and preserve the original terms.


## 14. Relevance evaluation

**Priority** · P0
**Depends on** · Product scope and Content acquisition

**Outcome** · Create a repeatable way to judge usefulness before and after changes.
**Exit gate** · The release reviewer can reproduce the evaluation report.
**Tracking** · Required before public launch.

- [ ] **Query sets**
  - Build navigational, informational, long-tail, and no-match sets.
  - Verify that each query has an intent label and expected corpus scope.
  - Include ambiguous and misspelled queries.

- [ ] **Judgment rubric**
  - Define relevance grades with examples for each score.
  - Verify that reviewers can independently grade the same samples.
  - Resolve disagreements with written guidance.

- [ ] **Offline metrics**
  - Track top-rank accuracy, nDCG, and zero-result rate by segment.
  - Verify that reports identify changed queries and aggregate movement.
  - Keep held-out queries out of tuning.

- [ ] **Latency baselines**
  - Measure warm and cold request distributions on a fixed corpus.
  - Verify that changes can be compared against the same fixture workload.
  - Separate engine time from API overhead.

- [ ] **Regression review**
  - Set measurable tolerances and review material segment declines.
  - Verify that a failing report identifies affected queries and metrics.
  - Record justification for approved exceptions.

- [ ] **Feedback loop**
  - Triage quality reports into corpus, retrieval, or UI fixes.
  - Verify that each validated report can become a regression fixture.
  - Redact personal query text before sharing.


## 15. Accessibility

**Priority** · P0
**Depends on** · Homepage and Results interface

**Outcome** · Make core search tasks usable with assistive technology.
**Exit gate** · Keyboard and screen-reader walkthroughs pass on supported surfaces.
**Tracking** · Required before public launch.

- [ ] **Semantic structure**
  - Use landmarks, headings, forms, and native links.
  - Verify that assistive technology can navigate from input to results.
  - Use meaningful headings across filtered and empty states.

- [ ] **Focus management**
  - Preserve visible focus through navigation and controls.
  - Verify that keyboard visitors can find their position after updates.
  - Avoid moving focus on background suggestion changes.

- [ ] **Announcements**
  - Announce committed result changes and errors politely.
  - Verify that a screen reader conveys a new result state once.
  - Keep incidental rerenders out of live regions.

- [ ] **Contrast and zoom**
  - Validate text, icons, states, and interactive boundaries.
  - Verify that search and results remain usable at 200 percent zoom.
  - Test both supported color themes.

- [ ] **Pointer and motion**
  - Provide adequate touch targets and reduced-motion styles.
  - Verify that controls work without hover or motion cues.
  - Check adjacent actions for accidental activation.

- [ ] **Accessibility acceptance**
  - Run automated scans and manual task walkthroughs.
  - Verify that document defects and clear all blockers at release.
  - Include a search submission with an IME and screen reader.


## 16. Responsive design and preferences

**Priority** · P1
**Depends on** · Visual identity and Accessibility

**Outcome** · Adapt search to device constraints and visitor preferences.
**Exit gate** · Core journeys pass at selected widths and persistence settings.
**Tracking** · Schedule after the core release.

- [ ] **Mobile layout**
  - Prioritize search input and first results at narrow widths.
  - Verify that common phone viewports show the main search action immediately.
  - Account for safe areas and virtual keyboards.

- [ ] **Wide layout**
  - Constrain result text and use the sidebar for refinements.
  - Verify that reading order and text measure stay comfortable on wide displays.
  - Avoid empty columns when filters are unavailable.

- [ ] **Theme preference**
  - Support system, light, and dark choices.
  - Verify that the selected theme applies across route changes and reloads.
  - Handle storage restrictions by using the system default.

- [ ] **Results density**
  - Offer a compact display after usability testing.
  - Verify that density changes preserve focus and query state.
  - Maintain minimum touch target sizes.

- [ ] **Preference reset**
  - Provide a visible reset for locally stored settings.
  - Verify that reset returns the UI to documented defaults.
  - Keep URLs and public index state independent.

- [ ] **Responsive checks**
  - Review portrait, landscape, zoom, and coarse-pointer cases.
  - Verify that no selected viewport clips the search form or filter controls.
  - Include especially long translated labels.


## 17. Localization

**Priority** · P1
**Depends on** · Responsive design and preferences and Extraction and normalization

**Outcome** · Prepare interface and results behavior for multiple languages.
**Exit gate** · The first translated locale passes human review and query fixtures.
**Tracking** · Schedule after the core release.

- [ ] **String extraction**
  - Move interface copy into keyed translation resources.
  - Verify that the build reports missing keys for supported locales.
  - Keep translator notes for ambiguous strings.

- [ ] **Locale negotiation**
  - Resolve explicit user choice, supported browser locale, and default.
  - Verify that pages render consistently between server and browser.
  - Handle unknown locale tags gracefully.

- [ ] **Directionality**
  - Apply document direction and logical layout properties.
  - Verify that rTL fixtures preserve search input and result ordering.
  - Handle mixed-direction hostnames and punctuation.

- [ ] **Formatting**
  - Use locale-aware formatting for dates, counts, and numbers.
  - Verify that snapshots show correct formatting in supported locales.
  - Respect missing dates without placeholder ambiguity.

- [ ] **Language relevance**
  - Use locale as a documented ranking hint where appropriate.
  - Verify that explicit language filters remain predictable.
  - Measure multilingual queries separately in evaluation.

- [ ] **Translation review**
  - Check critical flows with native or fluent reviewers.
  - Verify that search, errors, settings, and help meet the release checklist.
  - Track screenshots where context affects wording.


## 18. Privacy and data lifecycle

**Priority** · P0
**Depends on** · Product scope and Project foundation

**Outcome** · Minimize retained search data and give visitors clear controls.
**Exit gate** · A reviewer can trace collection, retention, and deletion behavior.
**Tracking** · Required before public launch.

- [ ] **Data inventory**
  - List queries, IP-derived attributes, preferences, and operational events.
  - Verify that every field has a purpose, access owner, and retention setting.
  - Document third-party processors before launch.

- [ ] **Query logging**
  - Use aggregate metrics and redact raw queries from routine diagnostics.
  - Verify that a synthetic private query cannot be found in standard logs.
  - Check proxy, CDN, error, and application layers.

- [ ] **Browser storage**
  - Store only the preferences needed to honor user choices.
  - Verify that visitors can clear stored preferences through settings.
  - Keep anonymous search available when storage is disabled.

- [ ] **Analytics choice**
  - Design measurement around essential aggregate signals.
  - Verify that published documentation matches actual event collection.
  - Default optional measurement to the approved behavior.

- [ ] **Retention and deletion**
  - Enforce expiry for retained operational data.
  - Verify that a test event expires according to configured retention.
  - Include backups and log exports in the documented lifecycle.

- [ ] **Privacy help**
  - Describe shared search URLs and available privacy controls.
  - Verify that visitors can locate the explanation from the home and results pages.
  - Explain how to request removal of indexed material.


## 19. Security and abuse prevention

**Priority** · P0
**Depends on** · Search API and Content acquisition

**Outcome** · Protect query handling, ingestion, and administrative operations.
**Exit gate** · Defensive checks pass before public traffic is enabled.
**Tracking** · Required before public launch.

- [ ] **Input validation**
  - Validate payloads and use structured search parameters.
  - Verify that malformed requests return bounded validation errors.
  - Keep index operators separate from literal user text.

- [ ] **Output safety**
  - Encode untrusted text and validate all result links.
  - Verify that fixture content is shown safely in every supported card state.
  - Apply the same behavior to suggestions and snippets.

- [ ] **Fetch isolation**
  - Constrain ingestion traffic to approved public sources.
  - Verify that disallowed destinations fail at each fetch and redirect boundary.
  - Run retrieval workers with narrowly scoped credentials.

- [ ] **Admin access**
  - Require strong authentication and least-privilege operator roles.
  - Verify that read, publish, and delete privileges are independently verifiable.
  - Keep an audit record for sensitive operations.

- [ ] **Traffic controls**
  - Rate-limit public queries and protect expensive operations.
  - Verify that load tests show fair access during bursts.
  - Provide usable retry feedback for throttled visitors.

- [ ] **Dependency hygiene**
  - Pin dependencies and scan deployable artifacts.
  - Verify that a documented owner triages actionable findings.
  - Plan updates around compatibility and rollback.


## 20. Performance and capacity

**Priority** · P0
**Depends on** · Search API and Indexing pipeline

**Outcome** · Set latency and resource budgets for core search routes.
**Exit gate** · Measured performance meets launch thresholds on representative workloads.
**Tracking** · Required before public launch.

- [ ] **Page budget**
  - Define targets for interactive readiness and transferred bytes.
  - Verify that cI or a scheduled benchmark reports regressions against baseline.
  - Measure a throttled mobile profile.

- [ ] **Request budget**
  - Measure API latency across warm, cold, and empty queries.
  - Verify that percentiles are recorded from an agreed workload.
  - Separate time spent ranking and assembling result cards.

- [ ] **Asset delivery**
  - Compress text assets and cache versioned static content.
  - Verify that repeat visits avoid unnecessary static transfers.
  - Verify asset paths work after rollback.

- [ ] **Engine sizing**
  - Measure index memory, storage, and throughput growth.
  - Verify that a sizing plan covers the pilot corpus and expected load.
  - Include spare capacity for rebuilds.

- [ ] **Overload behavior**
  - Bound queues and concurrency at service boundaries.
  - Verify that requests fail promptly when capacity is exhausted.
  - Confirm normal service resumes after the surge.

- [ ] **Cost baseline**
  - Estimate infrastructure cost per workload and corpus size.
  - Verify that the launch owner can compare actual spend to the estimate.
  - Identify which limits protect monthly spend.


## 21. Observability and operations

**Priority** · P0
**Depends on** · Project foundation and Indexing pipeline

**Outcome** · Give operators enough signal to diagnose and recover quickly.
**Exit gate** · An on-call dry run demonstrates alerting and rollback.
**Tracking** · Required before public launch.

- [ ] **Service metrics**
  - Record API availability, errors, latency, and saturation.
  - Verify that dashboards expose current state and recent trends.
  - Avoid query text and unbounded dimensions in metrics.

- [ ] **Pipeline metrics**
  - Track ingest age, failures, deletions, and source coverage.
  - Verify that a stalled source is visible on the dashboard.
  - Filter out planned pauses from paging thresholds.

- [ ] **Structured logs**
  - Attach request and batch IDs to relevant error events.
  - Verify that an operator can correlate API failures with upstream behavior.
  - Verify redaction at the log sink.

- [ ] **Availability alerts**
  - Page based on impact and sustained error budgets.
  - Verify that alert tests reach the expected owner and runbook.
  - Tune duplicate alerts from dependent services.

- [ ] **Recovery rehearsals**
  - Walk through a failed deploy, stale index, and unavailable engine.
  - Verify that each rehearsal records recovery time and follow-up actions.
  - Exercise least-privilege access during the drill.

- [ ] **Backup verification**
  - Restore index inputs and essential configuration in an isolated environment.
  - Verify that a restored environment passes smoke checks.
  - Record restore time and allowable data loss.


## 22. Testing strategy

**Priority** · P0
**Depends on** · Project foundation and feature contracts

**Outcome** · Verify the normal search journey and important failures across layers.
**Exit gate** · The release candidate passes automated checks and manual acceptance.
**Tracking** · Required before public launch.

- [ ] **Unit coverage**
  - Exercise normalization, serialization, filtering, and result shaping.
  - Verify that tests cover meaningful boundaries and expected behavior.
  - Use Unicode and missing-field fixtures.

- [ ] **Integration coverage**
  - Run API tests against a representative index.
  - Verify that tests cover ingest, query, update, and deletion end to end.
  - Keep fixtures independent of production services.

- [ ] **Browser journeys**
  - Automate home to results, refining, and history navigation.
  - Verify that desktop and mobile browser configurations pass.
  - Include failure states and recovery paths.

- [ ] **Compatibility**
  - Choose supported engines and document device coverage.
  - Verify that a reviewer can reproduce any reported compatibility issue.
  - Evaluate disabled JavaScript for the basic form.

- [ ] **Resilience scenarios**
  - Simulate timeout, unavailable index, and stale response conditions.
  - Verify that the UI and API expose sensible recovery behavior.
  - Verify the visitor can retry without losing the query.

- [ ] **Test fixtures**
  - Version sanitized datasets and deterministic timestamps.
  - Verify that runs are repeatable in CI and on developer machines.
  - Review fixture rights before redistribution.


## 23. Optional search surfaces

**Priority** · P2
**Depends on** · Public pilot and Relevance evaluation

**Outcome** · Evaluate expansion after the web search baseline is stable.
**Exit gate** · Each expansion has rights, usefulness, latency, and accessibility criteria.
**Tracking** · Review after launch and approve before implementation.

- [ ] **Image search**
  - Prototype grid browsing with licensed thumbnail sources.
  - Verify that every thumbnail exposes source and usable alternative text.
  - Handle unavailable previews and removals.

- [ ] **News search**
  - Evaluate feeds with publication dates and clear attribution.
  - Verify that freshness and source coverage can be measured separately.
  - Group repeated stories where rights and UX allow.

- [ ] **Direct answers**
  - Prototype deterministic units or arithmetic responses.
  - Verify that output is checked against trusted fixtures and shows context.
  - Fall back to web results for ambiguous input.

- [ ] **Spelling assistance**
  - Show a suggested correction for high-confidence cases.
  - Verify that visitors can run the original query with one action.
  - Preserve uncommon names and multilingual terms.

- [ ] **Saved preferences sync**
  - Evaluate opt-in cross-device preferences if accounts are needed.
  - Verify that a prototype demonstrates export, deletion, and consent flows.
  - Anonymous searching remains available.

- [ ] **Search shortcuts**
  - Evaluate shortcuts for typed filters and popular destinations.
  - Verify that each shortcut is discoverable and has a documented fallback.
  - Avoid triggering shortcuts during text composition.


## 24. Deployment and launch

**Priority** · P0
**Depends on** · All P0 release gates

**Outcome** · Release in stages with measurable acceptance and rollback conditions.
**Exit gate** · The release owner signs off and a public smoke test passes.
**Tracking** · Required before public launch.

- [ ] **Environment setup**
  - Create isolated preview, staging, and production configurations.
  - Verify that each environment uses scoped credentials and its own index.
  - Document how to promote artifacts without copying secrets.

- [ ] **Domain and TLS**
  - Configure the approved Searchcraft domain and encrypted traffic.
  - Verify that hTTP redirects and certificate renewal are verified.
  - Exercise canonical URL and redirect behavior on staging.

- [ ] **Pilot release**
  - Invite a small cohort to exercise representative queries.
  - Verify that the pilot records quality, reliability, and usability findings.
  - Document whether corpus coverage explains common misses.

- [ ] **Release gates**
  - Check relevance, latency, accessibility, privacy, and permissions.
  - Verify that each gate has evidence, ownership, and a recorded outcome.
  - Keep unresolved launch blockers visible.

- [ ] **Rollout**
  - Increase traffic gradually with operational monitoring.
  - Verify that threshold breaches can trigger a documented rollback.
  - Verify frontend and index rollback independently.

- [ ] **Launch validation**
  - Run live smoke tests from at least two independent paths.
  - Verify that search, filtering, help, and error handling work on the public release.
  - Check release behavior against the approved corpus scope.


## 25. Post-launch roadmap

**Priority** · P2
**Depends on** · Deployment and launch

**Outcome** · Use observed outcomes to guide the next investment in Searchcraft.
**Exit gate** · The first review assigns owners and dates to approved follow-up work.
**Tracking** · Review after launch and approve before implementation.

- [ ] **First-week review**
  - Review availability, latency, feedback, and coverage daily during rollout.
  - Verify that findings map to owners and follow-up decisions.
  - Escalate sustained failures through the incident process.

- [ ] **Corpus expansion**
  - Prioritize sources that address recurring uncovered query intents.
  - Verify that each added source has rights and quality checks.
  - Estimate refresh and removal costs before onboarding.

- [ ] **Ranking iteration**
  - Compare ranking candidates with held-out offline judgments and a pilot.
  - Verify that changes ship only after meeting agreed guardrails.
  - Review regressions in underserved query segments.

- [ ] **Operational maturity**
  - Review incident response, capacity forecasts, and recovery exercises.
  - Verify that runbooks reflect incidents and completed rehearsals.
  - Track action items until verification.

- [ ] **Settings and help**
  - Refine controls and documentation using observed support questions.
  - Verify that updated guidance resolves common tasks in usability checks.
  - Keep terminology consistent between settings and help.

- [ ] **Roadmap maintenance**
  - Review milestones, dependencies, and deferred features on a regular cadence.
  - Verify that each retained work item has a current priority and exit criterion.
  - Close superseded items with a traceable decision.
<!-- End of roadmap -->
