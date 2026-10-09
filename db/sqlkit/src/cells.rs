// Lab 07 — your `PageRef` and `text_from` go here, above the tests.

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read(&p).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
    }

    #[test]
    fn page_ref_reads_its_header() {
        todo!()
    }

    #[test]
    fn cell_slice_is_zero_copy() {
        todo!()
    }

    #[test]
    fn cell_slice_outlives_the_page_ref() {
        todo!()
    }

    #[test]
    fn cell_slice_refuses_a_bad_index() {
        todo!()
    }

    #[test]
    fn text_from_borrows_and_checks_utf8() {
        todo!()
    }
}
