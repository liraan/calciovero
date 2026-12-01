//! The reference bundle: a union of intervals from real-match sources
//! (ADR-116, DD-121).
//!
//! A bundle is data, not a provider in the code. Each source says where its
//! values come from, whether it observes real matches, its granularity and
//! whether its rows are attributable to a player who chose what to do. No
//! source is absolute or indispensable: every source supplies one interval,
//! and the `truth` map only says which intervals contribute. For source i the
//! interval is `[mean - sd, mean + sd]`; the reference range is
//! `[min low, max high]`, so adding a source never narrows it. No pooled mean,
//! no pooled sd: the `mean`/`sd` fields are `display_only` legacy fields and
//! no verdict reads them. An aggregate of a whole team may be listed as a
//! cross-check: it is shown in `bounds` with `role: cross-check` but never
//! contributes to `cop` or `covered` (ADR-116).
//!
//! Coverage is a diagnostic, not a constraint. This is a game meant to be
//! fun: a range never imposes a choice on a player, fixes a squad's value, or
//! adds a gate or a clamp to the engine. `uncovered` means "investigate the
//! behaviour with partita vera and LUNA", never "correct the number".

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::Metric;

/// The data of a bundle: sources, the intervals that count, and cross-checks.
#[derive(Debug, Deserialize)]
pub struct Manifest {
    label: String,
    sources: BTreeMap<String, Source>,
    truth: BTreeMap<String, Truth>,
    /// Shown in `bounds`, never counted in `cop` or `covered`.
    #[serde(default)]
    cross_checks: BTreeMap<String, Truth>,
    /// A source whose unit is not the metric's, translated by its definition
    /// alone (DD?-A, DD-128): source id, then metric key. Never read from a
    /// band: the factor is what the definition says, written beside why.
    #[serde(default)]
    units: BTreeMap<String, BTreeMap<String, Unit>>,
}

/// The translation of one source's metric into the metric's own unit.
#[derive(Debug, Deserialize)]
pub struct Unit {
    /// What multiplies the source's mean and sd.
    factor: f64,
    /// Why, from the two definitions.
    why: String,
}

/// A metric's sources: a list, or the old single string.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Truth {
    One(String),
    Many(Vec<String>),
}

impl Truth {
    fn ids(&self) -> &[String] {
        match self {
            Self::One(id) => std::slice::from_ref(id),
            Self::Many(ids) => ids,
        }
    }
}

/// The declaration of one real-match source.
#[derive(Debug, Deserialize)]
pub struct Source {
    file: String,
    partita_vera: bool,
    granularity: String,
    actor_attributable: bool,
    licence: String,
    /// Selector for one league/season inside a file holding many datasets.
    #[serde(default)]
    competition: Option<String>,
    #[serde(default)]
    season: Option<String>,
    /// The role and provenance the source file declares about itself.
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    credit: Option<String>,
    #[serde(default)]
    provenance_note: Option<String>,
}

/// Reads the bundle manifest.
///
/// # Errors
/// When the file cannot be read or is not a valid manifest.
pub fn read_manifest(path: &str) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))
}

/// Loads every source JSON named by the manifest, relative to its directory.
///
/// A source declaring a competition and/or a season selects that dataset out
/// of a multi-dataset file; the file's own metadata is kept on top, so the
/// flat shape is the same as for a single-dataset file.
///
/// # Errors
/// When a source file is missing, is not valid JSON, or has no matching dataset.
pub fn load_sources(path: &str, manifest: &Manifest) -> Result<BTreeMap<String, Value>, String> {
    let dir = Path::new(path).parent().unwrap_or_else(|| Path::new("."));
    let mut loaded = BTreeMap::new();
    for (id, source) in &manifest.sources {
        let file = dir.join(&source.file);
        let name = file.to_string_lossy();
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{name}: {e}"))?;
        let value: Value = serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))?;
        loaded.insert(id.clone(), select_dataset(&name, source, value)?);
    }
    Ok(loaded)
}

/// Picks the matching dataset and carries the file's metadata onto it.
fn select_dataset(name: &str, source: &Source, doc: Value) -> Result<Value, String> {
    if source.competition.is_none() && source.season.is_none() {
        return Ok(doc);
    }
    let datasets = doc["datasets"]
        .as_array()
        .ok_or_else(|| format!("{name}: no datasets"))?;
    let mut picked = datasets
        .iter()
        .find(|d| {
            source
                .competition
                .as_deref()
                .is_none_or(|c| d["competition"].as_str() == Some(c))
                && source
                    .season
                    .as_deref()
                    .is_none_or(|s| d["season"].as_str() == Some(s))
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "{name}: no dataset for competition {:?}, season {:?}",
                source.competition, source.season
            )
        })?;
    if let (Some(row), Some(meta)) = (picked.as_object_mut(), doc.as_object()) {
        for (key, value) in meta {
            if key != "datasets" {
                row.entry(key.clone()).or_insert_with(|| value.clone());
            }
        }
    }
    Ok(picked)
}

