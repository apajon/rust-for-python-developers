#[pyfunction]
fn byte_count(label:&str)->usize { label.len() }
// Ajouter la fonction au module comme norm.
