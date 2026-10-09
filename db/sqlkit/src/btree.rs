// Lab 10 — your tree and its walk go here, above the tests.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;
    use crate::header::{page_offset, FileHeader};

    fn fixture(name: &str) -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read(&p).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
    }

    fn fixture_path(name: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    #[test]
    fn single_leaf_is_the_base_case() {
        todo!()
    }

    #[test]
    fn interior_children_include_the_right_most() {
        todo!()
    }

    #[test]
    fn every_row_is_reached() {
        todo!()
    }

    #[test]
    fn rowids_are_ascending_across_leaves() {
        todo!()
    }

    #[test]
    fn index_pages_are_refused() {
        todo!()
    }
}
