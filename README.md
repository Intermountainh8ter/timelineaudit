# timelineaudit

A pre-registered ledger of one thing that can be checked about the claim
that artificial general intelligence, and the end of the world as we know
it, is due around 2027: **the dated predictions those forecasts make along
the way, scored against what happened.**

Whether a scenario's ending is right cannot be known before it arrives, and
this project does not claim to know. But a scenario that reaches its crisis
in 2027 also says what should be true in 2025 and 2026. Those statements
have dates, and the dates pass. timelineaudit records each one, with its
source and the rule for deciding it, and scores the record. Sources that
predict slow progress are scored by the same rules.

## What it measures

| measure | question | score | null value |
|---|---|---|---|
| hit rate | Of the claims whose date has passed, how many happened on time? | share of resolved claims | none: depends on how hard the claims were |
| timing slip | How far from the stated date did events land? | median months, observed minus stated | 0 |
| Brier skill | Were the stated probabilities better than saying 0.5 to everything? | 1 - Brier / 0.25 | 0 |

Each is reported for all claims, per source, per class of claim
(capability, deployment, economy, governance, safety) and for short-lead
and long-lead claims apart. The hypotheses, the rule for extracting claims
without cherry-picking, and the limits on what may be concluded are fixed in
[docs/PREREGISTRATION.md](docs/PREREGISTRATION.md).

## What it does not say

No result here says when AGI will arrive, or that it will not, or how
dangerous it would be. A good record on near claims does not make a far
claim true, and a poor one does not make it false.

## The degenerate-forecaster audit

Each measure is first run against forecasters that know nothing. If one of
them can pass a measure, the measure is not measuring foresight.

`results/000-baselines.json` holds that audit: 400 simulated claims, one
simulated world, five forecasters. The forecaster that states each event's
true chance has a Brier skill of 0.290669. Saying yes to everything scores
-1.06, saying no to everything -0.94, and a coin 0.0. All four share a hit
rate of 0.485, which is why the hit rate is never read as skill on its own.
A forecaster that puts every date 90 days too early shows a median slip of
3.334702 months against 0.377823, and a hit rate of 0.245. This is a
simulation; no real claim has been scored.

## The selection audit

`results/271-selection-audit.json` draws 15 claims from the same kind of
simulated world, 200 times, by three rules. Against the full set, a random
draw moves the median slip by 1.839836 months (median over draws), a
hit-favouring pick by 3.252567 months and a miss-favouring pick by 8.443532
months. Which claims are included can move a score as much as the thing
scored. This is a simulation; no real grading was examined.

## The power audit

`results/274-power-brier.json` draws claim sets of 20, 50 and 100 from the
same kind of simulated world, 200 times each, for the forecaster that states
each event's true chance. The 1000-resample interval on Brier skill against
the coin has a lower end above zero in 0.405 of draws at 20 claims, 0.75 at 50
and 0.975 at 100. Draws overlap, so they are not independent. This is a
simulation; it sets a rough minimum claim count for the Brier measure and
says nothing about any real claim set.

## The null audit

`results/275-brier-null.json` repeats the power audit for a forecaster whose
stated probabilities are random draws independent of the outcome. The
interval on Brier skill has a lower end above zero in 0.0 of draws at 20, 50
and 100 claims, with median skill of -0.429369, -0.46325 and -0.441922. The
power rates above are therefore not produced by the interval method alone.
This is a simulation, one finite world, and says nothing about any real claim
set.

## The source-gap power audit

`results/798-brier-gap-power.json` plants a Brier-skill gap between a source that states each claim's true chance and a source that says 0.5, 200 draws per size. The 1000-resample interval on the skill difference excludes zero in 0.31 of draws at 20 claims per source, 0.56 at 50 and 0.81 at 100. With no planted gap the exclusion rate is 0.075 at 20 and 50 claims per source and 0.09 at 100. This is a simulation; it sets a rough minimum claim count per source before two real sources are compared on skill, and scores no real source.

## The aggregation audit

`results/294-aggregation-audit.json` draws 15 resolved claims from the same
kind of simulated world, 200 times. The median absolute gap between the
claim-pooled hit rate and the unweighted mean of per-class hit rates is
0.05. Which unit is averaged can move a headline hit rate. This is a
simulation; no real claim set was aggregated.

## First real claims

