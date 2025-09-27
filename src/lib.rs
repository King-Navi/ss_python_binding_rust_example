use pyo3::{prelude::*, types::{IntoPyDict, PyDict}};
use std::collections::{HashMap};

#[pyfunction]
#[pyo3(
    text_signature = "(a: int, b: int) -> int",
    signature = (a, b)
)]
fn suma(a: i32, b: i32) -> i32 { a + b }

#[pyfunction]
fn count_words(s : String) -> Py<PyDict> {
    let mut hash_map: HashMap<String, usize> = HashMap::new();
    for sub_str in s.split_whitespace()  {
        *hash_map.entry(sub_str.to_string()).or_insert(0) +=1;
        
    }
    Python::attach(|py| {
        hash_map.into_py_dict(py)
            .expect("falló into_py_dict")
            .unbind()
    })
}

#[pymodule]
fn python_binding_rust(_py: Python, m: &Bound<PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(suma, m)?)?;
    m.add_function(wrap_pyfunction!(count_words, m)?)?;
    Ok(())
}