/// Every source in a bundle is measured on the same set of matches.
fn check_matches(id: &str, doc: &Value, matches: &mut Option<u64>) -> Result<(), String> {
    let n = doc["matches"]
        .as_u64()
        .ok_or_else(|| format!("{id}: no match count"))?;
    match *matches {
        Some(previous) if previous != n => {
            Err(format!("{id}: {n} matches, others have {previous}"))
        }
        Some(_) => Ok(()),
        None => {
            *matches = Some(n);
            Ok(())
        }
    }
}

/// One equally weighted interval; the mean and sd are only its endpoints.
fn interval(id: &str, key: &str, row: &Value) -> Result<(f64, f64), String> {
    let mean = row["mean"]
        .as_f64()
        .ok_or_else(|| format!("{id}: {key} has no mean"))?;
    let sd = row["sd"]
        .as_f64()
        .ok_or_else(|| format!("{id}: {key} has no sd"))?;
    Ok((mean - sd, mean + sd))
}

/// A source's row in the metric's unit: mean and sd by the declared factor,
/// and the reason written into the row, so the bound shows it.
fn translated(row: &Value, unit: Option<&Unit>) -> Value {
    let Some(unit) = unit else {
        return row.clone();
    };
    let mut out = row.clone();
    for field in ["mean", "sd"] {
        if let Some(v) = row[field].as_f64() {
            out[field] = Value::from(v * unit.factor);
        }
    }
    let definition = row["definition"].as_str().unwrap_or_default();
    out["definition"] = Value::from(format!(
        "{definition}; translated x{} ({})",
        unit.factor, unit.why
    ));
    out
}

/// A bound carries its source's own definition, so a different definition is
/// visible to the reader instead of being silently discarded.
fn as_bound(id: &str, row: &Value, role: &str, low: f64, high: f64) -> Value {
    let mut bound = serde_json::json!({
        "source": id, "role": role, "low": low, "high": high
    });
    for field in ["definition", "note"] {
        if let Some(text) = row[field].as_str() {
            bound[field] = Value::from(text);
        }
    }
    bound
}

