// Lab 05 — your page types go here, above the tests.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::{page_offset, FileHeader};
    use crate::warmup::SQLITE_MAGIC;

    fn fixture(name: &str) -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read(&p).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
    }

    #[test]
    fn page_type_round_trips_every_byte() {
        todo!()
    }

    #[test]
    fn interior_and_table_classify_independently() {
        todo!()
    }

    #[test]
    fn page_one_header_starts_at_one_hundred() {
        todo!()
    }

    #[test]
    fn interior_header_carries_a_right_most_pointer() {
        todo!()
    }

    #[test]
    fn zero_cell_content_start_means_65536() {
        todo!()
    }

    #[test]
    fn short_pages_are_none() {
        todo!()
    }
}
