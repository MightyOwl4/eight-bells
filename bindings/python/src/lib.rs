//! The engine for Python: JSON in, JSON out, the same as everywhere.
//! Nothing is judged here.

use pyo3::{exceptions::PyValueError, prelude::*};

/// What the engine makes of the facts given: both are JSON, as in
/// the files of `vectors/`. Facts it cannot use raise `ValueError`.
#[pyfunction]
fn judge(input: &str) -> PyResult<String> {
    eight_bells_engine::judge_json(input).map_err(PyValueError::new_err)
}

#[pymodule]
fn eight_bells(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(judge, module)?)?;
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
