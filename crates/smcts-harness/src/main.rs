fn main() {
    if let Ok(summary) = smcts_harness::stub_summary_json(0) {
        let _ = summary;
    }
}
