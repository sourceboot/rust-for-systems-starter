// Lab 06 — your error type and `Database` go here, above the tests.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;
    use crate::header::{FileHeader, HEADER_LEN};
    use crate::warmup::SQLITE_MAGIC;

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
    fn opens_the_good_fixture() {
        todo!()
    }

    #[test]
    fn missing_file_is_an_io_error() {
        todo!()
    }

    #[test]
    fn refuses_what_it_cannot_read() {
        todo!()
    }

    #[test]
    fn option_parsed_it_result_refused_it() {
        todo!()
    }

    #[test]
    fn page_errors_name_the_page() {
        todo!()
    }
}
