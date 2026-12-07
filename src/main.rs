use std::process::ExitCode;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use timelineaudit::{
    aggregation_audit, agresti_coull_interval, baseline_censoring, brier_gap_power,
    ceiling_doubling, class_exact, class_gap_power, class_mix, cluster_coverage, convention_audit,
    difficulty_spread, fit_points, flagged_runs, format_date, group_gap, group_json, hit_interval,
    iso_utc, json_escape, km_slip, label_noise, lapse_misfit, lead_audit_censored, lead_exact,
    lead_interval, leave_one_out, loo_p, mid_p_one_sided, pace_ratio_conventions, pace_snapshot,
    parse_claims, parse_date, pooling_rates, pooling_spread_ci, power_brier, randomise_probs,
    resolver_error, revision_audit, score, selection_audit, slack_sensitivity, slip_cluster_boot,
    slip_cluster_null, slip_gap_censored_power, slip_gap_power, slip_gap_rounded,
    slip_gap_unequal_n, slip_outlier_null, slip_spread_null, slope_misfit_coverage, snapshot_count,
    suite_refresh, synth_claims, synth_claims_made_on, task_influence, tasks_per_model,
    unclear_bounds, wilson_interval, window_spread, Forecaster, Pick, Status,
};

const USAGE: &str = "timelineaudit: score dated claims from AGI-timeline scenarios against what happened

USAGE:
  timelineaudit pooling-spread --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7] [--resamples 2000]
      Hit rate pooled per claim, as the mean of class rates and as the median
      of class rates, with a bootstrap interval on the spread between them.

  timelineaudit class-exact --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      Exact (Fisher) p-value for the capability hit count against the pooled
      economy and deployment claims.

  timelineaudit mid-p --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
  timelineaudit loo-p --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      Smallest and largest class-exact one-sided p-value over single-claim drops.

  timelineaudit hit-interval --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      Exact (Clopper-Pearson) 95% interval on the overall and capability hit rate.

  timelineaudit wilson-interval --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      95% Wilson score interval on the overall and capability hit rates.

  timelineaudit agresti-coull --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      95% Agresti-Coull interval on the overall and capability hit rates.

  timelineaudit lead-interval --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      Exact (Clopper-Pearson) 95% interval on the short-lead and long-lead hit rates.

  timelineaudit lead-exact --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      Exact (Fisher) p-value for the short-lead (under 180 days) hit count
      against long-lead claims.

  timelineaudit leave-one-out --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      Drop each claim in turn and report the capability hit rate, the pooled
      economy and deployment hit rate and the gap between them.

  timelineaudit unclear-bounds --claims <claims.tsv> --as-of <date> --out <results.json> [--seed 7]
      Per class, and economy plus deployment pooled, the hit rate with every
      unclear verdict counted as a hit and as a miss.

  timelineaudit baselines --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400] [--resamples 2000]
      Score five simulated forecasters on one simulated world: one that knows
      each event's true chance, three that know nothing (always_yes,
      always_no, coin) and one that states every date too early. Only the
      first may show Brier skill, and only the last may show extra slip.

  timelineaudit selection-audit --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400] [--pick 15] [--draws 200]
      SIMULATED. Draw subsets of claims from one simulated world by a random
      rule, a hit-favouring rule and a miss-favouring rule, and report the
      median absolute shift of median slip and hit rate from the full set.

  timelineaudit power-brier --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400] [--sizes 20,50,100] [--draws 200] [--boot 1000]
      SIMULATED. Draw claim sets of each size from one simulated world and
      report how often the bootstrap interval on Brier skill against the coin
      has a lower end above zero.

  timelineaudit aggregation-audit --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400] [--pick 15] [--draws 200]
      SIMULATED. Draw small sets of resolved claims and report the median
      absolute gap between the claim-pooled hit rate and the mean of
      per-class hit rates.

  timelineaudit convention-audit --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400]
      SIMULATED. Per class, compare the median slip with overdue
      never-happened claims kept as lower bounds against the median with
      them dropped.

  timelineaudit class-mix --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400] [--draws 200]
      SIMULATED. Resample claims so the capability share is 0.1, 0.5 and 0.9
      and report how far the pooled median slip moves across shares.

  timelineaudit pace-snapshots --out <results.json> [--as-of-early 2025-03-01] [--as-of 2025-09-01] [--seed 7] [--n 400]
      SIMULATED. Score one fixed world (claims made 450 days before --as-of)
      at an early and a late as-of date; report resolved share and naive
      median slip at each.

  timelineaudit revision-audit --out <results.json> [--seed 7] [--n 400]
      SIMULATED. Brier skill of a prior forecast, an informative revision, a
      noise-only revision and an always-0.5 responder on resolved claims.

  timelineaudit pace-ratio-conventions --out <results.json> [--seed 7] [--n 40] [--true-ratio 0.65] [--misgrade-share 0.2]
      SIMULATED. Estimate a known pace ratio from quantitative claims under
      mean-of-ratios, ratio-of-sums and median-of-ratios, with and without a
      share of claims graded against a wrong curve.

  timelineaudit fit-points --out <results.json> [--seed 7]
  timelineaudit window-spread --out <results.json> [--seed 7]
  timelineaudit tasks-per-model --out <results.json> [--seed 7]
  timelineaudit cluster-coverage --out <results.json> [--seed 7]
  timelineaudit task-influence --out <results.json> [--seed 7]
  timelineaudit baseline-censoring --out <results.json> [--seed 7]
  timelineaudit flagged-runs --out <results.json> [--seed 7]
  timelineaudit slope-misfit-coverage --out <results.json> [--seed 7]
  timelineaudit lapse-misfit --out <results.json> [--seed 7]
  timelineaudit claim-status --claims <pending.tsv> --as-of <YYYY-MM-DD> --out <results.json> [--seed 7]
      Count pending claims by class and status (resolved, open, uncheckable).

  timelineaudit slip-cluster-boot --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
  timelineaudit slip-cluster-null --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
  timelineaudit slip-gap-rounded --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
  timelineaudit slip-gap-unequal-n --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
  timelineaudit slip-spread-null --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
  timelineaudit slip-gap-censored-power --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
  timelineaudit slip-gap-power --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
  timelineaudit slip-outlier-null --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
      SIMULATED. No planted slip gap; 10% of the second class replaced by a
      +24-month outlier. Share of draws whose bootstrap interval on the
      difference in median and in mean slip excludes zero, 50 claims per class.
  timelineaudit brier-gap-power --out <results.json> [--seed 7] [--draws 200] [--boot 1000]
      SIMULATED. Source A states each claim's true chance, source B says 0.5;
      share of draws whose bootstrap interval on the Brier-skill difference
      excludes zero at 20, 50 and 100 claims per source, with a zero-gap null.

  timelineaudit class-gap-power --out <results.json> [--seed 7] [--draws 1000]
      SIMULATED. Power of an exact permutation test for a planted on-time gap
      between two claim classes at 10, 20 and 40 claims per class, and its
      rejection rate with no gap.
  timelineaudit resolver-error --out <results.json> [--seed 7]
      SIMULATED. Flip a share of resolved outcomes at random and report the
      median shift in Brier skill of the true-chance forecaster (50 claims,
      500 draws).
      SIMULATED. 8 models on a 7-month-doubling frontier, n tasks each (10, 30,
      100, 200); share of replicates with a wrong-sign or undefined slope and
      median absolute log error of the fitted doubling time.

  timelineaudit label-noise --out <results.json> [--seed 7]
  timelineaudit difficulty-spread --out <results.json> [--seed 7]
      SIMULATED. Per-task log-odds offsets of spread tau (0, 1, 2); median
      absolute log ratio of fitted to true marginal 50% and 80% horizons.
      SIMULATED. Refit a logistic of success on log task length after
      log-normal noise on the length labels (sigma 0, 0.5, 1.0) and report the
      median log ratio of fitted to true 50% and 80% horizons.

      SIMULATED. Fit a doubling time to the last n of 37 noisy monthly points
      (n = 4, 6, 8, 12, 20) and report projection error and interval coverage.

  timelineaudit snapshot-count --out <results.json> [--seed 7] [--n 400]
      SIMULATED. Count confirmed claims in one fixed world at four as-of dates
      six months apart, with zero slack and with 90 days of slack; compare the
      spread across dates with the spread across rules.

  timelineaudit suite-refresh --out <results.json> [--seed 7] [--true-doubling-months 6] [--refresh-month 18] [--step-log2 1.0]
      SIMULATED. Fit a doubling time to a horizon series with a one-time level
      step at a suite refresh, naively and with a step term.

  timelineaudit ceiling-doubling --out <results.json> [--seed 7] [--true-doubling-months 6] [--caps 0.25,0.5,0.75,1.0]
      SIMULATED. Fit a doubling time to a noisy exponential horizon series
      clipped at suite ceilings (fractions of the top horizon); report the
      bias in months per cap and against the uncapped fit.

  timelineaudit group-gap --out <results.json> [--as-of 2025-09-01] [--seed 7] [--n 400]
      SIMULATED. A fast group planted 2.0 months late-landing and a slow group
      2.0 months early-landing, claims made 450 days before --as-of, open
      claims dropped; report how well the measured slip gap recovers 4.0.

  timelineaudit km-slip --out <results.json> [--as-of 2025-09-01] [--seed 7] [--n 400]
  timelineaudit lead-audit-censored --out <results.json> [--as-of 2025-09-01] [--seed 7] [--n 400]
      SIMULATED. Claims made 450 days before the as-of date; report resolved
      share and median slip for short-lead and long-lead claims, open claims
      counted as right-censored.

  timelineaudit slack-sensitivity --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400] [--slacks 0,30,90,180]
      SIMULATED. Score the same claims with the stated date and with the
      stated date plus each slack in days, and count the verdicts that flip
      from miss to hit.

  timelineaudit brier-null --out <results.json> [--as-of 2026-01-01] [--seed 7] [--n 400] [--sizes 20,50,100] [--draws 200] [--boot 1000]
      SIMULATED. Like power-brier, but every stated probability is a uniform
      random draw independent of the outcome; reports how often the interval
      on Brier skill against the coin still has a lower end above zero.

  timelineaudit check --claims <claims.tsv> --as-of <YYYY-MM-DD>
      Validate the claim table and print how many claims are hits, misses,
      open and unclear. Writes nothing.

  timelineaudit score --claims <claims.tsv> --as-of <YYYY-MM-DD> --out <results.json>
                      [--seed 7] [--resamples 2000] [--license <licence of the table>]
      Score the claim table. Columns, tab-separated:
      id source class made_on due_on prob outcome url
      (see docs/PREREGISTRATION.md). --as-of is required: the scoring date is
      never taken from the clock, so the result reproduces.
