// Lab 04 — your header goes here, above the tests.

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
    fn header_parses_tiny_db() {
        todo!()
    }

    #[test]
    fn page_size_one_means_65536() {
        todo!()
    }

    #[test]
    fn too_short_inputs_are_none() {
        todo!()
    }

    #[test]
    fn page_offset_is_one_based() {
        todo!()
    }

    #[test]
    fn last_page_ends_at_end_of_file() {
        todo!()
    }

    #[test]
    fn header_display_lists_every_field() {
        todo!()
    }
}
