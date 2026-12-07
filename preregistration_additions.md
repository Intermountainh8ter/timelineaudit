# Pre-registration additions

Dated sections are appended here before the work they describe is scored:
new sources with their extraction rule, every claim with its exact wording
and resolution rule, new hypotheses, and corrections. Nothing above a new
section is edited.

## 2026-11-16T16:22:21Z selection-audit proposal:b81d65846122ecd0fdc15e4288768bc4368c6e238f760081ecec206ab0cd4a52

Simulated; no real claim is used. One simulated world of 400 claims (seed 7, as-of 2026-01-01, the calibrated forecaster's claims from `synth_claims`). Three pick rules each draw 15 claims, 200 times: `random` (uniform without replacement, the extract-everything rule's sampling counterpart), `hit_favouring` (uniform without replacement among claims whose status is hit) and `miss_favouring` (the same among misses). For each draw the shift is the absolute difference between the picked subset's median slip (months) and the full-set median slip; the headline is the median shift over the 200 draws. Hit rate shift is reported the same way.

- Hypothesis: the hit-favouring median slip shift is at least 3.0 months (the smallest effect of interest) while the random-draw shift is below 3.0 months.
- Metric: `/selection/hit_favouring/median_abs_slip_shift_months`, with `/selection/random/median_abs_slip_shift_months` as the counterpart.
- Expected: metric at least 3.0 months, random below 3.0 months.
- Falsifier: hit-favouring shift under 3.0 months, or random shift of 3.0 months or more, at seed 7.
- Command: `cargo run --locked -q --release -- selection-audit --seed 7 --n 400 --pick 15 --draws 200 --out results/271-selection-audit.json`
- Limit: a statement about the simulated world only; it says nothing about any real grading.

## 2026-11-16T16:45:12Z power-brier proposal:cb761bbee0106b009e20670be9837ccc1db30bd65e1384c6da425474927fb069

Simulated; no real claim is used. One simulated world of 400 claims (seed 7, as-of 2026-01-01, the calibrated forecaster's claims from `synth_claims`, which states each event's true chance). For each size n in 20, 50, 100, the command draws n claims without replacement from the resolved claims, 200 times. For each draw it computes the 1000-resample percentile interval on Brier skill against the 0.5 coin (the interval used by `score`). `excludes_zero_rate` is the share of draws whose interval lower end is above zero.

- Hypothesis: in the simulated world, for the forecaster that states each event's true chance, the share of 200 simulated claim sets whose 1000-resample percentile interval on Brier skill vs the coin has a lower end above zero is at least 0.80 at 100 claims, and is lower at 20 claims than at 100 claims.
- Metric: `/power_brier/by_n/100/excludes_zero_rate`.
- Expected: metric increases with n and is at least 0.80 at n=100 (range 0.8 to 1.0).
- Falsifier: excludes_zero_rate at n=100 below 0.80, or the rate at n=20 not below the rate at n=100, at seed 7.
- Command: `cargo run --locked -q --release -- power-brier --seed 7 --n 400 --sizes 20,50,100 --draws 200 --boot 1000 --out results/274-power-brier.json`
- Limit: draws come from one finite world, so they overlap and are not independent; a statement about the simulated world only, and about the Brier measure only, not any real claim set.

## 2026-11-16T16:50:19Z brier-null proposal:cb64c5c42a9bcdd0bd9676efc7c37e0d0f86fea053e0a4dee60c7d2b8b7fcf56

Simulated; no real claim is used. The world is the one used by power-brier (400 claims, seed 7, as-of 2026-01-01, outcomes from `synth_claims`), but each claim's stated probability is replaced by a uniform random draw on [0, 1] independent of the outcome. For each size n in 20, 50, 100 the command draws n resolved claims without replacement, 200 times, and computes the 1000-resample percentile interval on Brier skill against the 0.5 coin (the interval used by `score`). `excludes_zero_rate` is the share of draws whose interval lower end is above zero.

- Hypothesis: for a forecaster whose stated probabilities are random and independent of each event's outcome, the share of 200 simulated claim sets whose interval lower end is above zero is at most 0.05 at each of 20, 50 and 100 claims, so the power-brier rates are not an artefact of the interval method.
- Metric: `/brier_null/by_n/100/excludes_zero_rate`.
- Expected: at or below 0.05 at n=100 (and at 20 and 50).
- Falsifier: excludes_zero_rate above 0.05 at any of the three sizes at seed 7.
- Command: `cargo run --locked -q --release -- brier-null --seed 7 --n 400 --sizes 20,50,100 --draws 200 --boot 1000 --out results/275-brier-null.json`
- Limit: draws come from one finite world and overlap; a statement about the simulated world and the Brier measure only, not any real claim set.

## 2026-11-16T17:05:59Z real-claims-first proposal:62a639b0be78e2cdd52f3523073dc288dc3a3727d9218b44732f5abe4f8eb364