";

struct Args(Vec<String>);

impl Args {
    fn value(&self, flag: &str) -> Option<&str> {
        let i = self.0.iter().position(|a| a == flag)?;
        self.0.get(i + 1).map(String::as_str)
    }
    fn required(&self, flag: &str) -> Result<&str, String> {
        self.value(flag)
            .ok_or_else(|| format!("{flag} is required\n\n{USAGE}"))
    }
    fn number(&self, flag: &str, default: u64) -> Result<u64, String> {
        match self.value(flag) {
            None => Ok(default),
            Some(v) => v
                .parse()
                .map_err(|_| format!("{flag} needs a whole number, got `{v}`")),
        }
    }
}

fn provenance(started: u64, seed: u64, wall_s: f64, sources: &str) -> String {
    let command = std::env::args().collect::<Vec<_>>().join(" ");
    format!(
        "  \"provenance\": {{\"started_at\": \"{}\", \"seeds\": [{}], \"command\": \"{}\", \"hardware\": \"{} {}\", \"wall_s\": {:.3}, \"data_sources\": {}}}",
        iso_utc(started),
        seed,
        json_escape(&command),
        std::env::consts::OS,
        std::env::consts::ARCH,
        wall_s,
        sources
    )
}

fn read_claims(args: &Args) -> Result<(Vec<timelineaudit::Claim>, i64, String), String> {
    let path = args.required("--claims")?.to_string();
    let as_of = parse_date(args.required("--as-of")?)?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("read {path}: {e}"))?;
    let claims = parse_claims(&text, as_of).map_err(|e| format!("{path}: {e}"))?;
    Ok((claims, as_of, path))
}

