// REJUDGE_C50=1 writes a C50 report again from its stored draws, for a change
// of the rule or the text only (supervisor test review 2026-12-23-g).
use serde_json::Value;

/// Numbers that count verdicts and so follow the rule; every other number of a
/// report is the result of a flight or an input.
const COUNTS_OF_VERDICTS: [&str; 9] = [
    "barrel_heat_below", "barrel_heat_within_band", "barrel_heat_above", "sphere_heat_below", "sphere_heat_within_band", "sphere_heat_above",
    "draws_with_upper_edge_not_below", "draws_with_lower_edge_above", "draws_nose_above",
];

pub fn rejudge() -> bool {
    std::env::var("REJUDGE_C50").is_ok()
}

/// Paths of the stored numbers that `new` lacks or gives differently.
pub fn changed_numbers(stored: &Value, new: &Value) -> Vec<String> {
    let under = |name: String, inner: Vec<String>| inner.into_iter().map(move |p| format!("/{name}{p}")).collect::<Vec<_>>();
    match stored {
        Value::Number(_) if stored != new => vec![String::new()],
        Value::Object(o) => o.iter().filter(|(k, _)| !COUNTS_OF_VERDICTS.contains(&k.as_str())).flat_map(|(k, v)| under(k.clone(), changed_numbers(v, &new[k]))).collect(),
        Value::Array(a) => {
            let longer = new.as_array().is_some_and(|n| n.len() > a.len());
            let inside = a.iter().enumerate().flat_map(|(i, v)| under(i.to_string(), changed_numbers(v, &new[i])));
            inside.chain(longer.then(|| "/more entries".to_string())).collect()
        }
        _ => vec![],
    }
}

/// Fails unless only verdicts, counts of verdicts and text differ.
pub fn assert_only_labels_differ(stored: &Value, new: &Value) {
    let changed = changed_numbers(stored, new);
    assert!(changed.is_empty(), "not a new judgement: {} stored numbers changed, first {:?}", changed.len(), &changed[..changed.len().min(5)]);
}