/// Flattens the bundle into the reference shape that `compare` already reads.
///
/// No source is primary: `mean`/`sd` are kept only for old readers and are
/// marked `display_only`. The verdict uses `range`, `bounds` and `cop` only.
///
/// # Errors
/// When a source has no licence, a metric has no declaration, one of its
/// sources fails the partita-vera or LUNA filter, or a source file does not
/// carry that metric.
#[allow(clippy::too_many_lines)] // one loop over metrics, validating each source of each
pub fn build(manifest: &Manifest, sources: &BTreeMap<String, Value>) -> Result<Value, String> {
    for (id, source) in &manifest.sources {
        if source.licence.trim().is_empty() {
            return Err(format!("{id}: no licence declared"));
        }
        let doc = sources
            .get(id)
            .ok_or_else(|| format!("{id}: source values not loaded"))?;
        for (field, declared) in [
            ("role", source.role.as_deref()),
            ("granularity", Some(source.granularity.as_str())),
            ("licence", Some(source.licence.as_str())),
        ] {
            if let (Some(want), Some(found)) = (declared, doc[field].as_str()) {
                if want != found {
                    return Err(format!(
                        "{id}: {field} declared as {want}, file says {found}"
                    ));
                }
            }
        }
        if let Some(found) = doc["actor_attributable"].as_bool() {
            if found != source.actor_attributable {
                return Err(format!(
                    "{id}: actor_attributable declared as {}, file says {found}",
                    source.actor_attributable
                ));
            }
        }
    }
    let mut declared = BTreeMap::new();
    for (id, source) in &manifest.sources {
        let label = sources
            .get(id)
            .and_then(|v| v["label"].as_str())
            .unwrap_or(id)
            .to_owned();
        let mut row = serde_json::json!({
            "label": label,
            "file": source.file,
            "partita_vera": source.partita_vera,
            "granularity": source.granularity,
            "actor_attributable": source.actor_attributable,
            "licence": source.licence,
        });
        for (field, value) in [
            ("competition", source.competition.as_deref()),
            ("season", source.season.as_deref()),
            ("role", source.role.as_deref()),
            ("credit", source.credit.as_deref()),
            ("provenance_note", source.provenance_note.as_deref()),
        ] {
            if let Some(value) = value {
                row[field] = Value::from(value);
            }
        }
        declared.insert(id.clone(), row);
    }

    let mut metrics = serde_json::Map::new();
    let mut matches: Option<u64> = None;
    let mut per: Option<String> = None;
    for m in Metric::ALL {
        let truth = manifest
            .truth
            .get(m.key())
            .ok_or_else(|| format!("truth is missing for {}", m.key()))?;
        let ids = truth.ids();
        if ids.is_empty() {
            return Err(format!("truth is empty for {}", m.key()));
        }
        let mut bounds = Vec::with_capacity(ids.len());
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        let mut display = None;
        let mut comparable = m.comparable();
        let mut note = m.note().to_owned();
        for (position, id) in ids.iter().enumerate() {
            let source = manifest
                .sources
                .get(id)
                .ok_or_else(|| format!("{}: unknown source {id}", m.key()))?;
            if !source.partita_vera {
                return Err(format!("{id}: not a real-match source"));
            }
            if source.granularity == "aggregate" {
                return Err(format!(
                    "{id}: a team aggregate cannot be truth for {}",
                    m.key()
                ));
            }
            if source.granularity != "event" && source.granularity != "frame" {
                return Err(format!("{id}: unknown granularity {}", source.granularity));
            }
            if !source.actor_attributable {
                return Err(format!("{id}: rows are not attributable to a player"));
            }
            let doc = sources
                .get(id)
                .ok_or_else(|| format!("{id}: source values not loaded"))?;
            if source.role.as_deref() == Some("cross-check")
                || doc["role"].as_str() == Some("cross-check")
            {
                return Err(format!(
                    "{id}: a cross-check source cannot be truth for {}",
                    m.key()
                ));
            }
            check_matches(id, doc, &mut matches)?;
            if position == 0 && per.is_none() {
                per = Some(
                    doc["per"]
                        .as_str()
                        .unwrap_or("match, both teams together")
                        .to_owned(),
                );
            }
            let unit = manifest.units.get(id).and_then(|u| u.get(m.key()));
            let row = &translated(&doc["metrics"][m.key()], unit);
            let (lo, hi) = interval(id, m.key(), row)?;
            low = low.min(lo);
            high = high.max(hi);
            bounds.push(as_bound(id, row, "truth", lo, hi));
            if position == 0 {
                display = Some((row["mean"].clone(), row["sd"].clone()));
                comparable = row["comparable"].as_bool().unwrap_or(comparable);
                if let Some(own) = row["note"].as_str().filter(|s| !s.is_empty()) {
                    own.clone_into(&mut note);
                }
            }
        }
        for id in manifest
            .cross_checks
            .get(m.key())
            .into_iter()
            .flat_map(Truth::ids)
        {
            let source = manifest
                .sources
                .get(id)
                .ok_or_else(|| format!("{}: unknown source {id}", m.key()))?;
            if !source.partita_vera {
                return Err(format!("{id}: not a real-match source"));
            }
            let doc = sources
                .get(id)
                .ok_or_else(|| format!("{id}: source values not loaded"))?;
            if source.role.as_deref() != Some("cross-check")
                && doc["role"].as_str() != Some("cross-check")
            {
                return Err(format!(
                    "{id}: only a declared cross-check may be shown as one"
                ));
            }
            check_matches(id, doc, &mut matches)?;
            let row = &doc["metrics"][m.key()];
            let (lo, hi) = interval(id, m.key(), row)?;
            bounds.push(as_bound(id, row, "cross-check", lo, hi));
        }
        let (mean, sd) = display.ok_or_else(|| format!("{}: no contributing source", m.key()))?;
        let mut out = serde_json::json!({
            "display_only": { "role": "display_only", "mean": mean, "sd": sd },
            "mean": mean,
            "sd": sd,
            "sources": ids,
            "range": { "low": low, "high": high },
            "bounds": bounds,
            "support_sources": ids.len(),
        });
        out["comparable"] = Value::from(comparable);
        if !note.is_empty() {
            out["note"] = Value::from(note);
        }
        metrics.insert(m.key().to_owned(), out);
    }
    Ok(serde_json::json!({
        "label": manifest.label,
        "per": per.unwrap_or_else(|| "match, both teams together".to_owned()),
        "matches": matches.unwrap_or(0),
        "source": { "bundle": manifest.label, "sources": declared },
        "metrics": metrics,
    }))
}

