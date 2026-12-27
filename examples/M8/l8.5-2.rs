enum DeviceError { Missing(u32), BadGain }

fn translate(e: DeviceError) -> PyErr {
    use pyo3::exceptions::{PyKeyError, PyValueError};
    match e {
        DeviceError::Missing(id) => PyKeyError::new_err(id),
        DeviceError::BadGain => PyValueError::new_err("gain"),
    }
}
