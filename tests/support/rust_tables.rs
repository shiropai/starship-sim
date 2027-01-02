//! Numbers written as Rust constants, for the inputs that the simulator carries with it.

pub fn list(name: &str, doc: &str, x: &[f64]) -> String {
    format!("/// {doc}\npub const {name}: [f64; {}] = {x:?};\n", x.len())
}

pub fn grid<const N: usize>(name: &str, doc: &str, x: &[[f64; N]]) -> String {
    let rows: String = x.iter().map(|r| format!("    {r:?},\n")).collect();
    format!("/// {doc}\npub const {name}: [[f64; {N}]; {}] = [\n{rows}];\n", x.len())
}

pub fn one(name: &str, doc: &str, x: f64) -> String {
    format!("/// {doc}\npub const {name}: f64 = {x:?};\n")
}