`results/278-real-claims-first.json` scores the claims entered from the five
dated sections of the AI 2027 scenario (Mid 2025 to Late 2026), scoring date
2026-11-16. Of 32 listed items, 3 were checkable by the pre-registered rule
and 29 were counted not-checkable. Of the 3 claims, 1 is resolved and 2 are
not yet due. The resolved claim (a public model trained with 1e27 FLOP by the
end of 2025; the largest Epoch AI estimate by then is 5.0e26 FLOP) did not
happen on time, so the hit rate is 0.0 on 1 resolved claim. Fewer than 5
claims resolved, so under the pre-registered stop rule the result is
inconclusive and the hypothesis is not scored. It says nothing about when AGI
will arrive.

## Status

The scorer, the claim format and the audit exist. The claim table holds 3
claims from one source.
Claims are added one pre-registered section at a time, each with its wording
and resolution rule in `preregistration_additions.md` before its outcome is
looked up.

## Use

```
cargo test --locked
cargo run --locked --release -- baselines --seed 7 --n 400 --out results/<name>.json
cargo run --locked --release -- selection-audit --seed 7 --n 400 --pick 15 --draws 200 --out results/<name>.json
cargo run --locked --release -- power-brier --seed 7 --n 400 --sizes 20,50,100 --draws 200 --boot 1000 --out results/<name>.json
cargo run --locked --release -- check --claims claims/claims.tsv --as-of <YYYY-MM-DD>
cargo run --locked --release -- score --claims claims/claims.tsv --as-of <YYYY-MM-DD> --out results/<name>.json
```

The crate has no dependencies and builds offline. The scoring date is always
given on the command line. Results files are never overwritten.

## Licence

MIT.

## The date-reading audit

`results/287-slack-sensitivity.json` scores the same 400 simulated claims with the stated date and with the stated date plus 30, 90 and 180 days. The hit rate moves from 0.485 to 0.5175, 0.575 and 0.66, and the number of miss verdicts that become hits is 13, 36 and 70. Which reading of a date is used can move a score as much as the thing scored. This is a simulation; no real claim has been scored under a window.

## The convention audit

`results/448-censor-convention.json` scores 400 simulated claims per class
under two slip conventions: overdue never-happened claims kept as lower
bounds, or dropped. The pre-registered hypothesis, a capability-class gap of
at least 0.5 months, was not supported: the capability class has 0 censored
claims of 67 resolved, so the gap is 0.0 months. The deployment class gap is
1.412731 months (5 censored of 67) and the other class gap is 1.494867
months (3 censored of 66). The convention matters where overdue
never-happened claims sit, which is a property of the world and not of the
rule. This is a simulation, one finite world, and says nothing about any
real claim set.

## The censored lead audit

`results/452-lead-censored.json` scores 400 simulated claims made 450 days
before the as-of date 2025-09-01, so long-lead due dates fall after it and
those claims can stay open. The pre-registered hypothesis, a long-minus-short
resolved share of at most -0.2, was supported: the share is -0.638783. Short
lead claims resolve at 1.0 (137 claims, 0 open) and long-lead claims at
0.361217 (263 claims, 168 open). Median slip is -0.558522 months (short) and
-2.135524 months (long), the long figure computed on the claims that have
resolved only. A lead-time comparison on a young claim set is therefore
mostly a comparison of how much of each bin is still open. This is a
simulation, one finite world, and says nothing about any real claim set.

## The Kaplan-Meier slip audit

`results/455-km-slip.json` takes the 400-claim simulated world with claims
made 450 days before the as-of date. For long-lead claims the naive median
slip over claims that happened is -3.449692 months, against 1.281314 months
from a Kaplan-Meier median that treats claims not yet happened as
right-censored. Naive minus censoring-aware is -4.731006 months. Dropping
open claims biases the slip early. This is a simulation, one finite world,
and says nothing about any real claim set.

## The class-mix audit

`results/456-class-mix.json` resamples the 400-claim simulated world with
replacement, 200 draws of 400 per share, so the capability share is 0.1, 0.5
or 0.9. The median over draws of the pooled median slip is 0.459959 months,
-0.164271 months and -0.542094 months, a range of 1.002053 months. Which
classes are in a sample moves the pooled slip. This is a simulation, one
finite world, and says nothing about any real claim set.

## The pace-snapshot audit

