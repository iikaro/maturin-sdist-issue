use pyo3::prelude::*;

#[pymodule]
mod rust_core {
    use maturin_sdist_issue;
    use pyo3::prelude::{pyfunction, PyResult};
    #[pyfunction]
    fn print_hello() -> PyResult<()> {
        Ok(maturin_sdist_issue::print_hello())
    }
}