/// How the engine's mean sits against a reference metric's intervals (DD-121).
///
/// Diagnostic only: never a constraint on a choice, a squad value or the
/// engine. `uncovered` asks for an investigation with partita vera and LUNA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coverage {
    /// Contributing sources whose own interval contains the engine mean.
    /// Cross-check bounds are shown but never counted here.
    pub cop: usize,
    /// Number of contributing (non-cross-check) sources.
    pub support_sources: usize,
    /// In the union, with two contributing intervals containing the value
    /// when two or more sources contribute.
    pub covered: bool,
}

/// Coverage of `engine_mean` against a metric of a built reference.
///
/// Old reference files have no `bounds`: their single mean/sd band is used.
/// Cross-check bounds are displayed but never change `cop` or `covered`.
#[must_use]
pub fn coverage(metric: &Value, engine_mean: f64) -> Coverage {
    let (low, high, bounds) = metric.get("bounds").and_then(Value::as_array).map_or_else(
        || {
            let mean = metric["mean"].as_f64().unwrap_or(0.0);
            let sd = metric["sd"].as_f64().unwrap_or(0.0);
            (mean - sd, mean + sd, vec![(mean - sd, mean + sd, false)])
        },
        |bounds| {
            (
                metric["range"]["low"].as_f64().unwrap_or(f64::INFINITY),
                metric["range"]["high"]
                    .as_f64()
                    .unwrap_or(f64::NEG_INFINITY),
                bounds
                    .iter()
                    .map(|b| {
                        (
                            b["low"].as_f64().unwrap_or(f64::INFINITY),
                            b["high"].as_f64().unwrap_or(f64::NEG_INFINITY),
                            b["role"].as_str() == Some("cross-check"),
                        )
                    })
                    .collect::<Vec<_>>(),
            )
        },
    );
    let contributing = bounds.iter().filter(|b| !b.2).collect::<Vec<_>>();
    let support_sources = contributing.len();
    let cop = contributing
        .iter()
        .filter(|b| b.0 <= engine_mean && engine_mean <= b.1)
        .count();
    let inside = low <= engine_mean && engine_mean <= high;
    Coverage {
        cop,
        support_sources,
        covered: inside && (support_sources < 2 || cop >= 2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(truth_source: &str) -> Manifest {
        let truth: BTreeMap<String, Vec<String>> = Metric::ALL
            .iter()
            .map(|m| (m.key().to_owned(), vec![truth_source.to_owned()]))
            .collect();
        serde_json::from_value(serde_json::json!({
            "label": "test bundle",
            "sources": {
                "real": {
                    "file": "real.json",
                    "partita_vera": true,
                    "granularity": "event",
                    "actor_attributable": true,
                    "licence": "CC BY 4.0"
                },
                "team-totals": {
                    "file": "totals.json",
                    "partita_vera": true,
                    "granularity": "aggregate",
                    "actor_attributable": false,
                    "licence": "terms apply"
                }
            },
            "truth": truth,
        }))
        .unwrap()
    }

    fn sources() -> BTreeMap<String, Value> {
        let metrics: serde_json::Map<String, Value> = Metric::ALL
            .iter()
            .map(|m| {
                (
                    m.key().to_owned(),
                    serde_json::json!({ "mean": 1.0, "sd": 0.5 }),
                )
            })
            .collect();
        BTreeMap::from([
            (
                "real".to_owned(),
                serde_json::json!({
                    "label": "real matches", "matches": 10,
                    "per": "match, both teams together", "metrics": metrics
                }),
            ),
            (
                "team-totals".to_owned(),
                serde_json::json!({ "label": "team totals", "matches": 10, "metrics": {} }),
            ),
        ])
    }

    #[test]
    fn a_bundle_has_no_primary_source() {
        let out = build(&manifest("real"), &sources()).unwrap();
        let metric = &out["metrics"][Metric::Goals.key()];
        assert!(metric.get("source").is_none());
        assert_eq!(metric["sources"][0], "real");
        assert_eq!(metric["display_only"]["role"], "display_only");
        assert_eq!(metric["display_only"]["mean"], 1.0);
        assert_eq!(metric["bounds"][0]["source"], "real");
        assert_eq!(metric["bounds"][0]["role"], "truth");
        assert_eq!(metric["comparable"], true);
        assert_eq!(out["source"]["sources"]["real"]["licence"], "CC BY 4.0");
    }

    #[test]
    fn every_metric_needs_a_truth_declaration() {
        let mut m = manifest("real");
        m.truth.remove(Metric::Crosses.key());
        let error = build(&m, &sources()).unwrap_err();
        assert!(error.contains(Metric::Crosses.key()));
    }

    #[test]
    fn a_team_aggregate_is_a_cross_check_not_truth() {
        let m = manifest("team-totals");
        let error = build(&m, &sources()).unwrap_err();
        assert!(error.contains("aggregate"));
    }

    /// Three synthetic sources: narrow [9.5, 10.5], wide [4, 12],
    /// disjoint [29, 31]. The truth starts with the first two.
    fn three_sources() -> (Manifest, BTreeMap<String, Value>) {
        let truth: BTreeMap<String, Vec<String>> = Metric::ALL
            .iter()
            .map(|m| (m.key().to_owned(), vec!["narrow".into(), "wide".into()]))
            .collect();
        let manifest: Manifest = serde_json::from_value(serde_json::json!({
            "label": "three sources",
            "sources": {
                "narrow": {
                    "file": "narrow.json", "partita_vera": true, "granularity": "event",
                    "actor_attributable": true, "licence": "CC BY 4.0"
                },
                "wide": {
                    "file": "wide.json", "partita_vera": true, "granularity": "event",
                    "actor_attributable": true, "licence": "CC BY 4.0"
                },
                "disjoint": {
                    "file": "disjoint.json", "partita_vera": true, "granularity": "event",
                    "actor_attributable": true, "licence": "CC BY 4.0"
                }
            },
            "truth": truth,
        }))
        .unwrap();
        let doc = |mean: f64, sd: f64| {
            let metrics: serde_json::Map<String, Value> = Metric::ALL
                .iter()
                .map(|m| {
                    (
                        m.key().to_owned(),
                        serde_json::json!({ "mean": mean, "sd": sd }),
                    )
                })
                .collect();
            serde_json::json!({
                "label": "synthetic", "matches": 10,
                "per": "match, both teams together", "metrics": metrics
            })
        };
        let sources = BTreeMap::from([
            ("narrow".to_owned(), doc(10.0, 0.5)),
            ("wide".to_owned(), doc(8.0, 4.0)),
            ("disjoint".to_owned(), doc(30.0, 1.0)),
        ]);
        (manifest, sources)
    }

    fn add_disjoint(manifest: &mut Manifest, key: &str) {
        let ids = vec![
            "narrow".to_owned(),
            "wide".to_owned(),
            "disjoint".to_owned(),
        ];
        manifest.truth.insert(
            key.to_owned(),
            serde_json::from_value(serde_json::json!(ids)).unwrap(),
        );
    }

    #[test]
    fn the_range_is_the_union_and_more_sources_never_shrink_it() {
        let (m, sources) = three_sources();
        let two = build(&m, &sources).unwrap();
        let metric = &two["metrics"][Metric::Goals.key()];
        assert_eq!(metric["support_sources"], 2);
        assert_eq!(metric["range"]["low"], 4.0);
        assert_eq!(metric["range"]["high"], 12.0);
        assert_eq!(metric["bounds"].as_array().unwrap().len(), 2);

        let mut three = m;
        add_disjoint(&mut three, Metric::Goals.key());
        let three = build(&three, &sources).unwrap();
        let metric = &three["metrics"][Metric::Goals.key()];
        assert_eq!(metric["support_sources"], 3);
        assert_eq!(metric["range"]["low"], 4.0);
        assert_eq!(metric["range"]["high"], 31.0);
        assert!(
            metric["bounds"]
                .as_array()
                .unwrap()
                .iter()
                .any(|b| b["source"] == "disjoint")
        );
    }

    #[test]
    fn cop_counts_only_intervals_that_contain_the_value() {
        let (m, sources) = three_sources();
        let two = build(&m, &sources).unwrap();
        let metric = &two["metrics"][Metric::Goals.key()];
        assert_eq!(
            coverage(metric, 10.0),
            Coverage {
                cop: 2,
                support_sources: 2,
                covered: true,
            }
        );
        assert_eq!(
            coverage(metric, 11.0),
            Coverage {
                cop: 1,
                support_sources: 2,
                covered: false,
            }
        );
        assert_eq!(
            coverage(metric, 20.0),
            Coverage {
                cop: 0,
                support_sources: 2,
                covered: false,
            }
        );

        let mut three = m;
        add_disjoint(&mut three, Metric::Goals.key());
        let three = build(&three, &sources).unwrap();
        let metric = &three["metrics"][Metric::Goals.key()];
        assert_eq!(
            coverage(metric, 30.0),
            Coverage {
                cop: 1,
                support_sources: 3,
                covered: false,
            }
        );
        assert_eq!(
            coverage(metric, 10.0),
            Coverage {
                cop: 2,
                support_sources: 3,
                covered: true,
            }
        );
    }

    #[test]
    fn one_source_keeps_the_old_single_band() {
        let out = build(&manifest("real"), &sources()).unwrap();
        let metric = &out["metrics"][Metric::Goals.key()];
        assert_eq!(metric["range"]["low"], 0.5);
        assert_eq!(metric["range"]["high"], 1.5);
        assert_eq!(metric["support_sources"], 1);
        assert_eq!(
            coverage(metric, 1.0),
            Coverage {
                cop: 1,
                support_sources: 1,
                covered: true,
            }
        );
        assert_eq!(
            coverage(metric, 1.6),
            Coverage {
                cop: 0,
                support_sources: 1,
                covered: false,
            }
        );
    }

    #[test]
    fn an_old_single_truth_string_still_reads() {
        let m: Manifest = serde_json::from_value(serde_json::json!({
            "label": "old bundle",
            "sources": {},
            "truth": { "goals": "wyscout-2017-18" }
        }))
        .unwrap();
        let ids = m.truth[Metric::Goals.key()].ids();
        assert_eq!(ids.len(), 1);
        assert_eq!(ids[0], "wyscout-2017-18");
    }

    #[test]
    fn every_source_needs_a_licence_even_as_a_cross_check() {
        let mut m = manifest("real");
        m.sources.get_mut("team-totals").unwrap().licence = String::new();
        let error = build(&m, &sources()).unwrap_err();
        assert!(error.contains("team-totals"));
        assert!(error.contains("licence"));
    }

    #[test]
    fn a_declared_aggregate_cross_check_is_validated_but_not_truth() {
        let out = build(&manifest("real"), &sources()).unwrap();
        let declared = &out["source"]["sources"]["team-totals"];
        assert_eq!(declared["granularity"], "aggregate");
        assert_eq!(declared["actor_attributable"], false);
        assert_eq!(declared["licence"], "terms apply");
        for m in Metric::ALL {
            let bounds = out["metrics"][m.key()]["bounds"].as_array().unwrap();
            assert!(bounds.iter().all(|b| b["source"] != "team-totals"));
        }
    }

    #[test]
    fn an_aggregate_cross_check_is_shown_but_never_counted() {
        let mut m = manifest("real");
        m.cross_checks.insert(
            Metric::Goals.key().to_owned(),
            serde_json::from_value(serde_json::json!(["team-totals"])).unwrap(),
        );
        let mut docs = sources();
        let totals = docs.get_mut("team-totals").unwrap();
        totals["role"] = Value::from("cross-check");
        totals["metrics"] = Value::Object(
            std::iter::once((
                Metric::Goals.key().to_owned(),
                serde_json::json!({ "mean": 30.0, "sd": 1.0 }),
            ))
            .collect(),
        );
        let out = build(&m, &docs).unwrap();
        let metric = &out["metrics"][Metric::Goals.key()];
        let bounds = metric["bounds"].as_array().unwrap();
        let cross = bounds
            .iter()
            .find(|b| b["source"] == "team-totals")
            .unwrap();
        assert_eq!(cross["role"], "cross-check");
        assert_eq!(cross["low"], 29.0);
        assert_eq!(cross["high"], 31.0);
        assert_eq!(metric["range"]["low"], 0.5);
        assert_eq!(metric["range"]["high"], 1.5);
        assert_eq!(coverage(metric, 30.0).cop, 0);
        assert!(!coverage(metric, 30.0).covered);
        assert_eq!(
            coverage(metric, 1.0),
            Coverage {
                cop: 1,
                support_sources: 1,
                covered: true
            }
        );
        m.cross_checks.clear();
        let without = build(&m, &docs).unwrap();
        assert_eq!(
            coverage(metric, 30.0),
            coverage(&without["metrics"][Metric::Goals.key()], 30.0)
        );
    }

    #[test]
    fn two_equal_sources_have_no_primary_and_cop_needs_both() {
        let (m, sources) = three_sources();
        let out = build(&m, &sources).unwrap();
        let metric = &out["metrics"][Metric::Goals.key()];
        assert!(metric.get("source").is_none());
        assert_eq!(metric["sources"].as_array().unwrap().len(), 2);
        assert!(
            metric["bounds"]
                .as_array()
                .unwrap()
                .iter()
                .all(|b| b["role"] == "truth")
        );
        assert_eq!(coverage(metric, 10.0).cop, 2);
        assert_eq!(coverage(metric, 11.0).cop, 1);
    }

    #[test]
    fn removing_a_source_changes_only_its_own_union() {
        let (mut m, sources) = three_sources();
        let before = build(&m, &sources).unwrap();
        add_disjoint(&mut m, Metric::Goals.key());
        let three = build(&m, &sources).unwrap();
        assert_ne!(
            before["metrics"][Metric::Goals.key()]["range"],
            three["metrics"][Metric::Goals.key()]["range"]
        );
        for key in [Metric::Shots.key(), Metric::Fouls.key()] {
            assert_eq!(
                before["metrics"][key]["range"],
                three["metrics"][key]["range"]
            );
        }
        m.truth.insert(
            Metric::Goals.key().to_owned(),
            serde_json::from_value(serde_json::json!(["narrow", "wide"])).unwrap(),
        );
        let restored = build(&m, &sources).unwrap();
        assert_eq!(
            before["metrics"][Metric::Goals.key()]["range"],
            restored["metrics"][Metric::Goals.key()]["range"]
        );
    }

    #[test]
    fn a_file_cross_check_cannot_be_truth() {
        let mut docs = sources();
        docs.get_mut("real").unwrap()["role"] = Value::from("cross-check");
        assert!(
            build(&manifest("real"), &docs)
                .unwrap_err()
                .contains("cross-check")
        );
    }

    #[test]
    fn a_manifest_cannot_misstate_the_file_metadata() {
        let mut m = manifest("real");
        m.sources.get_mut("real").unwrap().licence = "other".to_owned();
        let mut docs = sources();
        docs.get_mut("real").unwrap()["licence"] = Value::from("CC BY 4.0");
        assert!(build(&m, &docs).unwrap_err().contains("licence"));
    }

    #[test]
    fn a_source_selects_its_dataset_and_keeps_the_file_metadata() {
        let truth: BTreeMap<String, Vec<String>> = Metric::ALL
            .iter()
            .map(|m| (m.key().to_owned(), vec!["openplay".to_owned()]))
            .collect();
        let m: Manifest = serde_json::from_value(serde_json::json!({
            "label": "dataset bundle",
            "sources": {
                "openplay": {
                    "file": "openplay.json", "partita_vera": true, "granularity": "event",
                    "actor_attributable": true, "licence": "CC BY 4.0", "role": "truth",
                    "credit": "openplay (Noah Bair)", "provenance_note": "note",
                    "competition": "Serie A", "season": "2017-18"
                }
            },
            "truth": truth,
        }))
        .unwrap();
        let metrics = |mean: f64| {
            Metric::ALL
                .iter()
                .map(|m| {
                    (
                        m.key().to_owned(),
                        serde_json::json!({ "mean": mean, "sd": 0.5 }),
                    )
                })
                .collect::<serde_json::Map<String, Value>>()
        };
        let doc = serde_json::json!({
            "label": "many datasets", "role": "truth", "granularity": "event",
            "actor_attributable": true, "licence": "CC BY 4.0",
            "datasets": [
                { "competition": "Serie A", "season": "2016-17", "matches": 380,
                  "metrics": metrics(1.0) },
                { "competition": "Serie A", "season": "2017-18", "matches": 380,
                  "metrics": metrics(2.0) }
            ]
        });
        let source = &m.sources["openplay"];
        let flat = select_dataset("openplay.json", source, doc.clone()).unwrap();
        assert_eq!(flat["label"], "many datasets");
        assert_eq!(flat["matches"], 380);
        assert_eq!(flat["metrics"][Metric::Goals.key()]["mean"], 2.0);
        let out = build(&m, &BTreeMap::from([("openplay".to_owned(), flat)])).unwrap();
        assert_eq!(out["metrics"][Metric::Goals.key()]["mean"], 2.0);
        assert_eq!(
            out["source"]["sources"]["openplay"]["credit"],
            "openplay (Noah Bair)"
        );
        let mut missing = m;
        missing.sources.get_mut("openplay").unwrap().season = Some("2019-20".to_owned());
        assert!(
            select_dataset("openplay.json", &missing.sources["openplay"], doc)
                .unwrap_err()
                .contains("no dataset")
        );
    }

    #[test]
    fn the_bundle_keeps_the_historical_numbers() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../L0-match/reference");
        let path = format!("{dir}/bundle.json");
        let manifest = read_manifest(&path).unwrap();
        let sources = load_sources(&path, &manifest).unwrap();
        let built = build(&manifest, &sources).unwrap();
        let text = std::fs::read_to_string(format!("{dir}/serie-a-2017-18.json")).unwrap();
        let historical: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(built["matches"], historical["matches"]);
        for m in Metric::ALL {
            assert_eq!(
                built["metrics"][m.key()]["mean"],
                historical["metrics"][m.key()]["mean"],
                "{} mean",
                m.key()
            );
            assert_eq!(
                built["metrics"][m.key()]["sd"],
                historical["metrics"][m.key()]["sd"],
                "{} sd",
                m.key()
            );
        }
    }

    /// DD?-A, DD-128: openplay's aerials count both contestants; the metric
    /// is one per contest, so its row is halved by definition and the bound
    /// says why.
    #[test]
    fn openplay_aerials_are_halved_by_their_definition() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../L0-match/reference");
        let path = format!("{dir}/bundle.json");
        let manifest = read_manifest(&path).unwrap();
        let sources = load_sources(&path, &manifest).unwrap();
        let built = build(&manifest, &sources).unwrap();
        let aerial = &built["metrics"][Metric::AerialDuels.key()]["bounds"];
        let open = aerial
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["source"] == "openplay-2017-18")
            .expect("openplay is truth for aerial duels");
        let raw = &sources["openplay-2017-18"]["metrics"][Metric::AerialDuels.key()];
        let (mean, sd) = (raw["mean"].as_f64().unwrap(), raw["sd"].as_f64().unwrap());
        let (low, high) = ((mean - sd) * 0.5, f64::midpoint(mean, sd));
        assert!((open["low"].as_f64().unwrap() - low).abs() < 1e-9);
        assert!((open["high"].as_f64().unwrap() - high).abs() < 1e-9);
        assert!(
            open["definition"]
                .as_str()
                .unwrap()
                .contains("translated x0.5")
        );
    }

    #[test]
    fn the_real_bundle_unions_openplay_and_keeps_the_aggregate_out_of_truth() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../L0-match/reference");
        let path = format!("{dir}/bundle.json");
        let manifest = read_manifest(&path).unwrap();
        let sources = load_sources(&path, &manifest).unwrap();
        let built = build(&manifest, &sources).unwrap();

        // DD-128: openplay is no truth where its own definition counts
        // another act (tackles, set-piece crosses, a narrower interception).
        let one_source = [
            Metric::StoppageFirstHalf.key(),
            Metric::StoppageSecondHalf.key(),
            Metric::GroundDuels.key(),
            Metric::Crosses.key(),
            Metric::Interceptions.key(),
        ];
        let cross_checked = [
            Metric::Goals.key(),
            Metric::Shots.key(),
            Metric::ShotsOnTarget.key(),
            Metric::Corners.key(),
            Metric::Fouls.key(),
            Metric::YellowCards.key(),
            Metric::RedCards.key(),
        ];
        for m in Metric::ALL {
            let metric = &built["metrics"][m.key()];
            let bounds = metric["bounds"].as_array().unwrap();
            let truth = bounds.iter().filter(|b| b["role"] == "truth").count();
            let cross = bounds.iter().filter(|b| b["role"] == "cross-check").count();
            assert!(
                bounds
                    .iter()
                    .filter(|b| b["role"] == "truth")
                    .all(|b| b["source"] != "football-data-2017-18")
            );
            assert_eq!(cross, usize::from(cross_checked.contains(&m.key())));
            assert_eq!(truth, if one_source.contains(&m.key()) { 1 } else { 2 });
            assert_eq!(metric["support_sources"], truth);
        }
        let declared = &built["source"]["sources"]["football-data-2017-18"];
        assert_eq!(declared["role"], "cross-check");
        assert_eq!(declared["granularity"], "aggregate");
        assert_eq!(declared["actor_attributable"], false);

        // DD-128: openplay's crosses include set pieces, so it is no truth
        // for the open-play metric; its own definition still says so.
        let crosses = &built["metrics"][Metric::Crosses.key()]["bounds"];
        assert!(
            crosses
                .as_array()
                .unwrap()
                .iter()
                .all(|b| b["source"] != "openplay-2017-18")
        );
        assert!(
            sources["openplay-2017-18"]["metrics"][Metric::Crosses.key()]["definition"]
                .as_str()
                .unwrap()
                .contains("set pieces included")
        );
        let metric = &built["metrics"][Metric::Goals.key()];
        let bounds = metric["bounds"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|b| b["role"] == "truth")
            .collect::<Vec<_>>();
        let low = bounds
            .iter()
            .map(|b| b["low"].as_f64().unwrap())
            .fold(f64::INFINITY, f64::min);
        let high = bounds
            .iter()
            .map(|b| b["high"].as_f64().unwrap())
            .fold(f64::NEG_INFINITY, f64::max);
        assert_eq!(metric["range"]["low"], low);
        assert_eq!(metric["range"]["high"], high);
        let inside = f64::midpoint(
            bounds[0]["low"]
                .as_f64()
                .unwrap()
                .max(bounds[1]["low"].as_f64().unwrap()),
            bounds[0]["high"]
                .as_f64()
                .unwrap()
                .min(bounds[1]["high"].as_f64().unwrap()),
        );
        let cov = coverage(metric, inside);
        assert_eq!(cov.cop, 2);
        assert!(cov.covered);
    }
}