`results/458-pace-snapshots.json` scores one fixed simulated 400-claim world
at two as-of dates. The share of claims resolved rises from 0.2375 on
2025-03-01 to 0.58 on 2025-09-01, and the naive median slip over occurred
claims moves from -3.613963 to -2.628337 months, a shift of 0.985626 months,
although the world did not change. A self-graded pace figure can move between
snapshots only because more claims resolved. This is a simulation and scores
no real claim.

## The group-gap audit

`results/464-group-gap.json` plants a 4.000000-month slip gap between a fast
group and a slow group in 400 simulated claims, drops the claims still open at
the as-of date, and measures the gap on the rest. The measured gap is
3.531828 months, an absolute recovery error of 0.468172 months, from 112
resolved fast claims and 150 resolved slow claims. This is a simulation, one
seed; it says nothing about any real source.

## The ceiling audit

`results/471-ceiling-doubling.json` fits a doubling time to a simulated horizon series whose true doubling time is 6 months, clipped at suite ceilings. With the cap at 0.25 of the top horizon the fit overstates the doubling time by 2.172805 months; the uncapped fit is off by -0.00149 months. The bias at the lowest cap exceeds the uncapped bias by 2.174295 months. This is a simulation of one series and says nothing about any measured horizon.

## The suite-refresh audit

`results/473-suite-refresh.json` fits a doubling time to a simulated horizon series whose true doubling time is 6 months, with a one-time level step of 1 log2 unit at month 18 of a suite refresh. The naive fit is off by -1.174877 months; a fit with a step term is off by -0.048344 months. This is a simulation of one series with a known refresh month and says nothing about any measured horizon.

## The revision audit

`results/472-revision-audit.json` scores 400 resolved simulated claims for a prior forecast, an informative revision and a noise-only revision. The informative revision's Brier skill against the coin is 0.230045 above the prior's, the noise-only revision's is -0.047939 relative to the prior's, and an always-0.5 responder scores 0.000000. This is a simulation; no real forecast or revision is scored.

## The pace-ratio audit

`results/474-pace-ratio-conventions.json` scores 40 simulated quantitative claims with a true pace ratio of 0.65, 6 of them graded against a wrong curve. Mean-of-ratios gives 0.76247, ratio-of-sums 0.739932 and median-of-ratios 0.542227, a spread of 0.220243; with no mis-graded claims the spread is 0.197523. The spread is mostly the convention, not the mis-grading. This is a simulation of one claim set and says nothing about any real grading.

## The fit-points audit

`results/475-fit-points.json` fits a doubling time to the last n of 37 monthly points in 500 simulated series with a known true doubling time of 6 months, and projects the date for a fixed level at month 60. The median absolute date error is 1.126816 months at n=6 and 0.219417 months at n=20, a ratio of 5.135492, and 1.92094 months at n=4. Coverage of the 95% interval for the fitted level is 0.948 at n=6 and 0.948 at n=20, so the interval stays near nominal while the error grows. This is a simulation with the correct model form; it says nothing about any real benchmark.

## The snapshot-count audit

`results/476-snapshot-count.json` counts confirmed claims in one fixed
simulated world of 400 claims at four as-of dates six months apart. The
strict-rule count spreads by 144 across dates; adding 90 days of slack moves
the count by at most 36 at any one date, a ratio of 4.0. The snapshot date
moved the count more than the counting rule. This is a simulation; no real
tracker is scored.

## The window audit

`results/481-window-spread.json` simulates 500 frontiers with one constant
doubling time of 210 days and triangular noise of half-width 0.3 in log2
horizon, then fits doubling time from four start windows (months 0, 12, 24
and 36). The median range across windows is 3.12176 days, and the share of
draws with a range of at least 20 days is 0.0. The pre-registered hypothesis
of at least 20 days is refuted for this setup. This is a simulation with
correct exponential form; no real measured horizon is scored.

## The label-noise audit

`results/482-label-noise.json` simulates 500 suites of 200 tasks with a true
50% horizon of 60 minutes and a true slope of 1 per natural-log unit of
length, then refits a logistic on length labels carrying log-normal noise.
At sigma 1.0 the median log ratio of fitted to true 80% horizon is -0.32816
and the median fitted slope is 0.773652; the 50% horizon log ratio is
0.064492. At sigma 0 the 80% log ratio is 0.024324. The pre-registered
hypothesis is supported for this setup: noisy labels understate the 80%
horizon far more than the 50% one. This is a simulation with correct logistic
form; no real benchmark or measured horizon is scored.

