// TODO: Define a base class named `Account`, with a floating point `balance` property.
//  Then define a subclass named `AccountWithHistory`.
//  `AccountWithHistory` adds a `history` attribute: every time the `balance` is modified,
//  the old balance is stored in the `history` list. `history` can be accessed but not modified
//  directly. The `history` list should be initialized as an empty list.
use pyo3::prelude::*;

#[pyclass(subclass)]
struct Account {
    #[pyo3(get, set)]
    balance: f64,
}

#[pymethods]
impl Account {
    #[new]
    fn new(balance: f64) -> Self {
        Self { balance }
    }
}

#[pyclass(extends=Account)]
struct AccountWithHistory {
    #[pyo3(get)]
    history: Vec<f64>,
}

#[pymethods]
impl AccountWithHistory {
    #[new]
    fn new(balance: f64) -> PyClassInitializer<Self> {
        let parent = Account::new(balance);
        let child = Self {
            history: Vec::new(),
        };
        PyClassInitializer::from(parent).add_subclass(child)
    }

    // Redefine getter for balance...
    #[getter]
    fn balance(self_: PyRef<'_, Self>) -> f64 {
        let parent = self_.as_super();
        parent.balance
    }

    #[setter]
    fn set_balance(mut self_: PyRefMut<'_, Self>, balance: f64) {
        let parent = self_.as_super();
        let old_balance = parent.balance;
        parent.balance = balance;
        // Update history
        self_.history.push(old_balance);
    }
}

#[pymodule]
fn parent(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Account>()?;
    m.add_class::<AccountWithHistory>()?;
    Ok(())
}