fn run() -> Result<(), String> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = argv.first().cloned() else {
        return Err(USAGE.into());
    };
    let args = Args(argv);

    if cmd == "check" {
        let (claims, as_of, path) = read_claims(&args)?;
        let count = |s: Status| claims.iter().filter(|c| c.status(as_of) == s).count();
        println!(
            "{path}: {} claims as of {}: {} hit, {} miss, {} open, {} unclear",
            claims.len(),
            format_date(as_of),
            count(Status::Hit),
            count(Status::Miss),
            count(Status::Open),
            count(Status::Unclear)
        );
        return Ok(());
    }

    let out = args.required("--out")?.to_string();
    let seed = args.number("--seed", 7)?;
    let resamples = args.number("--resamples", 2000)? as usize;
    let started = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let clock = Instant::now();

    let body = match cmd.as_str() {
        "claim-status" => {
            let path = args.required("--claims")?.to_string();
            let as_of = parse_date(args.required("--as-of")?)?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("read {path}: {e}"))?;
            let claims =
                timelineaudit::parse_pending(&text, as_of).map_err(|e| format!("{path}: {e}"))?;
            let counts = timelineaudit::pending_counts(&claims);
            let total = |k: usize| counts.iter().map(|(_, n)| n[k]).sum::<usize>();
            let rows: Vec<String> = counts
                .iter()
                .map(|(cl, n)| {
                    format!(
                        "      \"{}\": {{\"resolved\": {}, \"open\": {}, \"uncheckable\": {}}}",
                        json_escape(cl),
                        n[0],
                        n[1],
                        n[2]
                    )
                })
                .collect();
            let ids: Vec<String> = claims
                .iter()
                .map(|c| format!("\"{}\"", json_escape(&c.id)))
                .collect();
            let uncheckable: Vec<String> = claims
                .iter()
                .filter(|c| c.status == "uncheckable")
                .map(|c| format!("\"{}\"", json_escape(&c.id)))
                .collect();
            let all_after = claims.iter().all(|c| c.due_on > as_of);
            format!(
                "  \"kind\": \"claim-status\",\n  \"simulated\": false,\n  \"as_of\": \"{}\",\n  \"claims\": {{\n    \"n_claims\": {},\n    \"ids\": [{}],\n    \"all_due_after_as_of\": {},\n    \"uncheckable_ids\": [{}],\n    \"count_by_status_and_type\": {{\n      \"resolved_total\": {},\n      \"open_total\": {},\n      \"uncheckable_total\": {},\n      \"not_resolved_total\": {},\n      \"by_class\": {{\n{}\n      }}\n    }}\n  }},\n{}",
                format_date(as_of),
                claims.len(),
                ids.join(", "),
                all_after,
                uncheckable.join(", "),
                total(0),
                total(1),
                total(2),
                total(1) + total(2),
                rows.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"https://blog.aifutures.org/p/grading-ai-2027s-2025-predictions\", \"license\": \"public blog post, quoted sentences only\"}, {\"url\": \"https://metr.org/blog/2026-02-24-uplift-update/\", \"license\": \"public blog post, quoted sentences only\"}]"
                )
            )
        }
        "baselines" => {
            let n = args.number("--n", 400)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let mut blocks = Vec::new();
            for f in Forecaster::ALL {
                // One seed for every forecaster: they face the same world.
                let claims = synth_claims(f, n, seed, as_of);
                let overall = &score(&claims, as_of, resamples, seed)[0];
                blocks.push(format!("    \"{}\": {}", f.name(), group_json(overall)));
            }
            format!(
                "  \"kind\": \"baselines\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"resamples\": {},\n  \"forecasters\": {{\n{}\n  }},\n{}",
                format_date(as_of),
                n,
                resamples,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "selection-audit" => {
            let n = args.number("--n", 400)? as usize;
            let pick = args.number("--pick", 15)? as usize;
            let draws = args.number("--draws", 200)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let claims = synth_claims(Forecaster::Calibrated, n, seed, as_of);
            let mut blocks = Vec::new();
            for rule in Pick::ALL {
                let sh =
                    selection_audit(&claims, as_of, rule, pick, draws, seed).ok_or_else(|| {
                        format!("{}: fewer than {pick} claims to pick from", rule.name())
                    })?;
                blocks.push(format!(
                    "    \"{}\": {{\"median_abs_slip_shift_months\": {:.6}, \"median_abs_hit_rate_shift\": {:.6}}}",
                    rule.name(),
                    sh.median_abs_slip_shift_months,
                    sh.median_abs_hit_rate_shift
                ));
            }
            format!(
                "  \"kind\": \"selection-audit\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"pick\": {},\n  \"draws\": {},\n  \"selection\": {{\n{}\n  }},\n{}",
                format_date(as_of),
                n,
                pick,
                draws,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slack-sensitivity" => {
            let n = args.number("--n", 400)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let slacks: Vec<i64> = args
                .value("--slacks")
                .unwrap_or("0,30,90,180")
                .split(',')
                .map(|s| {
                    s.trim()
                        .parse()
                        .map_err(|_| format!("--slacks needs whole numbers, got `{s}`"))
                })
                .collect::<Result<_, _>>()?;
            let claims = synth_claims(Forecaster::Calibrated, n, seed, as_of);
            let blocks: Vec<String> = slack_sensitivity(&claims, as_of, &slacks)
                .iter()
                .map(|r| {
                    format!(
                        "      \"{}\": {{\"hits\": {}, \"misses\": {}, \"open\": {}, \"hit_rate\": {:.6}, \"miss_to_hit_count\": {}, \"miss_to_open_count\": {}}}",
                        r.slack_days, r.hits, r.misses, r.open, r.hit_rate, r.miss_to_hit_count, r.miss_to_open_count
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"slack-sensitivity\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"sensitivity\": {{\n    \"by_slack_days\": {{\n{}\n    }}\n  }},\n{}",
                format_date(as_of),
                n,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "aggregation-audit" => {
            let n = args.number("--n", 400)? as usize;
            let pick = args.number("--pick", 15)? as usize;
            let draws = args.number("--draws", 200)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let claims = synth_claims(Forecaster::Calibrated, n, seed, as_of);
            let gap = aggregation_audit(&claims, as_of, pick, draws, seed)
                .ok_or("fewer resolved claims than --pick")?;
            format!(
                "  \"kind\": \"aggregation-audit\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"pick\": {},\n  \"draws\": {},\n  \"aggregation\": {{\"median_abs_gap\": {:.6}}},\n{}",
                format_date(as_of),
                n,
                pick,
                draws,
                gap,
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "convention-audit" => {
            let n = args.number("--n", 400)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let claims = synth_claims(Forecaster::Calibrated, n, seed, as_of);
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let blocks: Vec<String> = convention_audit(&claims, as_of)
                .iter()
                .map(|r| {
                    format!(
                        "    \"{}\": {{\"resolved\": {}, \"censored\": {}, \"keep_median_slip_months\": {}, \"drop_median_slip_months\": {}, \"median_slip_gap_months\": {}}}",
                        r.class,
                        r.resolved,
                        r.censored,
                        num(r.keep_median_months),
                        num(r.drop_median_months),
                        num(r.gap_months)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"convention-audit\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"by_class\": {{\n{}\n  }},\n{}",
                format_date(as_of),
                n,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "class-mix" => {
            let n = args.number("--n", 400)? as usize;
            let draws = args.number("--draws", 200)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let claims = synth_claims(Forecaster::Calibrated, n, seed, as_of);
            let rows = class_mix(&claims, as_of, &[0.1, 0.5, 0.9], draws, seed)
                .ok_or("a class pool has no claims with a slip")?;
            let lo = rows.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
            let hi = rows.iter().map(|r| r.1).fold(f64::NEG_INFINITY, f64::max);
            let blocks: Vec<String> = rows
                .iter()
                .map(|(s, m)| format!("      \"{s}\": {m:.6}"))
                .collect();
            format!(
                "  \"kind\": \"class-mix\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"draws\": {},\n  \"mix_sensitivity\": {{\n    \"pooled_range_months\": {:.6},\n    \"median_slip_by_capability_share\": {{\n{}\n    }}\n  }},\n{}",
                format_date(as_of),
                n,
                draws,
                hi - lo,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "pace-snapshots" => {
            let n = args.number("--n", 400)? as usize;
            let late = parse_date(args.value("--as-of").unwrap_or("2025-09-01"))?;
            let early = parse_date(args.value("--as-of-early").unwrap_or("2025-03-01"))?;
            let made_on = late - 450;
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let e = pace_snapshot(
                &synth_claims_made_on(Forecaster::Calibrated, n, seed, early, made_on),
                early,
            );
            let l = pace_snapshot(
                &synth_claims_made_on(Forecaster::Calibrated, n, seed, late, made_on),
                late,
            );
            let snap = |name: &str, d: i64, s: &timelineaudit::PaceSnapshot| {
                format!(
                    "    \"{}\": {{\"as_of\": \"{}\", \"claims\": {}, \"events\": {}, \"resolved_share\": {}, \"naive_median_months\": {}}}",
                    name,
                    format_date(d),
                    s.claims,
                    s.events,
                    num(s.resolved_share),
                    num(s.naive_median_months)
                )
            };
            format!(
                "  \"kind\": \"pace-snapshots\",\n  \"simulated\": true,\n  \"n_claims\": {},\n  \"made_days_before_as_of\": 450,\n  \"pace_censoring\": {{\"naive_late_minus_early_median_months\": {}, \"resolved_share_late_minus_early\": {}}},\n  \"snapshots\": {{\n{},\n{}\n  }},\n{}",
                n,
                num(l.naive_median_months - e.naive_median_months),
                num(l.resolved_share - e.resolved_share),
                snap("early", early, &e),
                snap("late", late, &l),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "revision-audit" => {
            let n = args.number("--n", 400)? as usize;
            if n == 0 {
                return Err("--n must be positive".into());
            }
            let r = revision_audit(seed, n);
            format!(
                "  \"kind\": \"revision-audit\",\n  \"simulated\": true,\n  \"n_claims\": {},\n  \"metrics\": {{\"brier_skill_revised_minus_prior\": {:.6}, \"brier_skill_noise_revised_minus_prior\": {:.6}, \"brier_skill_prior\": {:.6}, \"brier_skill_revised\": {:.6}, \"brier_skill_noise_revised\": {:.6}, \"brier_skill_always_half\": {:.6}}},\n{}",
                r.n,
                r.revised_skill - r.prior_skill,
                r.noise_revised_skill - r.prior_skill,
                r.prior_skill,
                r.revised_skill,
                r.noise_revised_skill,
                r.always_half_skill,
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "window-spread" => {
            let starts = [0usize, 12, 24, 36];
            let r = window_spread(seed, 210.0, 0.3, 500, &starts);
            let per: Vec<String> = starts
                .iter()
                .zip(&r.median_abs_error_days)
                .map(|(s, e)| format!("\"start_month_{s}\": {e:.6}"))
                .collect();
            format!(
                "  \"kind\": \"window-spread\",\n  \"simulated\": true,\n  \"true_doubling_days\": 210,\n  \"noise_half_width_log2\": 0.3,\n  \"replicates\": 500,\n  \"window_spread\": {{\"doubling_days_range\": {:.6}, \"share_range_at_least_20_days\": {:.6}}},\n  \"median_abs_error_days\": {{{}}},\n{}",
                r.median_range_days,
                r.share_range_at_least_20,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "label-noise" => {
            let sigmas = [0.0, 0.5, 1.0];
            let rows = label_noise(seed, 200, 500, 1.0, 60.0, &sigmas);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"sigma_{}\": {{\"h50_log_ratio\": {:.6}, \"h80_log_ratio\": {:.6}, \"median_slope\": {:.6}}}",
                        r.sigma, r.h50_log_ratio, r.h80_log_ratio, r.median_slope
                    )
                })
                .collect();
            let (r0, rm) = (&rows[0], &rows[rows.len() - 1]);
            format!(
                "  \"kind\": \"label-noise\",\n  \"simulated\": true,\n  \"tasks\": 200,\n  \"replicates\": 500,\n  \"true_slope_per_ln_length\": 1,\n  \"true_h50_minutes\": 60,\n  \"bias\": {{\"h80_log_ratio_at_sigma_max\": {:.6}, \"h50_log_ratio_at_sigma_max\": {:.6}, \"h80_log_ratio_at_sigma_0\": {:.6}, \"h50_log_ratio_at_sigma_0\": {:.6}}},\n  \"rows\": {{{}}},\n{}",
                rm.h80_log_ratio,
                rm.h50_log_ratio,
                r0.h80_log_ratio,
                r0.h50_log_ratio,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "cluster-coverage" => {
            let spreads = [0.0, 0.5, 1.0];
            let rows = cluster_coverage(seed, 20, 5, 300, 200, 60.0, &spreads);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"spread_{}\": {{\"task_level_coverage\": {:.6}, \"family_level_coverage\": {:.6}, \"valid_replicates\": {}}}",
                        r.spread, r.task_level_coverage, r.family_level_coverage, r.valid_replicates
                    )
                })
                .collect();
            let (r0, rm) = (&rows[0], &rows[rows.len() - 1]);
            format!(
                "  \"kind\": \"cluster-coverage\",\n  \"simulated\": true,\n  \"families\": 20,\n  \"tasks_per_family\": 5,\n  \"replicates\": 300,\n  \"bootstrap_resamples\": 200,\n  \"true_h50_minutes\": 60,\n  \"task_level_coverage_at_max_clustering\": {:.6},\n  \"family_level_coverage_at_max_clustering\": {:.6},\n  \"task_level_coverage_at_zero_spread\": {:.6},\n  \"family_level_coverage_at_zero_spread\": {:.6},\n  \"rows\": {{{}}},\n{}",
                rm.task_level_coverage,
                rm.family_level_coverage,
                r0.task_level_coverage,
                r0.family_level_coverage,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "baseline-censoring" => {
            let frs = [0.0, 0.25, 0.5, 0.9];
            let rows = baseline_censoring(seed, 7.0, 8, 100, 200, &frs);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"fail_{}\": {{\"median_doubling_ratio\": {:.6}, \"valid_suites\": {}}}",
                        r.fail_rate, r.median_ratio, r.valid_suites
                    )
                })
                .collect();
            let (r0, rm) = (&rows[0], &rows[rows.len() - 1]);
            format!(
                "  \"kind\": \"baseline-censoring\",\n  \"simulated\": true,\n  \"models\": 8,\n  \"tasks\": 100,\n  \"suites\": 200,\n  \"true_doubling_months\": 7,\n  \"doubling_time_bias_ratio_at_zero_failure_rate\": {:.6},\n  \"doubling_time_bias_ratio_at_max_failure_rate\": {:.6},\n  \"rows\": {{{}}},\n{}",
                r0.median_ratio,
                rm.median_ratio,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slope-misfit-coverage" => {
            let slopes = [1.0, 2.0];
            let rows = slope_misfit_coverage(seed, 100, 200, 200, &slopes);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"slope_{}\": {{\"coverage_50\": {:.6}, \"coverage_80\": {:.6}, \"suites\": {}}}",
                        r.slope, r.coverage_50, r.coverage_80, r.suites
                    )
                })
                .collect();
            let rm = &rows[rows.len() - 1];
            format!(
                "  \"kind\": \"slope-misfit-coverage\",\n  \"simulated\": true,\n  \"tasks\": 100,\n  \"bootstrap_resamples\": 200,\n  \"coverage_80_at_max_misfit\": {:.6},\n  \"coverage_50_at_max_misfit\": {:.6},\n  \"rows\": {{{}}},\n{}",
                rm.coverage_80,
                rm.coverage_50,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "lapse-misfit" => {
            let lapses = [0.0, 0.05, 0.1];
            let rows = lapse_misfit(seed, 100, 500, &lapses);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"lapse_{}\": {{\"median_h50_log_ratio\": {:.6}, \"median_h80_log_ratio\": {:.6}, \"abs_gap\": {:.6}, \"valid_suites\": {}}}",
                        r.lapse, r.h50_log_ratio, r.h80_log_ratio, r.abs_gap, r.valid_suites
                    )
                })
                .collect();
            let rm = &rows[rows.len() - 1];
            format!(
                "  \"kind\": \"lapse-misfit\",\n  \"simulated\": true,\n  \"tasks\": 100,\n  \"suites\": 500,\n  \"ratio_80_to_50_bias_at_max_lapse\": {:.6},\n  \"h50_log_ratio_at_max_lapse\": {:.6},\n  \"h80_log_ratio_at_max_lapse\": {:.6},\n  \"rows\": {{{}}},\n{}",
                rm.abs_gap,
                rm.h50_log_ratio,
                rm.h80_log_ratio,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-gap-censored-power" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = slip_gap_censored_power(seed, &[10, 20, 40], draws, boot, 3.0, 4.0);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"power\": {:.6}, \"null_exclusion\": {:.6}, \"draws\": {}}}",
                        r.per_class, r.power, r.null_exclusion, r.draws
                    )
                })
                .collect();
            let r20 = rows.iter().find(|r| r.per_class == 20).unwrap();
            format!(
                "  \"kind\": \"slip-gap-censored-power\",\n  \"simulated\": true,\n  \"planted_gap_months\": 3.0,\n  \"cap_months\": 4.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"power_at_20_per_class\": {:.6},\n  \"null_exclusion_at_20_per_class\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                boot,
                r20.power,
                r20.null_exclusion,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-cluster-boot" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = slip_cluster_boot(seed, &[20, 40], draws, boot, 3.0);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"cluster_null\": {:.6}, \"claim_null\": {:.6}, \"cluster_power\": {:.6}, \"claim_power\": {:.6}}}",
                        r.per_class, r.cluster_null, r.claim_null, r.cluster_power, r.claim_power
                    )
                })
                .collect();
            let r20 = rows.iter().find(|r| r.per_class == 20).unwrap();
            format!(
                "  \"kind\": \"slip-cluster-boot\",\n  \"simulated\": true,\n  \"sources_per_class\": 4,\n  \"offset_sd\": 3.0,\n  \"noise_sd\": 3.0,\n  \"planted_gap_months\": 3.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"cluster_boot_null_exclusion_at_20_per_class\": {:.6},\n  \"claim_level_null_exclusion_at_20_per_class\": {:.6},\n  \"cluster_boot_power_at_20_per_class\": {:.6},\n  \"claim_level_power_at_20_per_class\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                boot,
                r20.cluster_null,
                r20.claim_null,
                r20.cluster_power,
                r20.claim_power,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-cluster-null" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = slip_cluster_null(seed, &[20, 40], draws, boot);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"clustered\": {:.6}, \"independent\": {:.6}}}",
                        r.per_class, r.clustered, r.independent
                    )
                })
                .collect();
            let r20 = rows.iter().find(|r| r.per_class == 20).unwrap();
            format!(
                "  \"kind\": \"slip-cluster-null\",\n  \"simulated\": true,\n  \"sources_per_class\": 4,\n  \"offset_sd\": 3.0,\n  \"noise_sd\": 3.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"clustered_null_exclusion_at_20_per_class\": {:.6},\n  \"independent_null_exclusion_at_20_per_class\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                boot,
                r20.clustered,
                r20.independent,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-gap-rounded" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = slip_gap_rounded(seed, &[10, 20, 40], draws, boot, 3.0);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"power_rounded\": {:.6}, \"power_unrounded\": {:.6}, \"null_rounded\": {:.6}, \"null_unrounded\": {:.6}}}",
                        r.per_class, r.power_rounded, r.power_unrounded, r.null_rounded, r.null_unrounded
                    )
                })
                .collect();
            let r20 = rows.iter().find(|r| r.per_class == 20).unwrap();
            format!(
                "  \"kind\": \"slip-gap-rounded\",\n  \"simulated\": true,\n  \"planted_gap_months\": 3.0,\n  \"sd\": 3.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"power_rounded_20_per_class\": {:.6},\n  \"power_unrounded_20_per_class\": {:.6},\n  \"null_exclusion_rounded_20_per_class\": {:.6},\n  \"null_exclusion_unrounded_20_per_class\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                boot,
                r20.power_rounded,
                r20.power_unrounded,
                r20.null_rounded,
                r20.null_unrounded,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-gap-unequal-n" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let (p1040, n1040) = slip_gap_unequal_n(seed, 10, 40, draws, boot, 3.0);
            let (p2525, n2525) = slip_gap_unequal_n(seed, 25, 25, draws, boot, 3.0);
            format!(
                "  \"kind\": \"slip-gap-unequal-n\",\n  \"simulated\": true,\n  \"planted_gap_months\": 3.0,\n  \"sd\": 3.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"power_10_vs_40\": {:.6},\n  \"null_exclusion_10_vs_40\": {:.6},\n  \"power_25_vs_25\": {:.6},\n  \"null_exclusion_25_vs_25\": {:.6},\n{}",
                draws,
                boot,
                p1040,
                n1040,
                p2525,
                n2525,
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-spread-null" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = slip_spread_null(seed, &[10, 20, 40], draws, boot, 3.0, 9.0);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"power\": {:.6}, \"null_exclusion\": {:.6}, \"draws\": {}}}",
                        r.per_class, r.power, r.null_exclusion, r.draws
                    )
                })
                .collect();
            let r20 = rows.iter().find(|r| r.per_class == 20).unwrap();
            format!(
                "  \"kind\": \"slip-spread-null\",\n  \"simulated\": true,\n  \"planted_gap_months\": 3.0,\n  \"narrow_sd\": 3.0,\n  \"wide_sd\": 9.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"power_at_20_per_class\": {:.6},\n  \"null_exclusion_at_20_per_class\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                boot,
                r20.power,
                r20.null_exclusion,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-gap-power" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = slip_gap_power(seed, &[10, 20, 40], draws, boot, 3.0);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"power\": {:.6}, \"null_exclusion\": {:.6}, \"draws\": {}}}",
                        r.per_class, r.power, r.null_exclusion, r.draws
                    )
                })
                .collect();
            let r20 = rows.iter().find(|r| r.per_class == 20).unwrap();
            format!(
                "  \"kind\": \"slip-gap-power\",\n  \"simulated\": true,\n  \"planted_gap_months\": 3.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"power_at_20_per_class\": {:.6},\n  \"null_exclusion_at_20_per_class\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                boot,
                r20.power,
                r20.null_exclusion,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "slip-outlier-null" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = slip_outlier_null(seed, &[50], draws, boot, 0.1, 24.0);
            let r = &rows[0];
            format!(
                "  \"kind\": \"slip-outlier-null\",\n  \"simulated\": true,\n  \"outlier_share\": 0.1,\n  \"outlier_months\": 24.0,\n  \"draws\": {},\n  \"boot\": {},\n  \"median_null_exclusion_at_50_per_class\": {:.6},\n  \"mean_null_exclusion_at_50_per_class\": {:.6},\n{}",
                draws,
                boot,
                r.median_null_exclusion,
                r.mean_null_exclusion,
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "brier-gap-power" => {
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let rows = brier_gap_power(seed, &[20, 50, 100], draws, boot);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"power\": {:.6}, \"null_exclusion\": {:.6}, \"draws\": {}}}",
                        r.per_source, r.power, r.null_exclusion, r.draws
                    )
                })
                .collect();
            let r50 = rows.iter().find(|r| r.per_source == 50).unwrap();
            format!(
                "  \"kind\": \"brier-gap-power\",\n  \"simulated\": true,\n  \"draws\": {},\n  \"boot\": {},\n  \"power_at_50_per_source\": {:.6},\n  \"null_exclusion_at_50_per_source\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                boot,
                r50.power,
                r50.null_exclusion,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "class-gap-power" => {
            let draws = args.number("--draws", 1000)? as usize;
            let rows = class_gap_power(seed, &[10, 20, 40], draws, 0.6, 0.3, 0.45, 0.05);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"power\": {:.6}, \"null_rejection\": {:.6}, \"draws\": {}}}",
                        r.per_class, r.power, r.null_rejection, r.draws
                    )
                })
                .collect();
            let r20 = rows.iter().find(|r| r.per_class == 20).unwrap();
            format!(
                "  \"kind\": \"class-gap-power\",\n  \"simulated\": true,\n  \"on_time_probability_high\": 0.6,\n  \"on_time_probability_low\": 0.3,\n  \"on_time_probability_null\": 0.45,\n  \"alpha\": 0.05,\n  \"draws\": {},\n  \"power_at_20_per_class\": {:.6},\n  \"null_rejection_at_20_per_class\": {:.6},\n  \"rows\": {{{}}},\n{}",
                draws,
                r20.power,
                r20.null_rejection,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "resolver-error" => {
            let rates = [0.0, 0.01, 0.02, 0.05, 0.1];
            let as_of = parse_date("2026-01-01").unwrap();
            let rows = resolver_error(seed, as_of, 50, 500, &rates);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"rate_{}\": {{\"median_skill\": {:.6}, \"median_shift\": {:.6}, \"draws\": {}}}",
                        r.error_rate, r.median_skill, r.median_shift, r.draws
                    )
                })
                .collect();
            let r5 = rows.iter().find(|r| r.error_rate == 0.05).unwrap();
            format!(
                "  \"kind\": \"resolver-error\",\n  \"simulated\": true,\n  \"claims_per_draw\": 50,\n  \"draws\": 500,\n  \"brier_skill_shift_at_resolver_error\": {:.6},\n  \"rows\": {{{}}},\n{}",
                r5.median_shift,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "flagged-runs" => {
            let shares = [0.0, 0.1, 0.25, 0.5];
            let rows = flagged_runs(seed, 7.0, 8, 100, 200, &shares);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"share_{}\": {{\"median_h50_counted\": {:.6}, \"median_h50_failure\": {:.6}, \"median_h50_dropped\": {:.6}, \"spread\": {:.6}, \"valid_suites\": {}}}",
                        r.flagged_share, r.median_counted, r.median_failure, r.median_dropped, r.spread, r.valid_suites
                    )
                })
                .collect();
            let (r0, rm) = (&rows[0], &rows[rows.len() - 1]);
            format!(
                "  \"kind\": \"flagged-runs\",\n  \"simulated\": true,\n  \"models\": 8,\n  \"tasks\": 100,\n  \"suites\": 200,\n  \"true_doubling_months\": 7,\n  \"horizon_spread_across_rules_at_zero_flagged_share\": {:.6},\n  \"horizon_spread_across_rules_at_max_flagged_share\": {:.6},\n  \"rows\": {{{}}},\n{}",
                r0.spread,
                rm.spread,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "task-influence" => {
            let ks = [2, 5, 10, 20];
            let rows = task_influence(seed, 40, 200, 500.0, &ks);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"k_{}\": {{\"median_max_relative_shift\": {:.6}, \"valid_suites\": {}}}",
                        r.long_tasks, r.median_max_shift, r.valid_suites
                    )
                })
                .collect();
            let (r0, rm) = (&rows[0], &rows[rows.len() - 1]);
            format!(
                "  \"kind\": \"task-influence\",\n  \"simulated\": true,\n  \"tasks\": 40,\n  \"suites\": 200,\n  \"true_h50_minutes\": 500,\n  \"max_relative_shift_at_few_long_tasks\": {:.6},\n  \"max_relative_shift_at_many_long_tasks\": {:.6},\n  \"rows\": {{{}}},\n{}",
                r0.median_max_shift,
                rm.median_max_shift,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "tasks-per-model" => {
            let ns = [10, 30, 100, 200];
            let rows = tasks_per_model(seed, 7.0, 8, 200, &ns);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n_{}\": {{\"wrong_sign_share\": {:.6}, \"median_abs_log_error\": {:.6}}}",
                        r.n_tasks, r.wrong_sign_share, r.median_abs_log_error
                    )
                })
                .collect();
            let (r0, rm) = (&rows[0], &rows[rows.len() - 1]);
            format!(
                "  \"kind\": \"tasks-per-model\",\n  \"simulated\": true,\n  \"models\": 8,\n  \"replicates\": 200,\n  \"true_doubling_months\": 7,\n  \"wrong_sign_share_at_smallest_n\": {:.6},\n  \"wrong_sign_share_at_largest_n\": {:.6},\n  \"median_abs_log_error_at_smallest_n\": {:.6},\n  \"median_abs_log_error_at_largest_n\": {:.6},\n  \"rows\": {{{}}},\n{}",
                r0.wrong_sign_share,
                rm.wrong_sign_share,
                r0.median_abs_log_error,
                rm.median_abs_log_error,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "difficulty-spread" => {
            let taus = [0.0, 1.0, 2.0];
            let rows = difficulty_spread(seed, 200, 500, 1.0, 60.0, &taus);
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"tau_{}\": {{\"marginal_h50_minutes\": {:.6}, \"marginal_h80_minutes\": {:.6}, \"h50_log_ratio\": {:.6}, \"h80_log_ratio\": {:.6}}}",
                        r.tau, r.marginal_h50, r.marginal_h80, r.h50_log_ratio, r.h80_log_ratio
                    )
                })
                .collect();
            let (r0, rm) = (&rows[0], &rows[rows.len() - 1]);
            format!(
                "  \"kind\": \"difficulty-spread\",\n  \"simulated\": true,\n  \"tasks\": 200,\n  \"replicates\": 500,\n  \"slope_per_ln_length\": 1,\n  \"true_h50_minutes\": 60,\n  \"gap\": {{\"fit_vs_marginal_log_ratio_at_tau_max\": {:.6}, \"h50_fit_vs_marginal_log_ratio_at_tau_max\": {:.6}, \"fit_vs_marginal_log_ratio_at_tau_0\": {:.6}}},\n  \"rows\": {{{}}},\n{}",
                rm.h80_log_ratio,
                rm.h50_log_ratio,
                r0.h80_log_ratio,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "fit-points" => {
            let ns = [4usize, 6, 8, 12, 20];
            let rows = fit_points(seed, 6.0, 500, &ns);
            let by = |n: usize| rows.iter().find(|r| r.n == n).unwrap();
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"n{}\": {{\"median_abs_error_months\": {:.6}, \"interval_coverage\": {:.6}}}",
                        r.n, r.median_abs_error_months, r.interval_coverage
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"fit-points\",\n  \"simulated\": true,\n  \"true_doubling_months\": 6,\n  \"replicates\": 500,\n  \"fit_points\": {{\"projection_error_months_at_n4\": {:.6}, \"projection_error_months_at_n6\": {:.6}, \"projection_error_months_at_n8\": {:.6}, \"projection_error_months_at_n12\": {:.6}, \"projection_error_months_at_n20\": {:.6}, \"error_ratio_n6_over_n20\": {:.6}, \"interval_coverage_at_n6\": {:.6}, \"interval_coverage_at_n20\": {:.6}}},\n  \"rows\": {{{}}},\n{}",
                by(4).median_abs_error_months,
                by(6).median_abs_error_months,
                by(8).median_abs_error_months,
                by(12).median_abs_error_months,
                by(20).median_abs_error_months,
                by(6).median_abs_error_months / by(20).median_abs_error_months,
                by(6).interval_coverage,
                by(20).interval_coverage,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "pace-ratio-conventions" => {
            let n = args.number("--n", 40)? as usize;
            let tr: f64 = args
                .value("--true-ratio")
                .unwrap_or("0.65")
                .parse()
                .map_err(|_| "--true-ratio needs a number".to_string())?;
            let ms: f64 = args
                .value("--misgrade-share")
                .unwrap_or("0.2")
                .parse()
                .map_err(|_| "--misgrade-share needs a number".to_string())?;
            if n == 0 || !(0.0..=1.0).contains(&ms) {
                return Err("--n needs 1 or more and --misgrade-share 0..=1".into());
            }
            let with = pace_ratio_conventions(seed, n, tr, ms);
            let clean = pace_ratio_conventions(seed, n, tr, 0.0);
            format!(
                "  \"kind\": \"pace-ratio-conventions\",\n  \"simulated\": true,\n  \"true_ratio\": {},\n  \"misgrade_share\": {},\n  \"n_claims\": {},\n  \"n_misgraded\": {},\n  \"convention_spread\": {{\"max_minus_min_pace_ratio\": {:.6}, \"mean_of_ratios\": {:.6}, \"ratio_of_sums\": {:.6}, \"median_of_ratios\": {:.6}}},\n  \"convention_spread_clean\": {{\"max_minus_min_pace_ratio\": {:.6}, \"mean_of_ratios\": {:.6}, \"ratio_of_sums\": {:.6}, \"median_of_ratios\": {:.6}}},\n{}",
                tr,
                ms,
                n,
                with.misgraded,
                with.max_minus_min,
                with.mean_of_ratios,
                with.ratio_of_sums,
                with.median_of_ratios,
                clean.max_minus_min,
                clean.mean_of_ratios,
                clean.ratio_of_sums,
                clean.median_of_ratios,
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "snapshot-count" => {
            let n = args.number("--n", 400)? as usize;
            if n == 0 {
                return Err("--n needs 1 or more".into());
            }
            let dates = ["2025-01-01", "2025-07-01", "2026-01-01", "2026-07-01"];
            let snaps: Vec<i64> = dates.iter().map(|d| parse_date(d).unwrap()).collect();
            let rows = snapshot_count(n, seed, parse_date("2024-06-01")?, &snaps, 90);
            let strict: Vec<usize> = rows.iter().map(|r| r.strict_hits).collect();
            let snap_only = strict.iter().max().unwrap() - strict.iter().min().unwrap();
            let conv_only = rows
                .iter()
                .map(|r| r.lenient_hits - r.strict_hits)
                .max()
                .unwrap();
            let ratio = if conv_only == 0 {
                "null".to_string()
            } else {
                format!("{:.6}", snap_only as f64 / conv_only as f64)
            };
            let per: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "\"{}\": {{\"strict_hits\": {}, \"lenient_hits_90d\": {}}}",
                        format_date(r.as_of),
                        r.strict_hits,
                        r.lenient_hits
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"snapshot-count\",\n  \"simulated\": true,\n  \"n_claims\": {},\n  \"slack_days\": 90,\n  \"snapshot_audit\": {{\"count_spread_snapshot_only\": {}, \"count_spread_convention_only\": {}, \"ratio\": {}}},\n  \"snapshots\": {{{}}},\n{}",
                n,
                snap_only,
                conv_only,
                ratio,
                per.join(", "),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "suite-refresh" => {
            let td: f64 = args
                .value("--true-doubling-months")
                .unwrap_or("6")
                .parse()
                .map_err(|_| "--true-doubling-months needs a number".to_string())?;
            let rm = args.number("--refresh-month", 18)? as usize;
            if !(2..=34).contains(&rm) {
                return Err("--refresh-month needs 2..=34".into());
            }
            let step: f64 = args
                .value("--step-log2")
                .unwrap_or("1.0")
                .parse()
                .map_err(|_| "--step-log2 needs a number".to_string())?;
            let r = suite_refresh(seed, td, rm, step);
            format!(
                "  \"kind\": \"suite-refresh\",\n  \"simulated\": true,\n  \"true_doubling_months\": {},\n  \"refresh_month\": {},\n  \"step_log2\": {},\n  \"n_points\": 37,\n  \"metrics\": {{\"naive_bias_months\": {:.6}, \"naive_doubling_months\": {:.6}, \"step_bias_months\": {:.6}, \"step_doubling_months\": {:.6}, \"step_estimate_log2\": {:.6}}},\n{}",
                r.true_doubling_months,
                rm,
                step,
                r.naive_bias_months,
                r.naive_doubling_months,
                r.step_bias_months,
                r.step_doubling_months,
                r.step_estimate_log2,
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "ceiling-doubling" => {
            let td: f64 = args
                .value("--true-doubling-months")
                .unwrap_or("6")
                .parse()
                .map_err(|_| "--true-doubling-months needs a number".to_string())?;
            let caps = args
                .value("--caps")
                .unwrap_or("0.25,0.5,0.75,1.0")
                .split(',')
                .map(|c| {
                    c.trim()
                        .parse::<f64>()
                        .map_err(|_| format!("bad cap `{c}`"))
                })
                .collect::<Result<Vec<_>, _>>()?;
            if caps.is_empty() || caps.iter().any(|c| !(*c > 0.0 && *c <= 1.0)) {
                return Err("--caps needs fractions in (0, 1]".into());
            }
            let r = ceiling_doubling(seed, td, &caps);
            let lowest = r
                .fits
                .iter()
                .min_by(|a, b| a.cap_fraction.total_cmp(&b.cap_fraction))
                .expect("caps is not empty");
            let per_cap = r
                .fits
                .iter()
                .map(|f| {
                    format!(
                        "{{\"cap_fraction\": {}, \"capped_points\": {}, \"fitted_doubling_months\": {:.6}, \"bias_months\": {:.6}}}",
                        f.cap_fraction, f.capped_points, f.fitted_doubling_months, f.bias_months
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "  \"kind\": \"ceiling-doubling\",\n  \"simulated\": true,\n  \"true_doubling_months\": {},\n  \"n_points\": 37,\n  \"metrics\": {{\"doubling_time_bias_months_at_cap\": {:.6}, \"lowest_cap_fraction\": {}, \"lowest_cap_bias_months\": {:.6}, \"uncapped_bias_months\": {:.6}, \"uncapped_doubling_months\": {:.6}}},\n  \"per_cap\": [{}],\n{}",
                r.true_doubling_months,
                lowest.bias_months - r.uncapped_bias_months,
                lowest.cap_fraction,
                lowest.bias_months,
                r.uncapped_bias_months,
                r.uncapped_doubling_months,
                per_cap,
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "group-gap" => {
            let n = args.number("--n", 400)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2025-09-01"))?;
            let g = group_gap(n, seed, as_of, 450, 2.0);
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            format!(
                "  \"kind\": \"group-gap\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"made_days_before_as_of\": 450,\n  \"groups\": {{\"planted_gap_months\": {}, \"measured_gap_months\": {}, \"gap_recovery_error\": {}, \"fast\": {{\"resolved\": {}, \"median_slip_months\": {}}}, \"slow\": {{\"resolved\": {}, \"median_slip_months\": {}}}}},\n{}",
                format_date(as_of),
                n,
                num(g.planted_gap_months),
                num(g.measured_gap_months),
                num(g.recovery_error_months),
                g.fast_resolved,
                num(g.fast_median_months),
                g.slow_resolved,
                num(g.slow_median_months),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "km-slip" => {
            let n = args.number("--n", 400)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2025-09-01"))?;
            let claims = synth_claims_made_on(Forecaster::Calibrated, n, seed, as_of, as_of - 450);
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let rows = km_slip(&claims, as_of);
            let diff = rows[1].naive_median_months - rows[1].km_median_months;
            let blocks: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "    \"{}\": {{\"claims\": {}, \"events\": {}, \"censored\": {}, \"naive_median_months\": {}, \"km_median_months\": {}}}",
                        r.bin,
                        r.claims,
                        r.events,
                        r.censored,
                        num(r.naive_median_months),
                        num(r.km_median_months)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"km-slip\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"made_days_before_as_of\": 450,\n  \"bias\": {{\"long_naive_minus_km_median_months\": {}}},\n  \"by_lead\": {{\n{}\n  }},\n{}",
                format_date(as_of),
                n,
                num(diff),
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "lead-audit-censored" => {
            let n = args.number("--n", 400)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2025-09-01"))?;
            let claims = synth_claims_made_on(Forecaster::Calibrated, n, seed, as_of, as_of - 450);
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let rows = lead_audit_censored(&claims, as_of);
            let diff = rows[1].resolved_share - rows[0].resolved_share;
            let blocks: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "    \"{}\": {{\"claims\": {}, \"open\": {}, \"resolved_share\": {}, \"censored\": {}, \"median_slip_months\": {}}}",
                        r.bin,
                        r.claims,
                        r.open,
                        num(r.resolved_share),
                        r.censored,
                        num(r.median_slip_months)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"lead-audit-censored\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"made_days_before_as_of\": 450,\n  \"long_minus_short_resolved_share\": {},\n  \"by_lead\": {{\n{}\n  }},\n{}",
                format_date(as_of),
                n,
                num(diff),
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "power-brier" => {
            let n = args.number("--n", 400)? as usize;
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let sizes: Vec<usize> = args
                .value("--sizes")
                .unwrap_or("20,50,100")
                .split(',')
                .map(|s| {
                    s.trim()
                        .parse()
                        .map_err(|_| format!("--sizes needs whole numbers, got `{s}`"))
                })
                .collect::<Result<_, _>>()?;
            let claims = synth_claims(Forecaster::Calibrated, n, seed, as_of);
            let mut blocks = Vec::new();
            for &size in &sizes {
                let p = power_brier(&claims, as_of, size, draws, boot, seed).ok_or_else(|| {
                    format!("size {size}: fewer than {size} resolved claims to draw from")
                })?;
                blocks.push(format!(
                    "      \"{}\": {{\"excludes_zero_rate\": {:.6}, \"median_skill\": {:.6}}}",
                    size, p.excludes_zero_rate, p.median_skill
                ));
            }
            format!(
                "  \"kind\": \"power-brier\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"draws\": {},\n  \"boot\": {},\n  \"power_brier\": {{\n    \"by_n\": {{\n{}\n    }}\n  }},\n{}",
                format_date(as_of),
                n,
                draws,
                boot,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "brier-null" => {
            let n = args.number("--n", 400)? as usize;
            let draws = args.number("--draws", 200)? as usize;
            let boot = args.number("--boot", 1000)? as usize;
            let as_of = parse_date(args.value("--as-of").unwrap_or("2026-01-01"))?;
            let sizes: Vec<usize> = args
                .value("--sizes")
                .unwrap_or("20,50,100")
                .split(',')
                .map(|s| {
                    s.trim()
                        .parse()
                        .map_err(|_| format!("--sizes needs whole numbers, got `{s}`"))
                })
                .collect::<Result<_, _>>()?;
            let claims =
                randomise_probs(&synth_claims(Forecaster::Calibrated, n, seed, as_of), seed);
            let mut blocks = Vec::new();
            for &size in &sizes {
                let p = power_brier(&claims, as_of, size, draws, boot, seed).ok_or_else(|| {
                    format!("size {size}: fewer than {size} resolved claims to draw from")
                })?;
                blocks.push(format!(
                    "      \"{}\": {{\"excludes_zero_rate\": {:.6}, \"median_skill\": {:.6}}}",
                    size, p.excludes_zero_rate, p.median_skill
                ));
            }
            format!(
                "  \"kind\": \"brier-null\",\n  \"simulated\": true,\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"draws\": {},\n  \"boot\": {},\n  \"brier_null\": {{\n    \"by_n\": {{\n{}\n    }}\n  }},\n{}",
                format_date(as_of),
                n,
                draws,
                boot,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    "[{\"url\": \"synthetic: generated by this command from the seed\", \"license\": \"MIT\"}]"
                )
            )
        }
        "score" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let groups = score(&claims, as_of, resamples, seed);
            let blocks: Vec<String> = groups
                .iter()
                .map(|g| format!("    \"{}\": {}", json_escape(&g.name), group_json(g)))
                .collect();
            let license = args.value("--license").unwrap_or("see each claim's source");
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"{}\"}}",
                        json_escape(u),
                        json_escape(license)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"score\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"resamples\": {},\n  \"groups\": {{\n{}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                resamples,
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "unclear-bounds" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let blocks: Vec<String> = unclear_bounds(&claims, as_of)
                .iter()
                .map(|r| {
                    format!(
                        "    \"{}\": {{\"n_claims\": {}, \"n_unclear\": {}, \"n_resolved\": {}, \"hit_rate\": {}, \"hit_rate_unclear_as_hit\": {}, \"hit_rate_unclear_as_miss\": {}}}",
                        json_escape(&r.name),
                        r.n_claims,
                        r.n_unclear,
                        r.n_resolved,
                        num(r.hit_rate),
                        num(r.hit_rate_unclear_as_hit),
                        num(r.hit_rate_unclear_as_miss)
                    )
                })
                .collect();
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"unclear-bounds\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"unclear_bounds\": {{\n{}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "leave-one-out" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let rows = leave_one_out(&claims, as_of);
            let blocks: Vec<String> = rows
                .iter()
                .map(|r| {
                    format!(
                        "      \"{}\": {{\"capability_hit_rate\": {}, \"pooled_hit_rate\": {}, \"gap\": {}}}",
                        json_escape(&r.dropped),
                        num(r.capability_hit_rate),
                        num(r.pooled_hit_rate),
                        num(r.gap_pooled_minus_capability)
                    )
                })
                .collect();
            let gaps: Vec<f64> = rows
                .iter()
                .map(|r| r.gap_pooled_minus_capability)
                .filter(|g| g.is_finite())
                .collect();
            let min_gap = gaps.iter().copied().fold(f64::INFINITY, f64::min);
            let below = gaps.iter().filter(|g| **g > 0.0).count();
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"leave-one-out\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"leave_one_out\": {{\n    \"n_drops\": {},\n    \"n_drops_capability_below_pooled\": {},\n    \"min_gap_pooled_minus_capability\": {},\n    \"drops\": {{\n{}\n    }}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                rows.len(),
                below,
                num(min_gap),
                blocks.join(",\n"),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "pooling-spread" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let all: Vec<&timelineaudit::Claim> = claims.iter().collect();
            let r = pooling_rates(&all, as_of);
            let (lo, hi) = pooling_spread_ci(&claims, as_of, resamples, seed);
            let median_lowest =
                r.median_of_classes <= r.per_claim && r.median_of_classes <= r.mean_of_classes;
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"pooling-spread\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"resamples\": {},\n  \"pooling_spread\": {{\n    \"per_claim_hit_rate\": {},\n    \"mean_of_class_hit_rates\": {},\n    \"median_of_class_hit_rates\": {},\n    \"median_is_lowest\": {},\n    \"max_minus_min_hit_rate\": {},\n    \"max_minus_min_ci_low\": {},\n    \"max_minus_min_ci_high\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                resamples,
                num(r.per_claim),
                num(r.mean_of_classes),
                num(r.median_of_classes),
                median_lowest,
                num(r.max_minus_min),
                num(lo),
                num(hi),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "class-exact" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = class_exact(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"class-exact\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"class_exact\": {{\n    \"capability_hits\": {},\n    \"capability_n\": {},\n    \"other_hits\": {},\n    \"other_n\": {},\n    \"p_one_sided\": {},\n    \"p_two_sided\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.capability_hits,
                r.capability_n,
                r.other_hits,
                r.other_n,
                num(r.p_one_sided),
                num(r.p_two_sided),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "lead-exact" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = lead_exact(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"lead-exact\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"lead_exact\": {{\n    \"short_hits\": {},\n    \"short_n\": {},\n    \"long_hits\": {},\n    \"long_n\": {},\n    \"p_one_sided\": {},\n    \"p_two_sided\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.short_hits,
                r.short_n,
                r.long_hits,
                r.long_n,
                num(r.p_one_sided),
                num(r.p_two_sided),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "loo-p" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = loo_p(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"loo-p\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"loo_p\": {{\n    \"drops\": {},\n    \"min_p_one_sided\": {},\n    \"max_p_one_sided\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.drops,
                num(r.min_p_one_sided),
                num(r.max_p_one_sided),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "mid-p" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = class_exact(&claims, as_of);
            let mid = mid_p_one_sided(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"mid-p\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"mid_p\": {{\n    \"capability_hits\": {},\n    \"capability_n\": {},\n    \"other_hits\": {},\n    \"other_n\": {},\n    \"class_exact_p_one_sided\": {},\n    \"p_one_sided\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.capability_hits,
                r.capability_n,
                r.other_hits,
                r.other_n,
                num(r.p_one_sided),
                num(mid),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "hit-interval" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = hit_interval(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"hit-interval\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"hit_interval\": {{\n    \"hits\": {},\n    \"n\": {},\n    \"overall_lower\": {},\n    \"overall_upper\": {},\n    \"overall_width\": {},\n    \"capability_hits\": {},\n    \"capability_n\": {},\n    \"capability_lower\": {},\n    \"capability_upper\": {},\n    \"capability_width\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.hits,
                r.n,
                num(r.lower),
                num(r.upper),
                num(r.upper - r.lower),
                r.capability_hits,
                r.capability_n,
                num(r.capability_lower),
                num(r.capability_upper),
                num(r.capability_upper - r.capability_lower),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "wilson-interval" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = wilson_interval(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"wilson-interval\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"wilson_interval\": {{\n    \"hits\": {},\n    \"n\": {},\n    \"overall_lower\": {},\n    \"overall_upper\": {},\n    \"overall_width\": {},\n    \"capability_hits\": {},\n    \"capability_n\": {},\n    \"capability_lower\": {},\n    \"capability_upper\": {},\n    \"capability_width\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.hits,
                r.n,
                num(r.lower),
                num(r.upper),
                num(r.upper - r.lower),
                r.capability_hits,
                r.capability_n,
                num(r.capability_lower),
                num(r.capability_upper),
                num(r.capability_upper - r.capability_lower),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "agresti-coull" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = agresti_coull_interval(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"agresti-coull\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"agresti_coull\": {{\n    \"hits\": {},\n    \"n\": {},\n    \"overall_lower\": {},\n    \"overall_upper\": {},\n    \"overall_width\": {},\n    \"capability_hits\": {},\n    \"capability_n\": {},\n    \"capability_lower\": {},\n    \"capability_upper\": {},\n    \"capability_width\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.hits,
                r.n,
                num(r.lower),
                num(r.upper),
                num(r.upper - r.lower),
                r.capability_hits,
                r.capability_n,
                num(r.capability_lower),
                num(r.capability_upper),
                num(r.capability_upper - r.capability_lower),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        "lead-interval" => {
            let (claims, as_of, path) = read_claims(&args)?;
            if claims.is_empty() {
                return Err(format!("{path}: no claims to score"));
            }
            let num = |v: f64| {
                if v.is_finite() {
                    format!("{v:.6}")
                } else {
                    "null".to_string()
                }
            };
            let r = lead_interval(&claims, as_of);
            let mut urls: Vec<&str> = claims.iter().map(|c| c.url.as_str()).collect();
            urls.sort_unstable();
            urls.dedup();
            let sources: Vec<String> = urls
                .iter()
                .map(|u| {
                    format!(
                        "{{\"url\": \"{}\", \"license\": \"public blog post, quoted fragments only\"}}",
                        json_escape(u)
                    )
                })
                .collect();
            format!(
                "  \"kind\": \"lead-interval\",\n  \"simulated\": false,\n  \"claims_file\": \"{}\",\n  \"as_of\": \"{}\",\n  \"n_claims\": {},\n  \"lead_interval\": {{\n    \"short_hits\": {},\n    \"short_n\": {},\n    \"short_lower\": {},\n    \"short_upper\": {},\n    \"short_width\": {},\n    \"long_hits\": {},\n    \"long_n\": {},\n    \"long_lower\": {},\n    \"long_upper\": {},\n    \"long_width\": {}\n  }},\n{}",
                json_escape(&path),
                format_date(as_of),
                claims.len(),
                r.short_hits,
                r.short_n,
                num(r.short_lower),
                num(r.short_upper),
                num(r.short_upper - r.short_lower),
                r.long_hits,
                r.long_n,
                num(r.long_lower),
                num(r.long_upper),
                num(r.long_upper - r.long_lower),
                provenance(
                    started,
                    seed,
                    clock.elapsed().as_secs_f64(),
                    &format!("[{}]", sources.join(", "))
                )
            )
        }
        other => return Err(format!("unknown command `{other}`\n\n{USAGE}")),
    };

    if std::path::Path::new(&out).exists() {
        return Err(format!(
            "{out} already exists; results files are never overwritten"
        ));
    }
    if let Some(dir) = std::path::Path::new(&out).parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        }
    }
    std::fs::write(&out, format!("{{\n{body}\n}}\n")).map_err(|e| format!("write {out}: {e}"))?;
    println!("wrote {out}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
