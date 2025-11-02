use pyo3::{exceptions::PyTypeError, prelude::*};

#[pyfunction]
// TODO: Implement a function that returns a list containing the first `n` numbers in Fibonacci's sequence.
//  It must raise a `TypeError` if `n` is not an integer or if it is less than 0.
fn fibonacci(input: Bound<'_, PyAny>) -> PyResult<Vec<u32>> {
    let n: usize = input.extract().map_err(|e| PyTypeError::new_err(e))?;
    let mut seq = Vec::from([0, 1]);

    for i in 1..n {
        seq.push(seq[i - 1] + seq[i]);
    }

    let result = &seq[0..n];

    return Ok(result.to_vec());
}

#[pymodule]
fn exceptions(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(fibonacci, m)?)?;
    Ok(())
}