## The difficulty-spread audit

`results/483-difficulty-spread.json` simulates 500 suites of 200 tasks whose
log-odds of success carry a per-task offset of spread tau around a log-linear
function of length (true 50% horizon 60 minutes, slope 1 per natural-log unit).
It compares a two-parameter logistic fit with the true marginal horizons. At
tau 2 the median absolute log ratio of fitted to marginal 80% horizon is
0.277716, below the pre-registered 0.3, and the 50% horizon figure is
0.192547. At tau 0 the 80% figure is 0.192455, above the 0.1 the hypothesis
allowed, so the finite-sample error alone exceeds that bound. The
pre-registered hypothesis is not supported for this setup. This is a
simulation with Gaussian offsets; no real benchmark or measured horizon is
scored.

## The tasks-per-model audit

`results/485-tasks-per-model.json` simulates 8 models on a frontier with a true
doubling time of 7 months, 200 replicates per setting, and gives each model
10, 30, 100 or 200 tasks. The share of replicates with a wrong-sign or
undefined slope is 0.04 at 10 tasks and 0.0 at 200 tasks, so the pre-registered
threshold of 0.05 at 10 tasks was not reached and the hypothesis is refuted.
The median absolute log error of the fitted doubling time is 0.273536 at 10
tasks and 0.040427 at 200. This is a simulation with a correct logistic form
and says nothing about any real benchmark.

## The cluster-coverage audit

`results/486-cluster-coverage.json` draws 20 families of 5 tasks with a shared difficulty offset, 300 replicates and 200 bootstrap resamples per interval. At offset spread 1.0 the 95% task-level bootstrap interval covers the true 50% horizon in 0.876667 of replicates and the family-level interval in 0.92; at spread 0 they cover in 0.94 and 0.92. The pre-registered expectation of at most 0.85 for the task-level interval was not met. This is a simulation with one suite size; no real benchmark was scored.

## The task-influence audit

`results/487-task-influence.json` draws 200 simulated suites of 40 tasks for a model whose true 50% horizon is 500 minutes, with the longest task at 1000 minutes, and refits dropping each task in turn. With 2 tasks above the horizon the median largest relative shift in the fitted horizon is 0.424353; with 20 tasks above it, 0.152267. Dropping one task moves a horizon estimate much more when few long tasks anchor it. This is a simulation with a correct logistic form; no real benchmark was scored.

## The baseline-censoring audit

`results/488-baseline-censoring.json` draws 200 simulated suites of 100 tasks and 8 models on a frontier with a true doubling time of 7 months, takes each task's length from successful baselines only, and lets baseliner failure rise with task length. The median fitted-to-true doubling-time ratio is 0.970912 at the highest failure rate against 0.978885 with no failures, inside the pre-registered 0.95 to 1.05 band, so the hypothesis is refuted for this failure model. This is a simulation and scores no real baseline.

## The flagged-runs audit

`results/490-flagged-runs.json` simulates 8 models and 100 tasks, 200 suites per setting, and flags a share of the newest model's successes as illegitimate. Scored as counted, as failure, or dropped, the median fitted 50% horizon of that model differs across rules by a max/min ratio of 1.0 at a flagged share of 0 and 53.97484 at 0.5 (counted 254.555547 minutes, failure 4.716189, dropped 130.102285). This is a simulation with a correct logistic form; no real run or flag is scored.

## The resolver-error audit

`results/491-resolver-error.json` draws 500 sets of 50 resolved claims from a simulated world and flips a share of outcomes at random for the forecaster that states each event's true chance. Median Brier skill against the coin is 0.269191 with no flips and 0.208353 at a flip share of 0.05, a shift of -0.050605, smaller in magnitude than the pre-registered 0.10. At a flip share of 0.1 the shift is -0.097544. This is a simulation with independent errors; no real resolver is scored.

## The lapse-misfit audit

