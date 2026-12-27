// À ajouter dans le bloc #[pymethods] existant
fn reset(&mut self) {
    self.value = 0.0;
}
