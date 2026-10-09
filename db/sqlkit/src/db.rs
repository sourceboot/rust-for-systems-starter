// Lab 03 — your `Db` type goes here, above the tests.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytes::u32_be;
    use crate::warmup::has_sqlite_magic;

    fn fixture(name: &str) -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name);
        std::fs::read(&p).unwrap_or_else(|e| panic!("fixture {name}: {e}"))
    }

    #[test]
    fn from_bytes_moves_the_buffer_in() {
        todo!()
    }

    #[test]
    fn from_path_reads_a_file_by_name() {
        todo!()
    }

    #[test]
    fn readers_work_on_a_borrowed_view() {
        todo!()
    }
}