`results/492-lapse-misfit.json` draws 100 tasks, 500 times per setting, from a
simulated curve whose success never exceeds one minus an easy-end lapse, and
fits the plain two-parameter logistic. At a lapse of 0.1 the median log ratio
of fitted to true horizon is -0.167819 at 50% and -0.075915 at 80%, an absolute
gap of 0.091904, below the pre-registered 0.35. The hypothesis is refuted for
this setup. This is a simulation with one fixed slope and says nothing about
any real horizon.

## The slope-misfit coverage audit

`results/493-slope-misfit-coverage.json` draws 200 suites of 100 tasks from a
known logistic curve and builds a 90% task-resampling bootstrap interval
(200 resamples) on the fitted horizons. At a true slope twice the baseline,
coverage of the true 80% horizon is 0.835 and of the 50% horizon 0.85. The
pre-registered expectation of 80% coverage below 0.80 was not met (null
result). The fitted slope is free, so this is not a structural misfit. This is
a simulation; no real horizon is scored.

## The class-gap power audit

`results/684-class-gap-power.json` plants an on-time probability of 0.6 in one claim class and 0.3 in another, and runs an exact two-sided permutation test on the difference in on-time fraction at alpha 0.05, 1000 draws per size. At 20 claims per class the test rejects in 0.358 of draws; at 40 claims per class in 0.716, and at 10 in 0.139. With no gap (0.45 in both) it rejects in 0.025 of draws at 20 claims per class. This is a simulation with independent outcomes and one planted gap; it sets a rough minimum number of claims per class and scores no real claim.

## The slip-gap power audit

`results/1163-slip-gap-power.json` plants a 3.0-month gap in median slip between two classes of claim (slip in months Normal(0, 3) against Normal(3, 3)), 200 draws per size. The 1000-resample interval on the difference in median slip excludes zero in 0.715 of draws at 20 claims per class, 0.46 at 10 and 0.95 at 40. With no planted gap the exclusion rate is 0.025 at 20 claims per class and 0.08 at 40. This is a simulation; it sets a rough minimum claim count per class before capability claims are compared with other claims on slip, and scores no real claim.

## The slip-outlier audit

`results/1169-slip-outlier-null.json` plants no slip gap between two classes and replaces 0.1 of the second class with a 24.0-month outlier, 200 draws at 50 claims per class. The 1000-resample interval on the difference in median slip excludes zero in 0.11 of draws; the interval on the difference in mean slip excludes zero in 0.665. A median-based class comparison is therefore less moved by a few extreme-late claims than a mean-based one. This is a simulation with one outlier share and size; it scores no real claim.

## The censored slip-gap power audit

`results/1170-slip-gap-censored-power.json` repeats the class-gap power audit with every slip above +4 months replaced by the cap +4 (an overdue claim known only to be at least that late). With a planted median gap of 3.0 months, the 1000-resample interval on the difference in median slip excludes zero in 0.715 of 200 draws at 20 claims per class, 0.46 at 10 and 0.95 at 40. With no planted gap the exclusion rate is 0.025 at 20 claims per class. This is a simulation, with independent normal slips and one cap; it scores no real claim.

## The unequal-spread audit

`results/1172-slip-spread-null.json` draws slip in months from Normal(0, 3) for one class and Normal(0, 9) for the other, so the true medians are equal and only the spread differs, 200 draws per size. The 1000-resample interval on the difference in median slip excludes zero in 0.025 of draws at 20 claims per class, 0.065 at 10 and 0.08 at 40. With a planted gap of 3.0 months added to the wide class the exclusion rate is 0.215 at 20 claims per class, 0.165 at 10 and 0.32 at 40. This is a simulation; unequal spread did not inflate false exclusions here, and the planted gap is hard to detect at these sizes. It scores no real claim.

## The unequal-class-size audit

`results/1173-slip-gap-unequal-n.json` plants a 3.0-month median-slip gap between two classes with the same spread, 200 draws. The 1000-resample interval on the gap excludes zero in 0.625 of draws with 10 claims in one class and 40 in the other, against 0.81 with 25 and 25. With no planted gap the exclusion rate is 0.045 at 10 vs 40 and 0.035 at 25 vs 25. This is a simulation; it scores no real claim.

## The rounding audit

`results/1174-slip-gap-rounded.json` plants a 3.0-month median-slip gap between two classes of 20 claims each, 200 draws, and builds the 1000-resample interval on the gap from raw slips and from slips rounded to whole months on the same draws. The interval excludes zero in 0.62 of draws rounded and 0.765 unrounded, a drop of 0.145, so the pre-registered within-0.08 condition failed. With no planted gap the exclusion rate is 0.005 rounded and 0.015 unrounded. This is a simulation; it scores no real claim.

