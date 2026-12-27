fn submit(queue: &mut Vec<String>, msg: String, limit: usize)
    -> Result<(), String>
{
    if queue.len() >= limit { return Err(msg); }
    queue.push(msg);
    Ok(())
}
fn main() {
    let mut queue = Vec::new();
    let msg = String::from("imu");
    let retry = submit(&mut queue, msg, 0).unwrap_err();
    assert!(queue.is_empty());
    assert!(submit(&mut queue, retry, 1).is_ok());
    assert_eq!(queue, ["imu"]);
}
