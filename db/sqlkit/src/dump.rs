// Lab 11 — your catalog reader and its two renderers go here, above the tests.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn fixture(name: &str) -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read(&p).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
    }

    #[test]
    fn schema_is_a_table_rooted_at_page_one() {
        todo!()
    }

    #[test]
    fn dump_schema_has_one_line_per_object() {
        todo!()
    }

    #[test]
    fn dump_table_agrees_with_the_btree() {
        todo!()
    }

    #[test]
    fn unknown_table_is_no_such_table() {
        todo!()
    }
}
