// TODO: Expose a function named `max_k` that takes a list of unsigned integers and return as output
//   a list containing the `k` largest numbers in the list, in descending order.
//
// Hint: you can use the `num_bigint` crate if you think it'd be useful.
use pyo3::{exceptions::{PyTypeError, PyValueError}, prelude::*};

#[pyfunction]
fn max_k(arg1: Bound<'_, PyAny>, arg2: Bound<'_, PyAny>) -> PyResult<Vec<u128>> {
    let mut list: Vec<u128> = arg1.extract().map_err(|e| PyTypeError::new_err(e))?;
    let k: usize = arg2.extract()?;

    if k > list.len() {
        return Err(PyValueError::new_err("k is larger than list length"));
    }

    list.sort();
    list.reverse();

    // let output = Vec::from([]);
    let output = &list[..k];

    Ok(output.to_vec())
}

#[pymodule]
fn outro1(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(max_k, m)?)?;
    Ok(())
}