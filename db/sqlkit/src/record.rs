// Lab 09 — your values, records and trait go here, above the tests.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cells::PageRef;
    use crate::db::Db;
    use crate::error::Database;

    fn fixture(name: &str) -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read(&p).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
    }

    #[test]
    fn serial_type_len_covers_every_code() {
        todo!()
    }

    #[test]
    fn parse_hand_built_records() {
        todo!()
    }

    #[test]
    fn value_display_matches_the_column_type() {
        todo!()
    }

    #[test]
    fn get_as_is_one_function_for_four_types() {
        todo!()
    }

    #[test]
    fn text_and_blob_borrow_the_page() {
        todo!()
    }

    #[test]
    fn types_db_decodes_every_value_variant() {
        todo!()
    }
}