## The source-clustering audit

`results/1177-slip-cluster-null.json` gives each simulated class 4 sources with a shared slip offset (sd 3.0 months) plus claim noise (sd 3.0 months), no planted gap, 200 draws. The independent-claim 1000-resample interval on the median-slip gap excludes zero in 0.165 of draws at 20 claims per class and 0.365 at 40. The control with the same total variance and independent claims excludes zero in 0.025 at 20 and 0.04 at 40. The pre-registered range for the clustered rate at 20 claims was 0.18 to 0.45, so that hypothesis is refuted at seed 7 (0.165 is below it), though the clustered rate is still far above the control. This is a simulation; it scores no real claim.

## The cluster-bootstrap audit

`results/1179-slip-cluster-boot.json` uses the same simulated classes as the source-clustering audit (4 sources per class, offset sd 3.0 months, claim noise sd 3.0 months), 200 draws, and builds two 1000-resample intervals on the median-slip gap from the same draws: one that resamples whole sources and then claims within them, and one that resamples claims independently. With no planted gap at 20 claims per class the cluster interval excludes zero in 0.05 of draws against 0.13 for the claim-level interval, so the pre-registered range of 0.04 to 0.16 and the 0.03 margin both held. With a planted 3.0-month gap the cluster interval excludes zero in 0.215 of draws against 0.435, a power cost of 0.22. This is a simulation with 4 sources per class; it scores no real claim.

## The claim-status count

`results/1193-claim-status.json` applies the extraction rule in `preregistration_additions.md` to the "Looking ahead to 2026 and beyond" section of the AI Futures grading post of 2026-02-12, as of 2026-11-30. It extracts 4 claims, all due after the as-of date: 0 resolved, 3 open and 1 uncheckable (the software R&D uplift claim, because the METR update of 2026-02-24 says its estimate is likely a bad proxy and the study design is being changed). No claim is graded hit or miss and no score is computed; the status of each claim is a judgement under the written rule.

## The first graded claims, by class

`results/1628-aif-2025-by-class.json` scores 13 AI 2027 predictions that the AI Futures grading post of 2026-02-12 quotes for 2025 (`claims/aif-2025-graded.tsv`), using the authors' own verdicts as the outcome and the rules in `preregistration_additions.md`. 3 claims are unclear and unscored, leaving 10 resolved. The hit rate is 0.25 for capability claims (4 resolved), 1.0 for deployment (3 resolved) and 0.333333 for economy (3 resolved). Pooled economy and deployment is 4 of 6 hits. The capability interval is 0.0 to 0.75, so with this few claims the gap is not established. Class labels were assigned after the verdicts were known, one source, no probabilities, so no Brier skill is computed.

## The unclear-verdict bounds

`results/1918-unclear-bounds.json` rereads the 13 claims in `claims/aif-2025-graded.tsv` with every `unclear` verdict counted first as a hit and then as a miss. The capability hit rate is 0.25 as scored, 0.5 with unclear counted as hits and 0.166667 with unclear counted as misses. The pooled economy and deployment hit rate is 0.666667 under every reading, since none of those six claims is unclear. The ordering of capability below the pooled rate therefore does not depend on how the two unclear capability verdicts are read. This is one post, 13 claims, graded by its authors.

## The leave-one-claim-out check

`results/1955-leave-one-out.json` drops each of the 13 claims in `claims/aif-2025-graded.tsv` in turn and recomputes the capability hit rate and the pooled economy and deployment hit rate. The capability rate is below the pooled rate in 13 of 13 drops, and the smallest gap is 0.333333. One source, authors' own grading; two claims dropped together are not checked.

## The pooling audit

`results/2215-pooling-spread.json` pools the hit rate on `claims/aif-2025-graded.tsv` (13 claims, 10 resolved, as of 2026-12-04) three ways. Per claim it is 0.5; as the unweighted mean of class hit rates it is 0.527778; as the median of class hit rates it is 0.333333. The spread between the highest and lowest is 0.194444, and the median-over-classes rate is the lowest. A 2000-resample bootstrap over claims gives an interval on that spread from 0.0 to 0.545455, so with 10 resolved claims the size of the spread is not pinned down. One post, authors' own grading; no timing or Brier result.

