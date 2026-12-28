pub fn notify<F, E>(handler: Option<F>, n: u64) -> Result<(), E>
where
    F: FnOnce(u64) -> Result<(), E>,
{
    todo!()
}
