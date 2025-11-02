use pyo3::prelude::*;

#[pyfunction]
fn fibonacci(n: usize) -> Vec<u32> {
    let mut seq = Vec::from([0, 1]);

    for i in 1..n {
        seq.push(seq[i - 1] + seq[i]);
    }

    let result = &seq[0..n];

    return result.to_vec();
}

#[pymodule]
fn output(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(fibonacci, m)?)?;
    Ok(())
}