Real input, first use. Source: the AI 2027 scenario (https://ai-2027.com, published 2025-04-03 as read from the page; the made_on date used for every claim). Sections named before being read for claims: the five dated sections of the scenario's narrative, "Mid 2025: Stumbling Agents", "Late 2025: The World's Most Expensive AI", "Early 2026: Coding Automation", "Mid 2026: China Wakes Up" and "Late 2026: AI Takes Some Jobs". Per the extraction rule in docs/PREREGISTRATION.md every sentence that asserts something will have happened by a date is entered; sentences that are narrated in the scenario's own past tense but state events in the 2025 to 2026 window count as dated claims, and a sentence with no resolution rule counts in not-checkable and is listed. Dates are read by the rule in the pre-registration (mid = 06-30, late = 12-31, early = 03-31). Resolution rules are written in a second dated section before any outcome is looked up. Scoring date 2026-11-16.

- Hypothesis: of the resolved dated claims extracted from these sections, the hit rate (share that happened on or before the stated date) is at most 0.5 at as-of 2026-11-16.
- Metric: `/groups/overall/hit_rate`.
- Expected: hit rate at most 0.5 (range 0.0 to 0.5); the count of resolved claims is reported beside it.
- Falsifier: a hit rate above 0.5 on the extracted resolved claims. If fewer than 5 claims resolve the result is inconclusive and the hypothesis is not scored either way.
- Command: `cargo run --locked -q --release -- score --claims claims/claims.tsv --as-of 2026-11-16 --seed 7 --resamples 2000 --out results/278-real-claims-first.json`
- Limit: a statement about the extracted dated claims of one source; no result says when AGI will arrive. Exploratory except where H2/H3 apply.

## 2026-11-16T17:06:52Z real-claims-first-rules proposal:62a639b0be78e2cdd52f3523073dc288dc3a3727d9218b44732f5abe4f8eb364

Rules written after reading the five named sections and before any outcome was looked up. made_on is 2025-04-03 for every claim. Extraction applies the pre-registered rule: a sentence enters the table if it asserts a dated, publicly checkable event that was not already true on 2025-04-03; every other asserting sentence is counted not-checkable (its item number in the numbered list read from the page is given).

Entered claims:
- `ai2027-flop-1e27` (capability, due 2025-12-31, item 10: "OpenBrain's latest public model—Agent-0—was trained with 10^27 FLOP."). Rule: a publicly released model whose training compute is estimated at 1e27 FLOP or more in the Epoch AI notable-models data, first documented on or before 2025-12-31.
- `ai2027-market-30pct` (economy, due 2026-12-31, item 28: "The stock market has gone up 30% in 2026, led by OpenBrain, Nvidia…"). Rule: the S&P 500 price return for calendar 2026 is 30% or more at the 2026-12-31 close. Not due at as-of 2026-11-16, so outcome `-`.
- `ai2027-dc-protest` (governance, due 2026-12-31, item 30: "…there is a 10,000 person anti-AI protest in DC."). Rule: a news report of an anti-AI protest in Washington DC with an attendance of 10,000 or more, dated on or before 2026-12-31.

Not checkable (counted, not scored): items 1, 3, 5 (already true on made_on or rejected by the parser as not a forecast: Operator, deep-research agents and a 200-dollar tier existed before 2025-04-03), 2, 4, 6, 7, 8, 9, 11 to 27 and 29, 31, 32 (descriptive, relative or about the scenario's fictional companies, or China's compute shares with no public measure; item 12 and 15 have no cheap public rule). Total not checkable: 29 of 32 listed items.

## 2026-11-16T17:07:14Z real-claims-first-lookup proposal:62a639b0be78e2cdd52f3523073dc288dc3a3727d9218b44732f5abe4f8eb364

Outcome lookups, rules unchanged. `ai2027-flop-1e27`: Epoch AI notable-models CSV (https://epoch.ai/data/notable_ai_models.csv, 1094 rows, latest publication date 2026-11-10): the largest estimate published on or before 2025-12-31 is 5.0e26 FLOP (Grok 4, 2025-07-09); the only entry at 9.4e26 (GPT-6 Astra, 2026-09-03) is later and below 1e27. No qualifying model: outcome `-`, overdue, counted as a miss. `ai2027-market-30pct` and `ai2027-dc-protest` are due 2026-12-31, after the as-of date, so outcome `-` (open); the protest lookup was one failed web search and no report was found, so it is not evidence either way. Expected consequence under the pre-registered stop rule: fewer than 5 resolved claims, result inconclusive.

## 2026-11-16T18:54:46Z slack-sensitivity proposal:0d1870a505249f636217fc4ab6a27ffb0a0e6985eb33c9e7c25f095a30ecca85

Motivation: the authors of the scenario say 2027 was a mode and not a median, so a dated claim can be scored under more than one reading of its date. This section fixes a SIMULATED check of how much the reading matters, before any real claim is scored under a window.

- Hypothesis: on the 400-claim simulated world (seed 7, calibrated forecaster, as-of 2026-01-01), widening the on-time window from the stated date to stated date plus 90 days turns between 20 and 40 miss verdicts into hits.
- Metric: `/sensitivity/by_slack_days/90/miss_to_hit_count`.
- Expected: at least 20 and at most 40 (about 30 expected from a delay uniform on 1 to 600 days).
- Falsifier: the count at 90 days slack below 20 or above 40 at seed 7, or the count not non-decreasing across slack 0, 30, 90, 180.
- Command: `cargo run --locked -q --release -- slack-sensitivity --seed 7 --n 400 --slacks 0,30,90,180 --as-of 2026-01-01 --out results/287-slack-sensitivity.json`
- Limit: a statement about one simulated world and the date-reading rule only; no real claim is scored.

## 2026-11-16T19:39:38Z aggregation-audit proposal:cfa866f28e0909f60388bef844657272574a62dde3e260b8558b4c91523dd5fd

Motivation: a headline hit rate can be pooled over claims or averaged over classes, and the two differ when classes have uneven counts. This section fixes a SIMULATED check of how far apart they sit on small draws, before any real claim set is aggregated both ways.

- Hypothesis: on the 400-claim simulated world (seed 7, calibrated forecaster, as-of 2026-01-01), for 200 draws of 15 resolved claims without replacement, the median over draws of the absolute difference between the pooled hit rate and the unweighted mean of per-class hit rates (classes present in the draw) is at least 0.02.
- Metric: `/aggregation/median_abs_gap`.
- Expected: at least 0.02 (range 0.02 to 0.2; about 0.04 expected from uneven class counts of about 2.5 claims per class).
- Falsifier: median_abs_gap below 0.02 at seed 7.
- Command: `cargo run --locked -q --release -- aggregation-audit --seed 7 --n 400 --pick 15 --draws 200 --as-of 2026-01-01 --out results/294-aggregation-audit.json`
- Limit: a statement about one simulated world and the aggregation unit only; no real claim is scored.

## 2026-11-18T22:07:01Z convention-audit proposal:ad382c57568b829baec43d42d1168122fdd2b70a8489f2dd02cb1f484ddc00ff

Motivation: a median slip can keep overdue never-happened claims as censored lower bounds or drop them, and the two conventions differ. This section fixes a SIMULATED check of how far apart they sit per class, before any real claim set is scored both ways.

- Hypothesis: on the 400-claim simulated world (seed 7, calibrated forecaster, as-of 2026-01-01), dropping overdue never-happened claims from the slip calculation lowers the capability-class median slip by at least 0.5 months relative to keeping them as censored lower bounds.
- Metric: `/by_class/capability/median_slip_gap_months` (keep-censored minus drop).
- Expected: at least 0.5 months (range 0.5 to 24).
- Falsifier: a capability-class gap below 0.5 months at seed 7.
- Command: `cargo run --locked -q --release -- convention-audit --seed 7 --n 400 --as-of 2026-01-01 --out results/448-censor-convention.json`
- Limit: a statement about one simulated world and the slip convention only; the share of never-happened claims in the simulation is whatever the generator produces, not a fixed 30 percent. No real claim is scored.

## 2026-11-18T22:28:17Z lead-audit-censored proposal:816798b410620be8a7bd56efd9dc014303747f41ab2f2e137e8ecba0495aca22

Motivation: the earlier lead-audit run placed every due date before its as-of date, so no claim stayed open. This section fixes a SIMULATED check with claims made 450 days before the as-of date, so long-lead due dates fall after it, and open claims are counted as right-censored rather than dropped.

- Hypothesis: on a 400-claim simulated world (seed 7, calibrated forecaster, claims made 450 days before the as-of date 2025-09-01), the share of claims resolved (hit or miss, not open) is lower for long-lead claims (lead over 365 days) than for short-lead ones by at least 0.2.
- Metric: `/long_minus_short_resolved_share` (long minus short).
- Expected: at most -0.2 (range -1.0 to -0.2).
- Falsifier: a long-minus-short resolved share above -0.2 at seed 7.
- Command: `cargo run --locked -q --release -- lead-audit-censored --seed 7 --n 400 --as-of 2025-09-01 --out results/452-lead-censored.json`
- Limit: a statement about one simulated world and the lead-time split only; the world differs from the 1100-day world used by other audits. No real claim is scored.

## 2026-11-18T22:39:12Z km-slip proposal:98cc4481bcc8b388ccc029925f1f939d0b78071cf0af3269bf07815fb55e072b

Motivation: a slip estimate that drops open claims is biased when events are still pending. This section fixes a SIMULATED check of how far a naive median over resolved long-lead claims sits from a Kaplan-Meier median that treats open and overdue-never-happened claims as right-censored at as-of minus due date.

- Hypothesis: on the 400-claim simulated world (seed 7, calibrated forecaster, claims made 450 days before the as-of date 2025-09-01), the naive median slip over resolved long-lead claims (lead over 365 days; occurred claims only) is lower than the censoring-aware Kaplan-Meier median slip by at least 0.5 months.
- Metric: `/bias/long_naive_minus_km_median_months` (naive minus censoring-aware).
- Expected: at most -0.5 months (range -24 to -0.5).
- Falsifier: a long-lead naive-minus-censoring-aware median above -0.5 months at seed 7. An undefined Kaplan-Meier median (survival never reaches one half) is reported as null and does not support the hypothesis.
- Command: `cargo run --locked -q --release -- km-slip --seed 7 --n 400 --as-of 2025-09-01 --out results/455-km-slip.json`
- Limit: a statement about one simulated world and the slip estimator only. No real claim is scored.

## 2026-11-18T22:43:04Z class-mix proposal:0486d1517f66ccd09d7b2a47d5d6c633783db97211de6c49e7758b842f578599

Motivation: a pooled median slip depends on which claim classes are in the sample. This section fixes a SIMULATED check of how far the pooled median moves when the capability share of the sample is set by resampling, before any real claim set is pooled.

- Hypothesis: on the 400-claim simulated world (seed 7, calibrated forecaster, as-of 2026-01-01), resampling claims with replacement (draws of 400, 200 per share, median over draws) so the capability-class share is 0.1, 0.5 or 0.9 moves the pooled median slip by at least 0.5 months between the lowest and highest share.
- Metric: `/mix_sensitivity/pooled_range_months` (max minus min of the per-share median over draws of the pooled median slip).
- Expected: at least 0.5 months (range 0.5 to 24).
- Falsifier: a range below 0.5 months at seed 7.
- Command: `cargo run --locked -q --release -- class-mix --seed 7 --n 400 --as-of 2026-01-01 --draws 200 --out results/456-class-mix.json`
- Limit: a statement about one simulated world and the pooling convention only; the generator assigns classes by index, so any class effect is whatever the generator produces. No real claim is scored.

## 2026-11-18T22:52:13Z pace-snapshots proposal:79d89e4d7845ff334ee8690a6ee5c9c3a8cda00e767571fbb21b645e8865b6f6

Motivation: a self-graded pace figure can move between snapshots only because more claims have resolved. This section fixes a SIMULATED check on one unchanging world scored at an early and a late as-of date.

- Hypothesis: on one fixed 400-claim simulated world (seed 7, calibrated forecaster, claims made 450 days before the late as-of date 2025-09-01), the naive median slip over resolved occurred claims at the late as-of date exceeds the same estimate at the early as-of date 2025-03-01 by at least 0.5 months, while the resolved share also rises, although the world is unchanged.
- Metric: `/pace_censoring/naive_late_minus_early_median_months` (late minus early).
- Expected: at least 0.5 months (range 0.5 to 24).
- Falsifier: a late-minus-early naive median slip below 0.5 months at seed 7, or a resolved share that does not rise between the two as-of dates.
- Command: `cargo run --locked -q --release -- pace-snapshots --seed 7 --n 400 --as-of-early 2025-03-01 --as-of 2025-09-01 --out results/458-pace-snapshots.json`
- Limit: a statement about one simulated world and the naive estimator only. No real claim is scored.

## 2026-11-18T23:22:20Z group-gap proposal:7cdebb032be5c14017e9f72ed10ac78acf8a4675430649d8b02933e62d6d687d

Motivation: a fast-versus-slow comparison of timing slip is only trustworthy if the instrument recovers a known gap when claims are still open. This section fixes a SIMULATED check with a planted gap.

- Hypothesis: in a simulated world (seed 7, 400 claims, half per group, claims made 450 days before the as-of date 2025-09-01) where the fast group's dates are planted 2.0 months too early (slip +2.0) and the slow group's 2.0 months too late (slip -2.0), the difference in median slip (fast minus slow) measured on resolved claims only recovers the planted 4.0-month gap to within 1.0 month in absolute error.
- Metric: `/groups/gap_recovery_error` (absolute months between measured and planted gap).
- Expected: at most 1.0 month (range 0.0 to 1.0).
- Falsifier: an absolute gap recovery error above 1.0 month at seed 7.
- Command: `cargo run --release --locked -- group-gap --seed 7 --n 400 --as-of 2025-09-01 --out results/464-group-gap.json`
- Limit: a statement about one simulated world and the resolved-only estimator. Claims whose event falls after the as-of date are open and dropped. No real claim or source is scored.

## 2026-11-18T23:51:52Z ceiling-doubling proposal:0f6f09116eba6da13b5db2b3bdc0e2ac7a417759e77ac136d97bb5b938f5bdcf

Motivation: a fitted doubling time depends on the task suite, so a suite that saturates can change a pace estimate with no change in capability. This section fixes a SIMULATED check of that bias with a known true doubling time.

- Hypothesis: in a simulated exponential horizon series with a true doubling time of 6 months (37 monthly points, log2 noise of half-width 0.1), a log-linear fit on observations clipped at a ceiling inside the observed range overstates the doubling time; the bias at the lowest cap level (0.25 of the top horizon) exceeds the uncapped bias by at least 1.0 months, and the uncapped fit has absolute bias under 0.1 months.
- Metric: `/metrics/doubling_time_bias_months_at_cap` (lowest-cap bias minus uncapped bias, months).
- Expected: at least 1.0 months (range 1.0 to 24).
- Falsifier: that value below 1.0 months at seed 7, or an uncapped absolute bias of 0.1 months or more.
- Command: `cargo run --locked --release -- ceiling-doubling --seed 7 --true-doubling-months 6 --caps 0.25,0.5,0.75,1.0 --out results/471-ceiling-doubling.json`
- Limit: a statement about one simulated series and an ordinary-least-squares log fit only. No real benchmark or measured horizon is scored.

## 2026-11-18T23:55:52Z revision-audit proposal:711e1d339063c21d3c80712e4ec1f516f6e6dee9523f9c924ffbe05e70bba747

Motivation: no source scores forecasters' own revisions against what resolved. This section fixes a SIMULATED check that the instrument separates an informative revision from a noise-only one.

- Hypothesis: in a simulated world (seed 7, 400 claims resolved by the as-of date, true outcome probability uniform on [0,1]) where the prior forecast is a weak noisy signal of that probability and the revised forecast sees a less noisy partial signal, the revised forecast's Brier skill against the coin exceeds the prior's by at least 0.05, a noise-only revision (prior plus independent noise) gains no more than 0.02, and an always-0.5 responder scores exactly 0.
- Metric: `/metrics/brier_skill_revised_minus_prior` (informative reviser).
- Expected: at least 0.05 (range 0.05 to 1.0).
- Falsifier: that value below 0.05 at seed 7, or the noise-only gain above 0.02, or the always-0.5 skill not equal to 0.
- Command: `cargo run --release --locked -- revision-audit --out results/472-revision-audit.json --seed 7`
- Limit: a statement about one simulated world. No real forecast or revision is scored.

## 2026-11-18T23:59:59Z suite-refresh proposal:960979eebbf016a4c1e62399d7348772fb299e99d30bf3e3ffe75ea886e2c9cc

Motivation: a doubling-time fit depends on the task suite, so a suite refresh that shifts the level can change a pace estimate with no change in capability. This section fixes a SIMULATED check with a known true doubling time.

- Hypothesis: in a simulated exponential horizon series (seed 7, 37 monthly points, true doubling time 6 months, log2 noise of half-width 0.1) with a suite refresh at month 18 that adds a step of 1.0 log2 units to every later observation, a naive ordinary-least-squares log fit understates the doubling time by at least 0.8 months (bias at most -0.8), while a fit with a step term at the refresh has absolute bias under 0.1 months.
- Metric: `/metrics/naive_bias_months`.
- Expected: at most -0.8 months (range -3.0 to -0.8).
- Falsifier: naive bias above -0.8 months at seed 7, or an absolute bias of 0.1 months or more for the step-term fit.
- Command: `cargo run --locked --release -- suite-refresh --seed 7 --true-doubling-months 6 --refresh-month 18 --step-log2 1.0 --out results/473-suite-refresh.json`
- Limit: a statement about one simulated series, a known refresh month and an ordinary-least-squares fit only. No real benchmark or measured horizon is scored.

## 2026-11-19T00:04:30Z pace-ratio-conventions proposal:85cc63d9835f4c99462fe6f077617a41355d200ee1dfa218e3b308606aa8e4d3

Motivation: published pace ratios for quantitative AI 2027 claims differ by update, so the ratio depends on which claims and which curve are counted. This section fixes a SIMULATED check of how far three counting conventions disagree when the true ratio is known.

- Hypothesis: on a simulated set of 40 quantitative claims (seed 7) with a known true pace ratio of 0.65, heavy-tailed per-claim ratios and 20% of claims graded against a wrong curve, the maximum minus minimum pace ratio across mean-of-ratios, ratio-of-sums and median-of-ratios is at least 0.10, and with no mis-graded claims the spread is smaller than with them.
- Metric: `/convention_spread/max_minus_min_pace_ratio`.
- Expected: at least 0.10 (range 0.10 to 1.0).
- Falsifier: that value below 0.10 at seed 7, or a spread with mis-grading that is not larger than the spread without it.
- Command: `cargo run --locked -q --release -- pace-ratio-conventions --seed 7 --n 40 --true-ratio 0.65 --misgrade-share 0.2 --out results/474-pace-ratio-conventions.json`
- Limit: a statement about one simulated claim set. No real claim, grading or source is scored.

## 2026-11-19T00:08:30Z fit-points proposal:e1e92e2ee2af450812ed8391fbbb5671d4032cc13c4253f730fc82bdaa803c4c

Motivation: a faster doubling-time estimate is said to rest on few recent points, so the error of a projected date should depend on how many points enter the fit. This section fixes a SIMULATED check with a known true doubling time.

- Hypothesis: in simulated monthly log2-horizon series (seed 7, 500 replicate series, true doubling time 6 months, triangular log2 noise of half-width 0.1, fit on the last n of 37 points, projection to month 60), the median absolute error of the projected date when fitting the last 6 points is at least twice the error when fitting the last 20 points.
- Metric: `/fit_points/projection_error_months_at_n6`.
- Expected: at least 2 times the n=20 error (range 0.5 to 12.0 months); 95% interval coverage at n=6 differs from 0.95.
- Falsifier: median absolute error at n=6 below twice that at n=20 at seed 7.
- Command: `cargo run --release --locked -- fit-points --out results/475-fit-points.json --seed 7`
- Limit: a statement about one simulated series family with correct exponential form and an ordinary-least-squares fit. Interval coverage is that of the 95% confidence interval for the fitted level at month 60, with Student t critical values. No real benchmark or measured horizon is scored.

## 2026-11-19T00:12:50Z snapshot-count proposal:07dc6863e74ea61e061d2d3727829c785c772308a0607fcc4593e5d471250f1c

Motivation: third-party trackers count confirmed predictions differently on different snapshots, so a hit count depends on the snapshot date and the counting method. This section fixes a SIMULATED check of which moves the count more.

- Hypothesis: in one simulated world of 400 claims (seed 7, claims made 2024-06-01, due dates spread over time), the spread in confirmed-claim count across four as-of snapshots six months apart (2025-01-01, 2025-07-01, 2026-01-01, 2026-07-01; strict rule, zero slack) exceeds the largest strict-versus-90-day-slack count difference at any single snapshot, so the snapshot date moves a tracker's count more than its counting convention does.
- Metric: `/snapshot_audit/count_spread_snapshot_only`.
- Expected: the ratio of count_spread_snapshot_only to count_spread_convention_only is at least 1.5 (range 1.5 to 20.0).
- Falsifier: that ratio below 1.0 at seed 7.
- Command: `cargo run --locked --release -- snapshot-count --seed 7 --n 400 --out results/476-snapshot-count.json`
- Limit: a statement about one simulated world. No real tracker, claim or grading is scored.

## 2026-11-19T00:34:00Z window-spread proposal:9f33c680b665742585039eb090235d9873bb7774756a56511551b03fea005e3f

Motivation: a measured doubling time is said to depend on the window chosen. This section fixes a SIMULATED check of how much the start year alone spreads the estimate when the truth is one constant doubling time.

- Hypothesis: on a simulated frontier with one constant true doubling time, noisy measurements and sparse early points, fitting doubling time from windows that start at four different years gives a range (max minus min) of at least 20 days across windows in the median seed, so a window-dependent doubling time alone is not evidence of acceleration.
- Metric: `/window_spread/doubling_days_range`.
- Expected: median over seeds of the range is at least 20 days (range 20 to 400).
- Falsifier: a median doubling-days range below 20 days across the four start windows.
- Command: `cargo run --release --locked -- window-spread --seed 7 --out results/481-window-spread.json`
- Limit: one simulated series family with correct exponential form and an ordinary-least-squares fit. No real benchmark or measured horizon is scored.

## 2026-11-19T00:38:12Z label-noise proposal:a2b0c0c2c445d0b144c6d9d86b1d245a8d6e90feb440d927d209e67d542a99fe

Motivation: METR names noise in human task-length estimates as the aspect it is least certain about, and critics say intervals treat human times as known. This section fixes a SIMULATED check of how noisy length labels bias a fitted horizon when the truth is known.

- Hypothesis: in a simulated suite (seed 7, 200 tasks log-uniform in length from 1 to 1000 minutes, true logistic slope 1.0 per natural-log unit of length, true 50% horizon 60 minutes, 500 replicates, one attempt per task), multiplicative log-normal noise on the length labels attenuates the fitted slope: the median log ratio of fitted to true 80% horizon at sigma 1.0 is at most -0.3, the fitted 50% horizon stays within 0.1 in absolute log ratio, and at sigma 0 the 80% log ratio is within 0.05 of zero.
- Metric: `/bias/h80_log_ratio_at_sigma_max`.
- Expected: at most -0.3 (range -2.0 to -0.3).
- Falsifier: median 80% log ratio above -0.3 at sigma 1.0, or an absolute 50% log ratio of 0.1 or more, or an absolute 80% log ratio of 0.05 or more at sigma 0.
- Command: `cargo run --release --locked -- label-noise --seed 7 --out results/482-label-noise.json`
- Limit: one simulated suite with a correct logistic form and a maximum-likelihood fit on the noisy labels. Sigma is in natural-log units of length. No real benchmark or measured horizon is scored.

## 2026-11-19T00:43:00Z difficulty-spread proposal:0e2bd5aa8198e0490d860cd44cfbf61783c05e9c23db2db14494b1e166cfb8f7

Motivation: a critique argues a typical 80% horizon is optimistic because hard tasks drag the average more than easy ones push it up. This section fixes a SIMULATED check of how far a two-parameter logistic fit's 50% and 80% horizons depart from the true marginal horizons when per-task difficulty varies around a log-linear function of length.

- Hypothesis: in a simulated suite (seed 7, 200 tasks log-uniform in length from 1 to 1000 minutes, log-odds slope 1.0 per natural-log unit of length, log-odds zero at 60 minutes, per-task difficulty offset N(0, tau^2) in log-odds, 500 replicates, one attempt per task), the median absolute log ratio of fitted to marginal 80% horizon is within 0.1 at tau 0 but at least 0.3 at tau 2, and the 50% horizon departs by less than the 80% one. Marginal horizons are computed by numerical integration of success probability over the difficulty offset.
- Metric: `/gap/fit_vs_marginal_log_ratio_at_tau_max`.
- Expected: absolute log ratio of fitted to marginal 80% horizon at tau 2 at least 0.3 (range 0.3 to 5.0).
- Falsifier: that value below 0.3, or the 50% horizon departing as much as the 80% one.
- Command: `cargo run --release --locked -- difficulty-spread --seed 7 --out results/483-difficulty-spread.json`
- Limit: one simulated suite with Gaussian difficulty offsets and a maximum-likelihood two-parameter fit. Tau is in log-odds units. No real benchmark or measured horizon is scored.

## 2026-11-19T00:52:04Z tasks-per-model proposal:cb8248a22ef0af6e918b2893de9e40f2bb8728e1e2492b10b5c35b3bbf89acc4

Motivation: a trend slope is only as stable as the number of tasks behind each model's horizon. This section fixes a SIMULATED sweep of tasks per model on a constant-exponential frontier with known doubling time.

- Hypothesis: with a true doubling time of 7 months, 8 models spaced 6 months apart, 200 replicates per setting, task lengths log-uniform from 1 to 1000 minutes, log-odds slope 1.0 per natural-log unit and one attempt per task, giving each model only 10 tasks makes the share of replicates with a wrong-sign or undefined fitted slope at least 0.05, while at 200 tasks per model that share is below 0.01, and the median absolute log error of the fitted doubling time at 10 tasks is at least 3 times that at 200 tasks. A model whose logistic fit is separable or has a non-decreasing success curve is dropped; a replicate with fewer than 3 usable models is undefined.
- Metric: `/wrong_sign_share_at_smallest_n`.
- Expected: at least 0.05 at 10 tasks per model (range 0.05 to 1.0).
- Falsifier: the share at 10 tasks below 0.05, or the share at 200 tasks at least 0.01.
- Command: `cargo run --release --locked -- tasks-per-model --seed 7 --out results/485-tasks-per-model.json`
- Limit: one simulated frontier with correct logistic form and a maximum-likelihood per-model fit followed by ordinary least squares on log horizon. No real benchmark or measured horizon is scored.

## 2026-11-19T00:55:58Z cluster-coverage proposal:da887ea192ad613a506f8c3dd36880364f484456031724eeeae71e1100343552

Motivation: METR's hierarchical bootstrap over task families, tasks and attempts is documented but no known-truth coverage check of it was found. This section fixes a SIMULATED check of how often task-level and family-level bootstrap intervals cover a known horizon when tasks in a family share a difficulty offset.

- Hypothesis: with 20 families of 5 tasks, a true 50% horizon of 60 minutes, 300 replicates per setting and 200 bootstrap resamples, when the family offset spread (sd of log-minutes) is 1.0 the 95% task-level bootstrap interval covers the true horizon in at most 0.85 of replicates, while the family-level bootstrap interval covers in at least 0.90; at spread 0 both cover in at least 0.90.
- Metric: `/task_level_coverage_at_max_clustering`.
- Expected: at most 0.85 at spread 1.0 (range 0.0 to 0.85).
- Falsifier: task-level coverage at spread 1.0 above 0.85, or family-level coverage at spread 1.0 below 0.90, or either coverage at spread 0 below 0.90.
- Command: `cargo run --release --locked -- cluster-coverage --seed 7 --out results/486-cluster-coverage.json`
- Limit: one simulated suite with correct logistic form (slope 1.0 per natural-log unit), one attempt per task, percentile intervals, maximum-likelihood fit. No real benchmark or measured horizon is scored.

## 2026-11-19T01:00:40Z task-influence proposal:dccd0987e5d23d96525b910ff5b34bb55b308eb4a5fd6512250f5ea6c2950819

Motivation: swapping one task in or out of a suite with few long tasks can move a frontier horizon estimate widely. This section fixes a SIMULATED leave-one-task-out check of how far a single task moves a fitted 50% horizon when the model's true horizon sits near the longest task length.

- Hypothesis: in a simulated suite (seed 7, 40 tasks, true 50% horizon 500 minutes, log-odds slope 1.0 per natural-log unit of length, one attempt per task, 200 suites per setting), where k tasks have length log-uniform between 500 and 1000 minutes and the other 40-k log-uniform between 1 and 500 minutes, dropping the single most influential task shifts the fitted 50% horizon by a median relative shift (abs(dropped fit - full fit) / full fit) of at least 0.25 at k = 2, and that median is at least twice the median at k = 20. Suites whose full fit is separable or has a non-negative slope are skipped; refits that fail are ignored.
- Metric: `/max_relative_shift_at_few_long_tasks`.
- Expected: at least 0.25 at k = 2 and at least twice the k = 20 value (range 0.25 to 5.0).
- Falsifier: a median max relative shift below 0.25 at k = 2, or a ratio to the k = 20 shift below 2.
- Command: `cargo run --release --locked -- task-influence --seed 7 --out results/487-task-influence.json`
- Limit: one simulated suite with correct logistic form and a maximum-likelihood two-parameter fit; relative shift is on the minutes scale and unbounded above. No real benchmark or measured horizon is scored.

## 2026-11-19T01:05:08Z baseline-censoring proposal:557152829ed927019491334cdf8ba28005893dde88f96fb4674bee834355bd0b

Motivation: METR only used successful human baselines when computing task times, so failed baselines are dropped rather than treated as censored. This section fixes a SIMULATED check of how that choice moves a fitted doubling time when baseliner failure rises with task length.

- Hypothesis: when baseliner failure chance rises with task length, taking task length from successful baselines only makes the fitted doubling time at the highest failure rate differ from the true doubling time by a median ratio of at least 1.05 (too long or too short by 5%), over 200 simulated suites. Setup: true doubling 7 months, 8 models 6 months apart (4 minutes at month 0), 100 tasks per suite with true length log-uniform 1 to 1000 minutes, 3 baseliners per task whose log time is the true log length plus N(0, 0.5^2) noise, a baseliner failing with probability fail_rate * (ln time / ln 1000) clipped to [0, 1], observed task length the geometric mean of successful baseliners' times (tasks with no success dropped), model success drawn from the true length with log-odds slope 1.0 per natural-log unit, one attempt, logistic fit of each model on observed lengths. Fail rates 0, 0.25, 0.5, 0.9; the highest is 0.9. Models with a separable or non-decreasing fit are dropped; fewer than 3 usable models makes the suite undefined.
- Metric: `/doubling_time_bias_ratio_at_max_failure_rate`.
- Expected: ratio at or above 1.05 or at or below 0.95 (range 1.05 to 3.0).
- Falsifier: a median ratio between 0.95 and 1.05 at the highest failure rate.
- Command: `cargo run --release --locked -- baseline-censoring --seed 7 --out results/488-baseline-censoring.json`
- Limit: one simulated suite family with correct logistic form, a specific failure model, and no real baseline or horizon is scored.

## 2026-11-19T01:16:26Z flagged-runs proposal:a476fd0555f89a1d4d8634f27d54271d01e90e34306643f5f614f8588aa281d9

Motivation: the estimate of a frontier model's time horizon depends on how runs flagged as cheating are scored. This section fixes a SIMULATED check of how far the fitted 50% horizon of the newest model moves across three scoring rules as the flagged share of its successes rises.

- Hypothesis: in a known-truth simulation of 8 models and 100 tasks where the newest model's flagged share of successes is raised to 0.5, the ratio of the largest to the smallest median fitted 50% horizon of that model across the three scoring rules is at least 1.5, while at a flagged share of 0 it is within 1.02 of 1. Setup: true doubling 7 months, models 6 months apart (4 minutes at month 0), 100 tasks per suite with length log-uniform 1 to 1000 minutes, success drawn with log-odds slope 1.0 per natural-log unit, one attempt, 200 suites per setting, flagged shares 0, 0.1, 0.25, 0.5. Each success of the newest model is flagged independently with the share as probability. Rules: counted (flag ignored), failure (flagged success scored as failure), dropped (flagged task removed). Separable or non-decreasing fits are skipped.
- Metric: `/horizon_spread_across_rules_at_max_flagged_share`.
- Expected: at least 1.5 (range 1.5 to 100.0).
- Falsifier: a ratio below 1.5 at flagged share 0.5, or a ratio outside 1 +/- 0.02 at flagged share 0.
- Command: `cargo run --release --locked -- flagged-runs --seed 7 --out results/490-flagged-runs.json`
- Limit: one simulated suite with correct logistic form and a specific flagging model; no real run or flag is scored.

## 2026-11-19T01:20:43Z resolver-error proposal:360b7fbb265225670ae414f876b686f47e9ceaf8d6a2cf58342fcb0ba074f987

Motivation: Bosse et al. report an automated question resolver at about 95% accuracy with no independent audit. This section fixes a SIMULATED check of how much random resolver error lowers Brier skill for a forecaster that states each event's true chance.

- Hypothesis: in a simulated world (seed 7) where the forecaster states each event's true chance, flipping 5% of resolved outcomes at random lowers median Brier skill against the coin by at least 0.10 relative to zero flips, over 500 seeded draws of 50 resolved claims. Setup: each draw generates 200 calibrated synthetic claims, keeps the first 50 resolved as of 2026-01-01, and flips each outcome when a per-claim uniform draw falls below the error rate (the same draws serve every rate, so flips are nested). Rates 0, 0.01, 0.02, 0.05, 0.1. The shift is the median over draws of skill at the rate minus skill at zero flips.
- Metric: `/brier_skill_shift_at_resolver_error` (the shift at rate 0.05).
- Expected: a decrease of at least 0.10 (range -1.0 to -0.10). A back-of-envelope expectation, not a result, is a smaller decrease, so a null is plausible.
- Falsifier: a median shift above -0.10 at rate 0.05.
- Command: `cargo run --release --locked -- resolver-error --seed 7 --out results/491-resolver-error.json`
- Limit: the fast-versus-slow group gap named in the proposal is not computed here. Errors are independent of claim and outcome; one simulated world; no real resolver is scored.

## 2026-11-19T01:24:48Z lapse-misfit proposal:787cba39b407ccb071534ca71b452ed3eceda5163f31093fe624e72d4c8a7b62

Motivation: METR notes that the 80% horizon rests on a single fitted slope that the easy and hard ends of a task suite constrain poorly. This section fixes a SIMULATED check of how an easy-end lapse (success never reaches 1) biases the standard two-parameter logistic fit's 80% horizon against its 50% horizon.

- Hypothesis: with a true easy-end lapse of 0.10, 100 tasks and one attempt each, the median log ratio of fitted to true 80% horizon has magnitude at least 0.5 while the 50% log-ratio bias stays under 0.15 in magnitude. Setup: task length log-uniform 1 to 1000 minutes, success probability (1 - lapse) * sigmoid(1.0 * (ln 60 - ln length)), 500 suites per lapse, lapse rates 0, 0.05, 0.1. True horizons are the lengths where the true curve equals 0.5 and 0.8 (defined because lapse is below 0.2). Fit: plain logistic of success on ln length; separable or non-decreasing fits are skipped.
- Metric: `/ratio_80_to_50_bias_at_max_lapse` (absolute difference between the median 80% and 50% log ratios at lapse 0.10).
- Expected: at least 0.35 (range 0.35 to 5.0).
- Falsifier: an absolute difference below 0.35 at lapse 0.10.
- Command: `cargo run --release --locked -- lapse-misfit --seed 7 --out results/492-lapse-misfit.json`
- Limit: one simulated suite with a specific lapse form and one fixed true slope; no real run or horizon is scored.

## 2026-11-19T01:29:14Z slope-misfit-coverage proposal:b62f51f6f794456196744699ee98ec794cb1e1a2b538ecc31377a8a906e2b7d0

Motivation: METR notes its bootstrap intervals capture task-distribution uncertainty but not modelling-choice uncertainty. This section fixes a SIMULATED check of the coverage of a task-resampling bootstrap interval on the fitted 50% and 80% horizons when the true log-odds slope is a multiple of 1.0.

- Hypothesis: with a true log-odds slope of 2.0 per natural-log unit (2x the baseline slope 1.0), a 90% percentile bootstrap interval (task resampling) covers the true 80% horizon in less than 0.80 of simulated suites, while 50% horizon coverage stays at or above 0.85. Setup: 100 tasks, length log-uniform 1 to 1000 minutes, success sigmoid(slope * (ln 60 - ln length)), one attempt, 200 suites per slope, 200 bootstrap resamples per suite, slope multiples 1 and 2. Fit: plain two-parameter logistic of success on ln length; separable or non-decreasing fits (suites or resamples) are skipped. Coverage is over suites with an interval of at least 100 valid resamples.
- Metric: `/coverage_80_at_max_misfit`.
- Expected: below 0.80 (range 0.0 to 0.8). A back-of-envelope expectation is that a logistic fit with a free slope stays near nominal at any slope, so a null is plausible.
- Falsifier: coverage of the true 80% horizon at slope multiple 2 of 0.80 or higher.
- Command: `cargo run --locked --release -- slope-misfit-coverage --seed 7 --out results/493-slope-misfit-coverage.json`
- Limit: the fitted slope is free, so a changed true slope is not a structural misfit of the logistic form; one simulated suite design; no real run or horizon is scored.

## 2026-11-27T18:18:40Z class-gap-power proposal:e7244dea8991aa99e53a0ae8b02e7e68ef1e435cf1dfce41f3c8e7d9340dc631

Motivation: open question 10 asks whether the on-time fraction differs between claim classes. This section fixes a SIMULATED check of how many claims per class a permutation test needs to detect a planted gap, before any real claim is split by class.

- Hypothesis: with a planted on-time probability of 0.6 for one class and 0.3 for another (gap 0.3), a two-sided permutation test on the difference in on-time fraction at alpha 0.05 rejects in fewer than 0.60 of 1000 seeded draws at 20 claims per class (and at least 0.30), while at zero planted gap (both 0.45) the rejection rate at 20 claims per class stays at or below 0.07. Setup: per draw, on-time counts are binomial for each class; the permutation p-value is exact (hypergeometric over the pooled count, two-sided on the absolute difference in fraction). Sizes 10, 20, 40 claims per class.
- Metric: `/power_at_20_per_class`; the null rate is `/null_rejection_at_20_per_class`.
- Expected: power between 0.30 and 0.60; null rejection at most 0.07.
- Falsifier: power at 20 per class below 0.30 or at least 0.60, or null rejection above 0.07, at seed 7.
- Command: `cargo run --release --locked -- class-gap-power --seed 7 --draws 1000 --out results/684-class-gap-power.json`
- Limit: on-time outcomes are independent Bernoulli draws; one planted gap; no real claim is scored. An exact test on small counts is conservative.

## 2026-11-28T03:29:36Z brier-gap-power proposal:76736ed0bc6634b680e959553c0120887a8037f1ff93b00b21c283db7dc6ddbc

Motivation: open question 11 asks whether sources differ in Brier skill. This section fixes a SIMULATED check of how many claims per source a bootstrap interval on the skill difference needs to exclude zero, before any two real sources are compared on skill.

- Hypothesis: with claim probabilities p uniform on 0.1 to 0.9, outcomes Bernoulli(p), source A stating p and source B stating 0.5 (planted skill gap about 0.213), a 95% percentile bootstrap interval (1000 resamples, each source resampled independently) on the difference in Brier skill excludes zero in at least 0.20 and fewer than 0.60 of 200 seeded draws at 50 claims per source, while at zero planted gap (both state p, on separate claim sets) the exclusion rate at 50 per source stays at or below 0.08. Sizes 20, 50, 100 claims per source.
- Metric: `/power_at_50_per_source`; the null rate is `/null_exclusion_at_50_per_source`.
- Expected: power between 0.20 and 0.60; null exclusion at most 0.08.
- Falsifier: power at 50 per source below 0.20 or at least 0.60, or null exclusion above 0.08, at seed 7.
- Command: `cargo run --release --locked -- brier-gap-power --seed 7 --draws 200 --out results/798-brier-gap-power.json`
- Limit: independent claims, one planted gap, outcomes drawn from the stated chance; no real source or claim is scored.

## 2026-11-30T12:48:05Z slip-gap-power proposal:b4bd745f85d1a0223451db3512d9bbd66a9b38208ee285073c92094ef979ac85

Motivation: open question 10 asks whether timing slip differs between capability claims and other claims. This section fixes a SIMULATED check of how many claims per class a bootstrap interval on the difference in median slip needs to exclude zero, before any real claim is split by class.

- Hypothesis: with slip in months drawn Normal(0, 3) for one class and Normal(3, 3) for the other (planted median gap 3.0 months), a 95% percentile bootstrap interval (1000 resamples, each class resampled independently) on the difference in median slip excludes zero in at least 0.50 and fewer than 0.90 of 200 seeded draws at 20 claims per class, while at zero planted gap (both Normal(0, 3)) the exclusion rate at 20 per class stays at or below 0.10. Sizes 10, 20, 40 claims per class.
- Metric: `/power_at_20_per_class`; the null rate is `/null_exclusion_at_20_per_class`.
- Expected: power between 0.50 and 0.90; null exclusion at most 0.10.
- Falsifier: power at 20 per class below 0.50 or at least 0.90, or null exclusion above 0.10, at seed 7.
- Command: `cargo run --release --locked -- slip-gap-power --seed 7 --draws 200 --out results/1163-slip-gap-power.json`
- Limit: independent normal slips, one planted gap, no censoring of overdue claims; no real claim is scored.

## 2026-11-30T13:22:38Z slip-outlier-null proposal:66025d20b48d89c91f4231a06601d82eeb24f97fec8c644cccaabca76db40ba0

Motivation: open question 10 compares median slip between claim classes. This section fixes a SIMULATED check of whether a few extreme-late claims in one class make a mean-based slip-gap interval reject a true null while the median-based interval stays near its nominal rate.

- Hypothesis: with slip in months drawn Normal(0, 3) in both classes (no planted gap) and 10% of claims in the second class replaced by a +24-month outlier, a 95% percentile bootstrap interval (1000 resamples, each class resampled independently) on the difference in MEAN slip excludes zero in at least 0.30 of 200 draws at 50 claims per class, while the interval on the difference in MEDIAN slip excludes zero in at most 0.12 of draws.
- Metric: `/median_null_exclusion_at_50_per_class`; the mean rate is `/mean_null_exclusion_at_50_per_class`.
- Expected: median exclusion at most 0.12; mean exclusion at least 0.30.
- Falsifier: median exclusion above 0.12, or mean exclusion below 0.30, at 50 claims per class at seed 7.
- Command: `cargo run --release --locked -- slip-outlier-null --seed 7 --draws 200 --out results/1169-slip-outlier-null.json`
- Limit: independent normal slips, one outlier share and size, no censoring; no real claim is scored.

## 2026-11-30T13:26:52Z slip-gap-censored-power proposal:f6bc0db63c4091473f2e5d54b6ad6f350e3bc0481af80cd04966b5fa2c854246

Motivation: open question 10 compares median slip between claim classes, and overdue claims are known only to be at least some months late. This section fixes a SIMULATED check of how much capping overdue slips at a lower bound shrinks the power of the bootstrap interval on the between-class median-slip gap.

- Hypothesis: with slip in months drawn Normal(0, 3) for one class and Normal(3, 3) for the other (planted median gap 3.0 months), and every slip above +4 months replaced by the cap +4, a 95% percentile bootstrap interval (1000 resamples, each class resampled independently) on the difference in median slip excludes zero in at least 0.30 and fewer than 0.80 of 200 seeded draws at 20 claims per class, while at zero planted gap (both Normal(0, 3), same cap) the exclusion rate at 20 per class stays at or below 0.10. Sizes 10, 20, 40 claims per class.
- Metric: `/power_at_20_per_class`; the null rate is `/null_exclusion_at_20_per_class`.
- Expected: power between 0.30 and 0.80; null exclusion at most 0.10.
- Falsifier: power at 20 per class below 0.30 or at least 0.80, or null exclusion above 0.10, at seed 7.
- Command: `cargo run --release --locked -- slip-gap-censored-power --seed 7 --draws 200 --out results/1170-slip-gap-censored-power.json`
- Limit: independent normal slips, one planted gap, one cap; no real claim is scored.

## 2026-11-30T13:40:20Z slip-spread-null proposal:7e459136d995fbdc5f05a133571ca7d85f69631a485b3f9b554b6516b104cb16

Motivation: open question 10 compares median slip between claim classes, and classes may differ in spread as well as location. This section fixes a SIMULATED check of whether unequal slip spread with the same true median inflates the false-exclusion rate of the bootstrap interval on the between-class median-slip gap.

- Hypothesis: with slip in months drawn Normal(0, 3) for one class and Normal(0, 9) for the other (same median, no planted gap, spread ratio 3), a 95% percentile bootstrap interval (1000 resamples, each class resampled independently) on the difference in median slip excludes zero in at most 0.12 of 200 seeded draws at 20 claims per class and at most 0.12 at 10 claims per class, and with a planted gap of 3.0 months added to the wide class the exclusion rate at 20 per class is at least 0.10 and below 0.50. Sizes 10, 20, 40 claims per class.
- Metric: `/null_exclusion_at_20_per_class`; the planted-gap rate is `/power_at_20_per_class`.
- Expected: null exclusion at 20 per class between 0.02 and 0.12; power between 0.10 and 0.50.
- Falsifier: null exclusion at 20 per class above 0.12 at seed 7, or planted-gap power at 20 per class outside 0.10 to 0.50.
- Command: `cargo run --release --locked -- slip-spread-null --seed 7 --draws 200 --out results/1172-slip-spread-null.json`
- Limit: independent normal slips, one spread ratio, one planted gap, no censoring; no real claim is scored.

## 2026-11-30T13:44:27Z slip-gap-unequal-n proposal:f77971dfb5197812396bf218ad9f94a421cbabb4422c7a91073b663953b44784

Motivation: open question 10 compares median slip between claim classes, and real classes differ in size. This section fixes a SIMULATED check of whether unequal claim counts (10 vs 40) cost power or inflate false exclusion in the bootstrap interval on the between-class median-slip gap, against an equal split of the same 50 claims.

- Hypothesis: with slip in months drawn Normal(0, 3) for one class and Normal(3, 3) for the other, a 95% percentile bootstrap interval (1000 resamples, each class resampled independently) on the difference in median slip excludes zero in at least 0.35 and at most 0.75 of 200 seeded draws with 10 claims in one class and 40 in the other, at least 0.10 below the exclusion rate at 25 vs 25 claims, while at zero planted gap the 10 vs 40 exclusion rate stays at or below 0.12.
- Metric: `/power_10_vs_40`; the comparison is `/power_25_vs_25` and the null rate is `/null_exclusion_10_vs_40`.
- Expected: power_10_vs_40 between 0.35 and 0.75 and at least 0.10 below power_25_vs_25; null exclusion at 10 vs 40 at most 0.12.
- Falsifier: power_10_vs_40 outside 0.35 to 0.75, or less than 0.10 below power_25_vs_25, or null exclusion at 10 vs 40 above 0.12, at seed 7.
- Command: `cargo run --release --locked -- slip-gap-unequal-n --seed 7 --draws 200 --out results/1173-slip-gap-unequal-n.json`
- Limit: independent normal slips, one planted gap, one split, no censoring; no real claim is scored.

## 2026-11-30T13:54:46Z slip-gap-rounded proposal:e520a7ca0ed418b7b78d0d94395a1e331f12c6a0f59b592d67caf5ae83dfbf58

Motivation: open question 10 compares median slip between claim classes, and a human grader records slips in whole months. This section fixes a SIMULATED check of whether rounding observed slips to whole months changes the power or false-exclusion rate of the bootstrap interval on the between-class median-slip gap.

- Hypothesis: with slip in months drawn Normal(0, 3) for one class and Normal(3, 3) for the other, 20 claims per class, a 95% percentile bootstrap interval (1000 resamples, classes resampled independently) on the difference in median slip excludes zero in 0.60 to 0.80 of 200 seeded draws when slips are rounded to whole months, within 0.08 of the exclusion rate on the same draws unrounded, and at zero planted gap the rounded exclusion rate is at most 0.10.
- Metric: `/power_rounded_20_per_class`; comparisons are `/power_unrounded_20_per_class` and `/null_exclusion_rounded_20_per_class`.
- Expected: power_rounded between 0.60 and 0.80, within 0.08 of unrounded; rounded null exclusion at most 0.10.
- Falsifier: power_rounded outside 0.60 to 0.80, or differing from unrounded by more than 0.08, or rounded null exclusion above 0.10, at seed 7.
- Command: `cargo run --release --locked -- slip-gap-rounded --seed 7 --draws 200 --out results/1174-slip-gap-rounded.json`
- Limit: independent normal slips, one planted gap, rounding to the nearest whole month; no real claim is scored.

## 2026-11-30T14:07:54Z slip-cluster-null proposal:52c2fd758b100aa20f149ebe4d3e8a8944fa41eac72797675b06639679345d9a

Motivation: open question 10 compares median slip between claim classes, and claims from one source share an offset, so they are not independent. This section fixes a SIMULATED check of whether source clustering inflates the false-exclusion rate of the independent-claim bootstrap interval on the between-class median-slip gap.

- Hypothesis: with slip in months equal to a source offset Normal(0, 3) plus claim noise Normal(0, 3), 4 sources per class with 5 claims each (20 claims per class), no planted gap, a 95% percentile bootstrap interval (1000 resamples, claims resampled independently within each class) on the difference in median slip excludes zero in 0.18 to 0.45 of 200 seeded draws, while the control with the same total variance but independent claims (Normal(0, sqrt(18))) excludes zero in at most 0.10 of draws.
- Metric: `/clustered_null_exclusion_at_20_per_class`; the control is `/independent_null_exclusion_at_20_per_class`.
- Expected: clustered null exclusion between 0.18 and 0.45; independent control at most 0.10.
- Falsifier: clustered null exclusion below 0.18 or above 0.45, or independent control above 0.10, at seed 7.
- Command: `cargo run --release --locked -- slip-cluster-null --seed 7 --draws 200 --out results/1177-slip-cluster-null.json`
- Limit: normal offsets and noise, one offset spread, 4 sources per class, no planted gap, no censoring; no real claim is scored.

## 2026-11-30T14:19:28Z slip-cluster-boot proposal:260d772f5f6b3cd522352baeaf78d8f6afa4512d094529b306a6b37386fe5e6a

Motivation: iteration 1177 found that source clustering inflates the false-exclusion rate of the independent-claim bootstrap interval on the between-class median-slip gap. This section fixes a SIMULATED check of whether resampling whole sources (cluster bootstrap) restores the nominal rate, and what it costs in power.

- Hypothesis: with slip in months equal to a source offset Normal(0, 3) plus claim noise Normal(0, 3), 4 sources per class with 5 claims each (20 claims per class), no planted gap, a 95% percentile bootstrap interval (1000 resamples) that resamples whole sources within each class, then claims within sources, on the difference in median slip excludes zero in 0.04 to 0.16 of 200 seeded draws, at least 0.03 below the claim-level rate recomputed on the same draws, and with a planted gap of 3 months the cluster interval excludes zero in at least 0.10 fewer draws than an independent-claim interval would on the same draws (a power cost).
- Metric: `/cluster_boot_null_exclusion_at_20_per_class`; comparisons are `/claim_level_null_exclusion_at_20_per_class`, `/cluster_boot_power_at_20_per_class` and `/claim_level_power_at_20_per_class`.
- Expected: cluster-bootstrap null exclusion between 0.04 and 0.16, at least 0.03 below the claim-level rate on the same draws.
- Falsifier: cluster-bootstrap null exclusion below 0.04 or above 0.16, or less than 0.03 below the claim-level exclusion rate on the same draws, at seed 7.
- Command: `cargo run --release --locked -- slip-cluster-boot --seed 7 --draws 200 --out results/1179-slip-cluster-boot.json`
- Limit: normal offsets and noise, one offset spread, 4 sources per class, one planted gap, no censoring; no real claim is scored.

## 2026-11-30T15:21:01Z claim-status proposal:042ef7e8c56ac4f8606398f16b89e3c19888f83ec095a537a2f3d73e23525037

Motivation: open question 10 needs every dated, checkable claim extracted by rule. This section fixes the extraction rule and the status rule for the section "Looking ahead to 2026 and beyond" (pending items, due by the end of 2026) of the AI Futures grading post of 2026-02-12 (https://blog.aifutures.org/p/grading-ai-2027s-2025-predictions), read live on 2026-11-30.

- Extraction rule: every sentence of that section that states a quantity or event for the end of 2026 (or "by 2026") is one claim. The row "Other benchmarks" states no end-of-2026 prediction and yields none. Quoted fragments are stored verbatim in claims/aif-2026-pending.tsv.
- Status rule, written before any lookup, as of 2026-11-30: resolved = a public source dated on or before the as-of date reports the measured end-of-2026 value for that quantity; uncheckable = a public source dated on or before the as-of date says the measuring instrument for that quantity is unreliable and is being redesigned; open = neither. The due date (2026-12-31) is after the as-of date, so no claim can be graded hit or miss by this command.
- Hypothesis: at least 3 claims are extracted, none is resolved, and the software R&D uplift claim is uncheckable because the METR uplift update (2026-02-24, https://metr.org/blog/2026-02-24-uplift-update/) says the estimate is likely a bad proxy and the study design is being changed.
- Metric: `/claims/count_by_status_and_type/not_resolved_total` (open plus uncheckable); comparison `/claims/n_claims` and `/claims/count_by_status_and_type/resolved_total`.
- Expected: not_resolved_total between 3 and 12 and equal to n_claims, resolved_total 0.
- Falsifier: any claim resolved, fewer than 3 claims extractable, or no claim uncheckable.
- Command: `cargo run --release --locked -- claim-status --claims claims/aif-2026-pending.tsv --as-of 2026-11-30 --seed 7 --out results/1193-claim-status.json`
- Limit: one post, status judged by the rule above from two public pages; no claim is graded hit or miss and no timing or Brier score is computed.

## 2026-12-04T07:41:19Z aif-2025-by-class proposal:30a747af767559619e48b6aac09d7c2f774a6105bc75cb6c89659a6c9ff89fd0

Motivation: open question 10 asks whether capability claims fare differently from deployment and economy claims. This section fixes the extraction and reading rules for the 2025-graded predictions in https://blog.aifutures.org/p/grading-ai-2027s-2025-predictions (published 2026-02-12), read on the as-of date 2026-12-04.

- Extraction rule: every AI 2027 prediction the post quotes in its quantitative and qualitative 2025 lists is one claim (13 rows; the overall "65% of the pace" figure is an aggregate and is not a claim). Fragments are stored verbatim in `claims/aif-2025-graded.tsv`; made_on is 2025-04-03 and "mid-2025" is due 2025-06-30, "late 2025" and bare 2025 are due 2025-12-31.
- Reading rule, fixed before the table is scored: the verdict is the post's own wording as relayed by a fetch tool, not a lookup of my own. Ahead, on track or "seems correct/accurate" is a hit, with the outcome date set to the due date because the post grades the period, not a day. Behind is a miss (outcome `-`, due date passed). "Mostly on track", "on track vs model, behind vs graph" and "contested" are `unclear` and are not scored. Class labels are my reading of the claim and are fixed here. The verdicts were known when this section was written, so the labels are not blind to the outcome; the check is that the rule is applied as written.
- Hypothesis: at least 8 claims are extracted and at least 3 are resolved; the capability class hit rate is at most 0.5 and below the pooled economy and deployment hit rate.
- Metric: `/groups/class:capability/hit_rate`; comparisons `/groups/class:economy/hit_rate` and `/groups/class:deployment/hit_rate`.
- Expected: capability hit rate in [0.0, 0.5], below the pooled economy and deployment hit rate.
- Falsifier: capability hit rate above 0.5, or at or above the pooled economy and deployment rate, or fewer than 8 claims extracted, or fewer than 3 resolved.
- Command: `cargo run --release --locked -- score --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --seed 7 --resamples 2000 --out results/1628-aif-2025-by-class.json`
- Limit: one post, one source, verdicts taken from the authors' own grading, small n (the Brier measure needs 20 probabilistic claims and has none here); no timing result is read as skill.

## 2026-12-05T19:22:47Z unclear-bounds proposal:c23b6a7481b6822396d985447f3a6bb50ed073409e1ba2698acd29bd905fd8bd

Motivation: the 2025-graded table (section aif-2025-by-class) leaves three verdicts `unclear`, and those are not scored. This section checks whether the capability-below-deployment-and-economy ordering depends on how they are read. No claim, label or verdict is changed; the same file is read.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04, with the 3 unclear verdicts all counted as hits (best case for capability), the capability class hit rate is at most 0.5 and still below the pooled economy and deployment hit rate; with them all counted as misses the capability hit rate is at most 0.2.
- Metric: `/unclear_bounds/class:capability/hit_rate_unclear_as_hit`; comparisons `/unclear_bounds/pooled:economy+deployment/hit_rate_unclear_as_hit` and `/unclear_bounds/class:capability/hit_rate_unclear_as_miss`.
- Expected: capability hit rate with unclear as hit equals 0.5 (range 0.45 to 0.55), below the pooled rate.
- Falsifier: capability hit rate with unclear as hit above 0.55, or at or above the pooled economy and deployment hit rate under that reading, or capability hit rate with unclear as miss above 0.2.
- Command: `cargo run --release --locked -- unclear-bounds --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --seed 7 --out results/1918-unclear-bounds.json`
- Limit: one post, one source, 13 claims, authors' own grading; reading all unclear verdicts one way is an extreme bound, not an estimate; no timing or Brier result.

## 2026-12-05T20:45:37Z horizon-uncheckable proposal:4bd90f02f85189c3cae006728884e6d0206422f2a1ce66bf71920f7da2ecf000

Motivation: open question 10. This section re-applies the status rule of section claim-status (2026-11-30) to the four pending end-2026 claims of https://blog.aifutures.org/p/grading-ai-2027s-2025-predictions, as of 2026-12-05. The rule is unchanged: resolved = a public source dated on or before the as-of date reports the measured end-of-2026 value; uncheckable = such a source says the measuring instrument is unreliable; open = neither. New input: the METR time-horizons page (https://metr.org/time-horizons/), read on the as-of date, which states that measurements above its upper reliability limit are unreliable; the two time-horizon claims describe values above that limit, so their instrument is judged unreliable by the rule. Claims are in `claims/aif-2026-pending-1926.tsv`; the file differs from the 2026-11-30 one only in the status of the two time-horizon rows.

- Hypothesis: with the rule unchanged, the two time-horizon claims are uncheckable, the uplift claim stays uncheckable, the revenue claim stays open, and none is resolved.
- Metric: `/claims/count_by_status_and_type/uncheckable_total`; comparisons `resolved_total` and `open_total` at the same path.
- Expected: uncheckable_total equals 3, resolved_total equals 0, open_total equals 1.
- Falsifier: uncheckable_total other than 3, or any claim resolved, or the METR page no longer carries the reliability statement on the as-of date.
- Command: `cargo run --release --locked -- claim-status --claims claims/aif-2026-pending-1926.tsv --as-of 2026-12-05 --seed 7 --out results/1926-horizon-uncheckable.json`
- Limit: status is my judgement by the rule from one page statement; the status is set when the file is written, so the run counts the labels and does not test them; no claim is graded hit or miss.

## 2026-12-05T23:49:44Z leave-one-out proposal:348faa5313c5eb7790e5986b9d1819b47e0803fc470fa69ee4ef79c1adbf92c5

Motivation: open question 10. Section aif-2025-by-class found the capability hit rate below the pooled economy and deployment hit rate on 13 claims; with so few claims one claim could carry that ordering. This section drops each claim in turn and recomputes both rates (hits over hits plus misses; unclear and open verdicts are not scored, as before). No claim, label or verdict is changed; the same file is read.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04, dropping any single one of the 13 claims leaves the capability hit rate below the pooled economy and deployment hit rate, and the smallest gap between them over the 13 drops is 0.333333 (range 0.30 to 0.40).
- Metric: `/leave_one_out/min_gap_pooled_minus_capability`; companion `/leave_one_out/n_drops_capability_below_pooled`.
- Expected: smallest pooled-minus-capability hit-rate gap over the 13 single-claim drops equals 0.333333, above zero in every drop.
- Falsifier: any single-claim drop in which the capability hit rate is at or above the pooled economy and deployment hit rate, or a smallest gap outside 0.30 to 0.40.
- Command: `cargo run --release --locked -- leave-one-out --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --seed 7 --out results/1955-leave-one-out.json`
- Limit: one post, one source, 13 claims, authors' own grading; a single-drop check does not cover two claims removed together; no timing or Brier result.

## 2026-12-07T00:10:30Z pooling-spread proposal:0cae6b47dc2f5618345ebff86a6d374b2b6d2781aa59d8d6681e6878feb4d15f

Motivation: open question 10. The AI Futures authors say that aggregating over individual predictions instead of categories raises their pace figure. This section asks the same of the hit rate: how far it moves when the 13 graded claims are pooled per claim, as the unweighted mean of class hit rates, or as the median of class hit rates (classes with at least one resolved claim). Unclear and open verdicts are not scored, as before. No claim, label or verdict is changed.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04 (10 resolved, 3 unclear unscored), the spread (max minus min) between the three pooled hit rates is between 0.15 and 0.25, and the median-over-classes rate is the lowest of the three.
- Metric: `/pooling_spread/max_minus_min_hit_rate`; a seeded bootstrap over claims gives an interval on the spread.
- Expected: about 0.194, within 0.15 to 0.25.
- Falsifier: a spread below 0.15 or above 0.25, or the median-over-classes rate not the lowest of the three. A bootstrap lower end below 0.05 is reported as it is and is not read as evidence that pooling matters.
- Command: `cargo run --locked --release -- pooling-spread --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --seed 7 --resamples 2000 --out results/2215-pooling-spread.json`
- Limit: one post, one source, 13 claims, authors' own grading; no timing or Brier result.

## 2026-12-07T00:19:02Z class-exact proposal:fae0481d59617ed680c5d496455fd10de6c03a1573118c2f2d9f65f1d9bd607e

Motivation: open question 10. Section leave-one-out showed the capability hit rate below the pooled economy and deployment hit rate under every single-claim drop; this section states the same ordering with an exact significance level. Under the null that the hits are assigned to resolved claims at random, the capability hit count follows a hypergeometric distribution. Unclear and open verdicts are not scored, as before. No claim, label or verdict is changed. A rerun of 2216, which failed on lint, not on the idea.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04 (10 resolved claims, 5 hits; capability 1 hit of 4, economy and deployment 4 hits of 6), the exact one-sided hypergeometric p-value for a capability hit count at or below the observed one is 0.261905 (range 0.20 to 0.30) and the exact two-sided p-value is above 0.05.
- Metric: `/class_exact/p_one_sided`; companion `/class_exact/p_two_sided`.
- Expected: p_one_sided about 0.261905, above 0.05.
- Falsifier: a one-sided exact p-value at or below 0.05, or outside 0.20 to 0.30, on the same file and as-of date.
- Command: `cargo run --locked --release -- class-exact --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --seed 7 --out results/2217-class-exact.json`
- Limit: one post, one source, authors' own grading; 10 resolved claims; a non-significant p-value is not evidence of no difference; no timing or Brier result.

## 2026-12-07T00:24:05Z lead-exact proposal:09ba6e9cc077ce40086577c776f50d2c71b67b9aff6e42d261f249172aa306be

Motivation: open question 11. The lead-time half (do short-lead claims resolve better than long-lead ones) has no owned test on real claims. This section gives the exact Fisher p-value for the hit rate of short-lead claims (due minus made under 180 days) against long-lead claims (180 days or more), resolved claims only; unclear and open verdicts are not scored, as before. No claim, label or verdict is changed.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04, short-lead (2 hits of 4 resolved) and long-lead (3 hits of 6 resolved) hit rates are not distinguishable: the two-sided Fisher p-value is at least 0.9.
- Metric: `/lead_exact/p_two_sided`; companion `/lead_exact/p_one_sided`.
- Expected: p_two_sided is at least 0.9 (range 0.9 to 1.0).
- Falsifier: a two-sided p-value below 0.9 at seed 7, or resolved counts different from 4 short-lead and 6 long-lead.
- Command: `cargo run --locked -q --release -- lead-exact --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --out results/2218-lead-exact.json --seed 7`
- Limit: one post, one source, authors' own grading; 10 resolved claims; the short-lead claims all share one due date, so lead time is confounded with that date; a non-significant p-value is not evidence of no difference; no timing or Brier result.

## 2026-12-07T00:28:56Z hit-interval proposal:eefe3ce0a9ef94c6efda666e6547f564515f0cc4f3df023e04e9fabb7c6ac74d

Motivation: open question 10. The hit rate on the real claims is a share of 10 resolved claims; this section states how wide the exact 95% Clopper-Pearson interval on it is, overall and for capability claims. Unclear and open verdicts are not scored, as before. No claim, label or verdict is changed.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04 (10 resolved claims, 5 hits; capability 1 of 4) the exact 95% interval on the overall hit rate is 0.1871 to 0.8129, width between 0.60 and 0.65, and the capability interval has width above 0.7 and its upper end is below the overall upper end.
- Metric: `/hit_interval/overall_width`; companions for the capability interval.
- Expected: overall_width about 0.626, within 0.60 to 0.65.
- Falsifier: an overall width outside 0.60 to 0.65, or resolved counts other than 10 overall and 4 capability, on the same file and as-of date.
- Command: `cargo run --locked -q --release -- hit-interval --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --out results/2219-hit-interval.json --seed 7`
- Limit: one post, one source, authors' own grading; 10 resolved claims; the interval is conditional on the claims being independent draws, which they are not; no timing or Brier result.

## 2026-12-07T00:40:18Z loo-p proposal:232324e8db35ff4fce2688dbf96b2f12aabfcf0fc1ecadcbcca1b4dfb06a7423

Motivation: open question 10. The class-exact Fisher p-value rests on few graded claims; this section drops each resolved claim in turn and recomputes it, to see whether one claim carries the reading. Unclear and open verdicts are not scored, as before. No claim, label or verdict is changed. A rerun of 2220, which failed on the run command form, not on the idea.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04, no single drop of one of the 10 resolved claims brings the capability-versus-pooled-economy-and-deployment one-sided Fisher p-value below 0.05, so the smallest p over the drops is at least 0.05.
- Metric: `/loo_p/min_p_one_sided`; companions for the largest p and the number of drops.
- Expected: min_p_one_sided stays at or above 0.05, about 0.12 (range 0.05 to 1.0).
- Falsifier: any single-claim drop yielding a one-sided p-value below 0.05.
- Command: `cargo run --locked -q --release -- loo-p --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --out results/2221-loo-p.json --seed 7`
- Limit: one post, one source, authors' own grading; 10 resolved claims; drops are not independent tests; a non-significant p-value is not evidence of no difference; no timing or Brier result.

## 2026-12-07T00:48:16Z lead-interval proposal:395c5b2131ffe1bd3a3aaf98a9e1a72e5826ff6ae920f428b2a050ab060b7c40

Motivation: open question 11. The short-lead and long-lead hit rates rest on few resolved claims; this section states the exact 95% Clopper-Pearson interval on each. Lead is due minus made, short under 180 days, as in lead-exact. Unclear and open verdicts are not scored. No claim, label or verdict is changed.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04, the exact 95% interval on the short-lead hit rate (2 of 4) has width between 0.85 and 0.88 and the long-lead interval (3 of 6) has width between 0.75 and 0.78, so the short-lead interval is wider and the two overlap almost entirely.
- Metric: `/lead_interval/short_width`; companions for the long-lead interval.
- Expected: short_width about 0.865 (range 0.85 to 0.88); long_width about 0.764.
- Falsifier: a short-lead width outside 0.85 to 0.88, or a long-lead width outside 0.75 to 0.78, or lead counts other than 2 of 4 and 3 of 6.
- Command: `cargo run --locked -q --release -- lead-interval --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --out results/2223-lead-interval.json --seed 7`
- Limit: one post, one source, authors' own grading; 10 resolved claims; short-lead claims share one due date; claims are not independent draws; no timing or Brier result.

## 2026-12-07T00:55:00Z mid-p proposal:c9f73461bdb76ac31d16e651812d97beb88ea4af4f7989c8e144b27df578ab5d

Motivation: open question 10. The class-exact one-sided Fisher p-value is conservative at small counts; this section states the less conservative mid-p value for the same comparison. Unclear and open verdicts are not scored. No claim, label or verdict is changed.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04, with capability 1 of 4 and economy plus deployment 4 of 6 resolved hits, the one-sided mid-p value (Fisher tail below the observed count plus half the observed table probability) is between 0.14 and 0.145, below the class-exact one-sided p, and above 0.05.
- Metric: `/mid_p/p_one_sided`.
- Expected: about 0.142857, within 0.14 to 0.145.
- Falsifier: a value outside 0.14 to 0.145, a value at or below 0.05, or resolved counts other than capability 1 of 4 and other 4 of 6.
- Command: `cargo run --locked -q --release -- mid-p --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --out results/2224-mid-p.json --seed 7`
- Limit: one post, one source, authors' own grading; 10 resolved claims; a non-significant p-value is not evidence of no difference; no timing or Brier result.

## 2026-12-07T01:00:10Z wilson-interval proposal:2d803cca5147219ebb83954f43f8176d380b68bfab8ffa68b571edcb8c78ac91

Motivation: open question 10. The Clopper-Pearson intervals on the hit rates are conservative at small counts; this section states the 95% Wilson score interval for the overall and capability hit rates as a narrower companion. Unclear and open verdicts are not scored. No claim, label or verdict is changed.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04 (10 resolved claims, 5 hits; capability 1 of 4), the 95% Wilson score interval on the overall hit rate has width between 0.52 and 0.54 and is narrower than the Clopper-Pearson width, and the capability Wilson interval has width between 0.64 and 0.67.
- Metric: `/wilson_interval/overall_width`; companion for the capability interval.
- Expected: overall_width about 0.526814 (range 0.52 to 0.54); capability_width about 0.653771.
- Falsifier: an overall width outside 0.52 to 0.54, or a capability width outside 0.64 to 0.67, or resolved counts other than 10 overall (5 hits) and 4 capability (1 hit).
- Command: `cargo run --locked -q --release -- wilson-interval --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --out results/2225-wilson-interval.json --seed 7`
- Limit: one post, one source, authors' own grading; 10 resolved claims; claims are not independent draws; no timing or Brier result.

## 2026-12-07T01:09:30Z agresti-coull proposal:88284ac37ee84cea444b15b664ea6703336e24ad06cf13b6a0d9df41cc4135b3

Motivation: open question 10. Clopper-Pearson and Wilson intervals already bound the hit rates; this section states the 95% Agresti-Coull interval for the overall and capability hit rates as a third companion. Unclear and open verdicts are not scored. No claim, label or verdict is changed.

- Hypothesis: on `claims/aif-2025-graded.tsv` as of 2026-12-04 (10 resolved claims, 5 hits; capability 1 of 4), the 95% Agresti-Coull interval on the overall hit rate has width between 0.52 and 0.54 (equal to the Wilson width at a hit rate of 0.5), and the capability Agresti-Coull interval has width between 0.67 and 0.69, wider than the Wilson capability width.
- Metric: `/agresti_coull/capability_width`; companion for the overall interval.
- Expected: capability_width about 0.676773 (range 0.67 to 0.69); overall_width about 0.526814.
- Falsifier: a capability width outside 0.67 to 0.69, an overall width outside 0.52 to 0.54, or resolved counts other than 10 overall (5 hits) and 4 capability (1 hit).
- Command: `cargo run --locked -q --release -- agresti-coull --claims claims/aif-2025-graded.tsv --as-of 2026-12-04 --out results/2228-agresti-coull.json --seed 7`
- Limit: one post, one source, authors' own grading; 10 resolved claims; claims are not independent draws; no timing or Brier result.
