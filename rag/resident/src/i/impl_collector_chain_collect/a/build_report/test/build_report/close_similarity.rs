pub(crate) fn closeSimilarity(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}
