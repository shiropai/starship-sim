// Runs a list of jobs on some threads until a time of day, and keeps every job
// that is done in a file, so that a run that was stopped can be completed.
#![allow(dead_code)]

use super::ascent_rows::Plan;
use serde_json::{json, Value};
use starship_core::check::InputError;
use std::collections::BTreeMap;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::SystemTime;

/// The most one run may use. GitHub ends a job after 6 h (ruling 157, section 2).
pub const MOST_THREADS: usize = 8;
pub const MOST_HOURS: f64 = 5.5;

/// Rows by job.
pub type Done = BTreeMap<usize, Vec<Value>>;

/// The jobs of a kept file whose head is `head`. A last line that was cut off
/// is left out; anything else that is wrong is an error.
pub fn try_kept(text: &str, head: &Value) -> Result<Done, String> {
    let whole = &text[..text.rfind('\n').map_or(0, |i| i + 1)];
    let mut lines = whole.lines().map(|l| serde_json::from_str::<Value>(l).map_err(|e| e.to_string()));
    if lines.next().ok_or("an empty file")?? != *head {
        return Err("the file belongs to another run".into());
    }
    lines.try_fold(Done::new(), |mut done, line| {
        let line = line?;
        let (job, rows) = (line["job"].as_u64().ok_or("a line without its job")? as usize, line["rows"].as_array().ok_or("a line without rows")?.clone());
        if done.insert(job, rows).is_some() {
            return Err(format!("job {job} is there twice"));
        }
        Ok(done)
    })
}

/// The work `one` does for a job.
pub type Work<'a> = dyn Fn(&dyn Plan, usize) -> Result<Vec<Value>, InputError> + Sync + 'a;

/// Does the jobs that `before` lacks. Every thread loads a plan of its own (the
/// engine table counts its calls and cannot be shared). No job starts after
/// `until`. `keep` gets the head, what was there before, and each job when done.
pub fn run(load: &(dyn Fn() -> Box<dyn Plan> + Sync), jobs: &[usize], before: Done, threads: usize, until: Option<SystemTime>, head: &Value, keep: impl Write + Send, one: &Work) -> Done {
    let line = |job: usize, rows: &[Value]| format!("{}\n", json!({ "job": job, "rows": rows }));
    let open: Vec<usize> = jobs.iter().copied().filter(|j| !before.contains_key(j)).collect();
    let state = Mutex::new((before, keep));
    {
        let (done, keep) = &mut *state.lock().unwrap();
        write!(keep, "{head}\n").unwrap();
        done.iter().for_each(|(job, rows)| keep.write_all(line(*job, rows).as_bytes()).unwrap());
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let plan = load();
        while until.is_none_or(|t| SystemTime::now() < t) {
            let Some(job) = open.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
            let rows = one(plan.as_ref(), *job).unwrap_or_else(|e| panic!("job {job}: {e:?}"));
            let (done, keep) = &mut *state.lock().unwrap();
            keep.write_all(line(*job, &rows).as_bytes()).unwrap();
            keep.flush().unwrap();
            done.insert(*job, rows);
        }
    };
    std::thread::scope(|scope| (0..threads.min(open.len())).for_each(|_| drop(scope.spawn(work))));
    state.into_inner().unwrap().0
}

/// All rows in the order of the jobs, for sealing; an error when one is missing.
pub fn try_all(jobs: &[usize], done: &Done) -> Result<Vec<Value>, String> {
    let missing = jobs.iter().filter(|j| !done.contains_key(j)).count();
    if missing > 0 {
        return Err(format!("{missing} of {} jobs are missing", jobs.len()));
    }
    Ok(jobs.iter().flat_map(|j| done[j].clone()).collect())
}