## The class-exact test

`results/2217-class-exact.json` gives the exact hypergeometric (Fisher) test of the capability hit count against the pooled economy and deployment claims in `claims/aif-2025-graded.tsv`, as of 2026-12-04. Capability has 1 hit of 4 resolved claims and economy and deployment together 4 of 6. The one-sided p-value is 0.261905 and the two-sided p-value 0.52381. The capability-below-other ordering is therefore not distinguishable from random assignment of the hits at this claim count. One post, authors' own grading; a non-significant p-value is not evidence of no difference.

## The lead-exact test

`results/2218-lead-exact.json` gives the exact hypergeometric (Fisher) test of the short-lead hit count (due under 180 days after the claim was made) against long-lead claims in `claims/aif-2025-graded.tsv`, as of 2026-12-04. Short-lead has 2 hits of 4 resolved claims and long-lead 3 of 6. The one-sided p-value is 0.738095 and the two-sided p-value 1.000000, so no lead-time difference is detected at this claim count. One post, authors' own grading; all short-lead claims share one due date; a non-significant p-value is not evidence of no difference.

## The hit-interval

`results/2219-hit-interval.json` gives the exact (Clopper-Pearson) 95% interval on the hit rate of the resolved claims in `claims/aif-2025-graded.tsv`, as of 2026-12-04. Overall, 5 hits of 10 resolved claims give an interval of 0.187086 to 0.812914, a width of 0.625828. Capability, 1 hit of 4, gives 0.006309 to 0.80588, a width of 0.79957. The hit rate is therefore compatible with a wide range of true rates at this claim count. One post, authors' own grading; the interval treats claims as independent draws, which they are not.

## The leave-one-out class p-value

`results/2221-loo-p.json` drops each of the 10 resolved claims in `claims/aif-2025-graded.tsv` in turn (as of 2026-12-04) and recomputes the class-exact one-sided Fisher p-value. The smallest p over the drops is 0.119048 and the largest 0.404762, so no single drop brings it below 0.05. The drops are not independent tests, the grading is the source authors' own, and a non-significant p-value is not evidence of no difference.

## The lead-interval

`results/2223-lead-interval.json` gives the exact (Clopper-Pearson) 95% interval on the hit rate of short-lead (under 180 days) and long-lead claims in `claims/aif-2025-graded.tsv`, as of 2026-12-04. Short-lead, 2 hits of 4, gives 0.067586 to 0.932414, a width of 0.864828. Long-lead, 3 hits of 6, gives 0.118117 to 0.881883, a width of 0.763766. The two intervals overlap almost entirely. One post, authors' own grading; the short-lead claims share one due date; the intervals treat claims as independent draws, which they are not.

## The mid-p check

`results/2224-mid-p.json` gives the one-sided mid-p value for the capability hit count (1 of 4) against the pooled economy and deployment claims (4 of 6): 0.142857, against 0.261905 for the class-exact one-sided p-value. It stays above 0.05 on 10 resolved claims, so the capability shortfall is not distinguishable from chance even under the less conservative test. One post, authors' own grading; not evidence of no difference.

## The Wilson interval

`results/2225-wilson-interval.json` gives the 95% Wilson score interval on the hit rate of the resolved claims in `claims/aif-2025-graded.tsv`, as of 2026-12-04. Overall, 5 hits of 10 resolved claims give an interval of 0.236593 to 0.763407, a width of 0.526814, narrower than the Clopper-Pearson width of 0.625828. Capability, 1 hit of 4, gives 0.045587 to 0.699358, a width of 0.653771. One post, authors' own grading; the interval treats claims as independent draws, which they are not.

## The Agresti-Coull interval

`results/2228-agresti-coull.json` gives the 95% Agresti-Coull interval on the hit rate of the resolved claims in `claims/aif-2025-graded.tsv`, as of 2026-12-04. Overall, 5 hits of 10 resolved claims give an interval of 0.236593 to 0.763407, a width of 0.526814, equal to the Wilson width at this count. Capability, 1 hit of 4, gives 0.034086 to 0.710859, a width of 0.676773, wider than the Wilson capability width of 0.653771. One post, authors' own grading; the interval treats claims as independent draws, which they are not.
